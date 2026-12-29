//! Direct monitoring uses a dedicated WASAPI worker. Never follow default-device changes.
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows::{
    core::{w, GUID},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::HANDLE,
        Media::Audio::*,
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
                StructuredStorage::{PropVariantClear, PropVariantToString},
                CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
            },
            Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW},
        },
    },
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{CreateEventW, WaitForSingleObject},
};

type Res<T> = Result<T, &'static str>;
const LOST: &str = "Se interrumpió el audio. Revisa los dos USB y pulsa Oír bajo.";
const FORMAT: &str = "Selecciona 48 kHz en la HX y en los Razer en Sonido de Windows.";
const TX: &str = "Conecta el receptor USB de los Razer BlackShark V2 Pro y vuelve a intentarlo.";
const HX: &str = "Conecta la HX Stomp al PC por USB y vuelve a intentarlo.";
const OPEN: &str = "Revisa los permisos de entrada de Windows y cierra el audio exclusivo.";

// Below unity the control is a percentage. Higher positions are expressed
// in dB above unity. Boost is always opt-in, even after a reconnect.
const UNITY: u32 = 100;
const MAX_LEVEL: u32 = UNITY + 18;
const PEAK_LIMIT: f32 = 0.89;
fn gain_for(level: u32) -> f32 {
    if level <= UNITY {
        level as f32 / 100.0
    } else {
        10.0_f32.powf((level.min(MAX_LEVEL) - UNITY) as f32 / 20.0)
    }
}
fn next_level(current: u32, direction: i32) -> u32 {
    match direction.signum() {
        1 if current >= UNITY => (current + 3).min(MAX_LEVEL),
        1 => (current + 5).min(UNITY),
        -1 if current > UNITY => (current - 3).max(UNITY),
        -1 => current.saturating_sub(5),
        _ => current,
    }
}
// Optional pitch analysis taps the HX input before monitor gain. The
// render thread never waits for the detector. No take or file is created.
struct PitchWindow {
    samples: [i16; 4096],
    at: usize,
    count: usize,
    phase: usize,
    attack: Onset,
}
#[derive(Default)]
struct Onset {
    energy: f32,
    count: usize,
    avg: f32,
    since: usize,
    serial: u32,
}
impl Onset {
    fn add(&mut self, s: i16) {
        self.energy += (s as f32).powi(2);
        self.count += 1;
        self.since += 1;
        if self.count == 441 {
            let rms = (self.energy / 441.).sqrt();
            if rms > self.avg * 2.2 + 60. && self.since > crate::audio::RATE / 6 {
                self.since = 0;
                self.serial = self.serial.wrapping_add(1);
            }
            self.avg = self.avg * 0.55 + rms * 0.45;
            self.energy = 0.;
            self.count = 0;
        }
    }
}
impl Default for PitchWindow {
    fn default() -> Self {
        Self {
            samples: [0; 4096],
            at: 0,
            count: 0,
            phase: 0,
            attack: Onset::default(),
        }
    }
}
impl PitchWindow {
    fn add(&mut self, input: &[f32], channels: usize) {
        for f in input.chunks_exact(channels) {
            self.phase += crate::audio::RATE;
            if self.phase >= 48000 {
                self.phase -= 48000;
                let v = (f[0] + f[channels - 1]) * 0.5;
                self.samples[self.at] = (v * 32767.) as i16;
                self.attack.add(self.samples[self.at]);
                self.at = (self.at + 1) % 4096;
                self.count = (self.count + 1).min(4096);
            }
        }
    }
    fn copy(&self) -> Option<[i16; 3584]> {
        if self.count < 3584 {
            return None;
        }
        let mut out = [0i16; 3584];
        let begin = (self.at + 512) % 4096;
        let n = (4096 - begin).min(3584);
        out[..n].copy_from_slice(&self.samples[begin..begin + n]);
        out[n..].copy_from_slice(&self.samples[..3584 - n]);
        Some(out)
    }
}
#[derive(Default)]
struct Shared {
    profile: std::sync::OnceLock<String>,
    peak: AtomicU32,
    gaps: AtomicU32,
    frames: std::sync::atomic::AtomicU64,
    stop: AtomicBool,
    ready: AtomicBool,
    gain: AtomicU32,
    signal: AtomicBool,
    limiting: AtomicBool,
    analyze: AtomicBool,
    pitch: std::sync::Mutex<PitchWindow>,
}
#[derive(Default)]
pub struct Monitor {
    task: Option<JoinHandle<Res<()>>>,
    state: Arc<Shared>,
    pub ready: bool,
    pub signal: bool,
    pub limiting: bool,
    pub threshold: i32,
    pub level_scale: i32,
}
impl Monitor {
    pub fn analyze(&self, on: bool) {
        self.state.analyze.store(false, Relaxed);
        if let Ok(mut p) = self.state.pitch.lock() {
            *p = PitchWindow::default();
        }
        self.state.analyze.store(on && self.ready, Relaxed);
    }
    pub fn onset(&self, last: &mut u32) -> bool {
        let Ok(w) = self.state.pitch.try_lock() else {
            return false;
        };
        if w.attack.serial == *last {
            return false;
        }
        *last = w.attack.serial;
        true
    }
    pub fn measure(&self) -> Option<i32> {
        let data = self.state.pitch.try_lock().ok()?.copy()?;
        Some(
            (data.iter().map(|v| (*v as f32).powi(2)).sum::<f32>() / data.len() as f32).sqrt()
                as i32,
        )
    }
    pub fn game_pitch(&self) -> Option<i32> {
        if !self.ready || !self.state.analyze.load(Relaxed) {
            return None;
        }
        let mut data = {
            let w = self.state.pitch.try_lock().ok()?;
            if w.attack.serial > 0 && w.attack.since < 2700 {
                return None;
            }
            w.copy()?
        };
        if self.threshold > 0 && self.measure()? < self.threshold {
            return None;
        }
        if self.level_scale > 1 {
            for x in &mut data {
                *x = x.saturating_mul(self.level_scale.min(16) as i16)
            }
        }
        let (note, cents) = crate::audio::detect(&data)?;
        (cents.abs() < 42.).then_some(note)
    }
    #[cfg(test)]
    pub fn simulate(&mut self) {
        self.stop();
        let s = Arc::new(Shared::default());
        s.ready.store(true, Relaxed);
        s.signal.store(true, Relaxed);
        s.gain.store(UNITY, Relaxed);
        self.state = s.clone();
        self.task = Some(thread::spawn(move || {
            while !s.stop.load(Relaxed) {
                thread::sleep(Duration::from_millis(2))
            }
            Ok(())
        }));
        self.poll().unwrap();
    }
    pub fn profile(&self) -> &str {
        if self.ready {
            self.state
                .profile
                .get()
                .map(String::as_str)
                .unwrap_or("HX → Razer")
        } else {
            "Escucha HX apagada"
        }
    }
    pub fn input_peak(&self) -> f32 {
        self.state.peak.load(Relaxed) as f32 / 10000.
    }
    pub fn gaps_per_min(&self) -> Option<f32> {
        let f = self.state.frames.load(Relaxed);
        (f > 0).then(|| self.state.gaps.load(Relaxed) as f32 * 2880000. / f as f32)
    }
    pub fn active(&self) -> bool {
        self.task.is_some()
    }
    pub fn volume(&self) -> u32 {
        self.state.gain.load(Relaxed)
    }
    pub fn label(&self) -> String {
        let value = self.volume();
        if value > UNITY {
            format!("+{} dB", value - UNITY)
        } else {
            format!("{value}%")
        }
    }
    pub fn adjust(&self, d: i32) {
        if self.active() {
            self.state.gain.store(next_level(self.volume(), d), Relaxed)
        }
    }
    pub fn start(&mut self) -> Res<()> {
        if self.active() {
            return Ok(());
        }
        let s = Arc::new(Shared::default());
        s.gain.store(UNITY, Relaxed);
        self.state = s.clone();
        self.task = Some(
            thread::Builder::new()
                .name("Pulso HX".into())
                .spawn(move || connect::<false>(&s, None).map(|_| ()))
                .map_err(|_| OPEN)?,
        );
        Ok(())
    }
    pub fn stop(&mut self) {
        self.state.stop.store(true, Relaxed);
        if let Some(h) = self.task.take() {
            let _ = h.join();
        }
        self.ready = false;
        self.signal = false;
        self.limiting = false;
    }
    pub fn poll(&mut self) -> Res<bool> {
        let Some(job) = self.task.as_ref() else {
            return Ok(false);
        };
        if job.is_finished() {
            let result = self.task.take().unwrap().join().unwrap_or(Err(LOST));
            self.ready = false;
            self.signal = false;
            self.limiting = false;
            return result.map(|_| true);
        }
        let now = (
            self.state.ready.load(Relaxed),
            self.state.signal.load(Relaxed),
            self.state.limiting.load(Relaxed),
        );
        let changed = now != (self.ready, self.signal, self.limiting);
        (self.ready, self.signal, self.limiting) = now;
        Ok(changed)
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop()
    }
}

fn matches_device(input: bool, name: &str) -> bool {
    let s = name.trim().to_ascii_lowercase();
    if input {
        s.ends_with("(line 6 hx stomp xl)") || s.ends_with("(line 6 hx stomp)")
    } else {
        matches!(
            s.as_str(),
            "speakers (razer blackshark v2 pro)" | "altavoces (razer blackshark v2 pro)"
        )
    }
}
unsafe fn endpoint(en: &IMMDeviceEnumerator, input: bool) -> Res<(IMMDevice, String)> {
    let list = en
        .EnumAudioEndpoints(if input { eCapture } else { eRender }, DEVICE_STATE_ACTIVE)
        .map_err(|_| OPEN)?;
    let mut found = None;
    for n in 0..list.GetCount().map_err(|_| OPEN)? {
        let Ok(item) = list.Item(n) else { continue };
        let Ok(store) = item.OpenPropertyStore(STGM_READ) else {
            continue;
        };
        let Ok(mut v) = store.GetValue(&PKEY_Device_FriendlyName) else {
            continue;
        };
        let mut buf = [0u16; 512];
        let result = PropVariantToString(&v, &mut buf);
        let _ = PropVariantClear(&mut v);
        if result.is_ok()
            && matches_device(input, String::from_utf16_lossy(&buf).trim_end_matches('\0'))
        {
            if found.is_some() {
                return Err(
                    "Hay dos dispositivos iguales. Deja conectada una sola pareja HX y Razer.",
                );
            }
            found = Some((
                item,
                String::from_utf16_lossy(&buf)
                    .trim_end_matches('\0')
                    .to_string(),
            ));
        }
    }
    found.ok_or(if input { HX } else { TX })
}
struct Event(HANDLE);
impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0 .0);
        }
    }
}
struct Format(*mut WAVEFORMATEX);
impl Drop for Format {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.cast())) }
    }
}
struct Stream {
    name: String,
    client: IAudioClient3,
    channels: usize,
    frames: u32,
    period: u32,
}
impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
unsafe fn open(en: &IMMDeviceEnumerator, input: bool, event: &Event) -> Res<Stream> {
    let (device, name) = endpoint(en, input)?;
    let client: IAudioClient3 = device.Activate(CLSCTX_ALL, None).map_err(|_| OPEN)?;
    let fmt = Format(client.GetMixFormat().map_err(|_| OPEN)?);
    if fmt.0.is_null() {
        return Err(FORMAT);
    }
    let f = *fmt.0;
    let channels = f.nChannels as usize;
    let ieee = match f.wFormatTag {
        3 => true,
        0xfffe if f.cbSize >= 22 => {
            let sub = (*fmt.0.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat;
            sub == GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71)
        }
        _ => false,
    };
    if !ieee
        || f.wBitsPerSample != 32
        || f.nSamplesPerSec != 48000
        || !(1..=2).contains(&channels)
        || f.nBlockAlign as usize != channels * 4
        || (!input && channels != 2)
    {
        return Err(FORMAT);
    }
    let (mut default, mut multiple, mut period, mut max) = (0, 0, 0, 0);
    client
        .GetSharedModeEnginePeriod(fmt.0, &mut default, &mut multiple, &mut period, &mut max)
        .map_err(|_| OPEN)?;
    if period == 0 || period > 1920 {
        return Err(FORMAT);
    }
    client
        .InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, period, fmt.0, None)
        .map_err(|_| OPEN)?;
    client.SetEventHandle(event.0).map_err(|_| OPEN)?;
    let frames = client.GetBufferSize().map_err(|_| OPEN)?;
    if frames < period || frames > 96000 {
        return Err(FORMAT);
    }
    Ok(Stream {
        name,
        client,
        channels,
        frames,
        period,
    })
}
// No locks, allocation, disk access or UI callbacks on the streaming path.
// The devices have independent USB clocks. Under load prefer fresh audio
// to replaying a growing backlog of stale notes.
struct Bridge {
    queue: VecDeque<[f32; 2]>,
    limit: usize,
    gain: f32,
    attenuation: f32,
    dropped: u64,
}
impl Bridge {
    fn new(limit: usize) -> Self {
        Self {
            queue: VecDeque::with_capacity(limit),
            limit,
            gain: 0.,
            attenuation: 1.,
            dropped: 0,
        }
    }
    fn push(&mut self, frame: [f32; 2]) {
        if self.queue.len() >= self.limit {
            self.queue.pop_front();
            self.dropped += 1;
        }
        self.queue.push_back(frame);
    }
    fn ingest(&mut self, data: &[f32], channels: usize) -> bool {
        let mut signal = false;
        for sample in data.chunks_exact(channels) {
            let frame = [sample[0], sample[channels - 1]].map(|v| {
                if v.is_finite() {
                    v.clamp(-1., 1.)
                } else {
                    0.
                }
            });
            signal |= frame[0].abs().max(frame[1].abs()) > 0.002;
            self.push(frame)
        }
        signal
    }
    fn write(&mut self, data: &mut [f32], level: u32) -> bool {
        let target = gain_for(level);
        let mut limited = false;
        for dest in data.chunks_exact_mut(2) {
            // Ramp upwards over ~100 ms per unit of gain. Volume reductions
            // are deliberately faster. Nothing is held back for lookahead.
            let speed = self.gain.max(1.);
            self.gain += (target - self.gain).clamp(-speed / 480., speed / 4800.);
            let [l, r] = self.queue.pop_front().unwrap_or([0.; 2]);
            let peak = l.abs().max(r.abs()) * self.gain;
            // One envelope for both channels preserves the stereo image.
            // Catch the very first peak, then relax over roughly 80 ms.
            self.attenuation += (1. - self.attenuation) / 3840.;
            if peak * self.attenuation > PEAK_LIMIT {
                self.attenuation = PEAK_LIMIT / peak;
            }
            limited |= self.attenuation < 0.97;
            let gain = self.gain * self.attenuation;
            dest[0] = l * gain;
            dest[1] = r * gain;
        }
        limited
    }
}
#[derive(Default, Debug)]
struct Stats {
    captured: u64,
    delivered: u64,
    dropped: u64,
    discontinuities: u64,
}
fn connect<const MUTE: bool>(s: &Shared, duration: Option<Duration>) -> Res<Stats> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|_| OPEN)?;
        let result = run::<MUTE>(s, duration);
        CoUninitialize();
        result
    }
}
unsafe fn run<const MUTE: bool>(s: &Shared, duration: Option<Duration>) -> Res<Stats> {
    let en: IMMDeviceEnumerator =
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|_| OPEN)?;
    let event = Event(HANDLE(CreateEventW(
        std::ptr::null(),
        0,
        0,
        std::ptr::null(),
    )));
    if event.0.is_invalid() {
        return Err(OPEN);
    }
    let output = open(&en, false, &event)?;
    let input = open(&en, true, &event)?;
    let _ = s.profile.set(format!(
        "{} · {} ch  →  {} · {} ch   /   48 kHz",
        input.name, input.channels, output.name, output.channels
    ));
    let cap: IAudioCaptureClient = input.client.GetService().map_err(|_| OPEN)?;
    let render: IAudioRenderClient = output.client.GetService().map_err(|_| OPEN)?;
    let period = input.period.max(output.period);
    let mut bridge = Bridge::new((2 * period) as usize);
    let mut stats = Stats::default();
    let mut started = false;
    let silent = AUDCLNT_BUFFERFLAGS_SILENT.0 as u32;
    let mut last_signal = None;
    let mut last_limit = None;
    let start = Instant::now();
    let mut last_input = start;
    let mut last_output = start;
    if s.stop.load(Relaxed) {
        return Ok(stats);
    }
    input.client.Start().map_err(|_| OPEN)?;
    let priority = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut 0).ok();
    let result = (|| -> Res<()> {
        while !s.stop.load(Relaxed) && duration.is_none_or(|d| start.elapsed() < d) {
            // Both clients wake this worker. Drain capture before pushing as
            // much as the render engine has room for, without polling the UI.
            let wait = WaitForSingleObject(event.0 .0, 50);
            if !matches!(wait, 0 | 258)
                || last_input.elapsed() > Duration::from_secs(1)
                || last_output.elapsed() > Duration::from_secs(1)
            {
                return Err(LOST);
            }
            while !s.stop.load(Relaxed) && cap.GetNextPacketSize().map_err(|_| LOST)? > 0 {
                let (mut data, mut n, mut flags) = (std::ptr::null_mut(), 0, 0);
                cap.GetBuffer(&mut data, &mut n, &mut flags, None, None)
                    .map_err(|_| LOST)?;
                if n == 0 {
                    break;
                }
                if n > input.frames || (data.is_null() && flags & silent == 0) {
                    let _ = cap.ReleaseBuffer(n);
                    return Err(LOST);
                }
                if flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0
                    && stats.captured > 0
                {
                    stats.discontinuities += 1;
                    s.gaps.fetch_add(1, Relaxed);
                }
                s.frames.fetch_add(n as u64, Relaxed);
                if flags & silent != 0 {
                    s.peak.store(0, Relaxed);
                    if s.analyze.load(Relaxed) {
                        if let Ok(mut p) = s.pitch.try_lock() {
                            p.count = 0;
                        }
                    }
                    for _ in 0..n {
                        bridge.push([0.; 2])
                    }
                } else {
                    // Format and size were validated before interpreting WASAPI's buffer.
                    let samples =
                        std::slice::from_raw_parts(data.cast::<f32>(), n as usize * input.channels);
                    if s.analyze.load(Relaxed) {
                        if let Ok(mut p) = s.pitch.try_lock() {
                            p.add(samples, input.channels);
                        }
                    }
                    let peak = samples.iter().fold(0f32, |p, s| p.max(s.abs()));
                    let held = s.peak.load(Relaxed).saturating_mul(97) / 100;
                    s.peak
                        .store(held.max((peak.min(1.) * 10000.) as u32), Relaxed);
                    if bridge.ingest(samples, input.channels) {
                        last_signal = Some(Instant::now())
                    }
                }
                cap.ReleaseBuffer(n).map_err(|_| LOST)?;
                stats.captured += n as u64;
                last_input = Instant::now();
            }
            if s.stop.load(Relaxed) {
                break;
            }
            s.signal.store(
                last_signal.is_some_and(|t| t.elapsed() < Duration::from_millis(650)),
                Relaxed,
            );
            if bridge.queue.is_empty() {
                continue;
            }
            let padding = output.client.GetCurrentPadding().map_err(|_| LOST)?;
            let room = output.frames.min(2 * period).saturating_sub(padding);
            let n = room.min(bridge.queue.len() as u32);
            if n == 0 {
                continue;
            }
            let data = render.GetBuffer(n).map_err(|_| LOST)?;
            if data.is_null() {
                return Err(LOST);
            }
            let buf = std::slice::from_raw_parts_mut(data.cast::<f32>(), n as usize * 2);
            if bridge.write(buf, s.gain.load(Relaxed)) {
                last_limit = Some(Instant::now());
            }
            s.limiting.store(
                last_limit.is_some_and(|t| t.elapsed() < Duration::from_millis(500)),
                Relaxed,
            );
            let mute = MUTE || s.stop.load(Relaxed);
            if mute {
                buf.fill(0.)
            }
            render
                .ReleaseBuffer(n, if mute { silent } else { 0 })
                .map_err(|_| LOST)?;
            stats.delivered += n as u64;
            last_output = Instant::now();
            if !started {
                output.client.Start().map_err(|_| OPEN)?;
                started = true;
                s.ready.store(true, Relaxed);
            }
        }
        Ok(())
    })();
    if let Some(handle) = priority {
        let _ = AvRevertMmThreadCharacteristics(handle);
    }
    result?;
    stats.dropped = bridge.dropped;
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hx_notes_game_window() {
        for midi in 23..=52 {
            let mut data = PitchWindow::default();
            for j in 0..40 {
                let mut buffer = [0.; 480];
                for (i, v) in buffer.iter_mut().enumerate() {
                    *v = 0.23
                        * (std::f32::consts::TAU * crate::audio::hz(midi) * (j * 480 + i) as f32
                            / 48000.)
                            .sin()
                }
                data.add(&buffer, 1);
            }
            assert_eq!(crate::audio::detect(&data.copy().unwrap()).unwrap().0, midi);
        }
    }
    #[test]
    fn hx_detector_guide_six_open_strings() {
        use crate::{app::App, data, music::open};
        let mut app = App::new(data::fresh());
        app.readonly = true;
        app.p["strings"] = 6.into();
        app.go(1);
        app.monitor.ready = true;
        app.act(("coach_hx", 0));
        let mut index = 0;
        for m in open(6).into_iter().chain(open(6).into_iter().rev()) {
            let hz = crate::audio::hz(m);
            let samples: Vec<f32> = (0..12500)
                .map(|i| {
                    let angle = std::f32::consts::TAU * hz * i as f32 / 48000.;
                    (angle.sin() + 0.26 * (2. * angle).sin()) * 0.019
                })
                .collect();
            {
                let mut stream = app.monitor.state.pitch.lock().unwrap();
                stream.add(&[0.; 6000], 1);
                for frame in samples.chunks(480) {
                    stream.add(frame, 1);
                }
            }
            for _ in 0..2 {
                app.coach.follow.as_mut().unwrap().poll -= Duration::from_millis(70);
                app.coach_tick();
            }
            index += 1;
            assert_eq!(
                app.coach.follow.as_ref().map(|f| f.index).unwrap_or(12),
                index
            );
            assert!(app.coach.has_award());
        }
        assert_eq!(app.p["coach"]["steps"]["0"].n(), 2);
        assert_eq!(app.p["done"].count(), 0);
        assert!(!app.monitor.state.analyze.load(Relaxed));
    }
    #[test]
    fn usb_pair_only() {
        assert!(matches_device(
            true,
            "Digital Audio Interface (Line 6 HX Stomp XL)"
        ));
        assert!(matches_device(false, "Speakers (Razer BlackShark V2 Pro)"));
        for other in [
            "Headphones (Razer BlackShark V2 Pro)",
            "Speakers (Line 6 HX Stomp XL)",
            "Microphone (Razer BlackShark V2 Pro)",
            "Headset (Razer BlackShark V2 Pro Hands-Free)",
            "Speakers (Realtek(R) Audio)",
        ] {
            assert!(!matches_device(false, other));
        }
        assert!(!matches_device(
            true,
            "Microphone (Razer BlackShark V2 Pro)"
        ));
    }
    #[test]
    fn mono_center_stereo_bounds_and_silence() {
        let mut bridge = Bridge::new(1440);
        assert!(bridge.ingest(&[0.5; 1440], 1));
        let mut both = [0.; 2880];
        bridge.write(&mut both, 20);
        assert!(both[0] > 0. && both[0] < 0.01);
        assert!(both.chunks_exact(2).all(|p| p[0] == p[1]));
        assert_eq!(both[2878], 0.1);
        bridge.ingest(&[-0.5, 0.5, f32::NAN, f32::INFINITY, 2., -2.], 2);
        let mut b = [1.; 8];
        bridge.write(&mut b, 20);
        assert_eq!(b, [-0.1, 0.1, 0., 0., 0.2, -0.2, 0., 0.]);
        bridge.ingest(&[1.; 480], 1);
        bridge.write(&mut both, 0);
        assert_eq!(both[959], 0.);
    }
    #[test]
    fn boost_is_explicit_and_reversible() {
        assert_eq!(gain_for(100), 1.);
        assert_eq!(gain_for(0), 0.);
        assert!((gain_for(106) - 1.99526).abs() < 0.0001);
        let mut level = 95;
        for expected in [100, 103, 106, 109, 112, 115, 118, 118] {
            level = next_level(level, 1);
            assert_eq!(level, expected);
        }
        for expected in [115, 112, 109, 106, 103, 100, 95] {
            level = next_level(level, -1);
            assert_eq!(level, expected);
        }
        assert_eq!(next_level(0, -1), 0);
        assert_eq!(gain_for(u32::MAX), gain_for(118));
    }
    #[test]
    fn boost_preserves_quiet_notes_and_limits_transients() {
        let mut b = Bridge::new(480);
        let mut out = [0.; 960];
        for _ in 0..40 {
            b.ingest(&[0.02; 480], 1);
            assert!(!b.write(&mut out, 118));
        }
        assert!((out[958] - 0.02 * gain_for(118)).abs() < 0.00001);
        b.ingest(&[1., -0.5, -1., 0.25, 0., 0.], 2);
        assert!(b.write(&mut out, 118));
        assert!(out
            .iter()
            .all(|s| s.is_finite() && s.abs() <= PEAK_LIMIT + 1e-6));
        assert!((out[0] - PEAK_LIMIT).abs() < 1e-6);
        assert_eq!(out[0], -2. * out[1]);
        assert_eq!(out[2], -4. * out[3]);
        assert_eq!(out[4], 0.);
        for _ in 0..80 {
            b.ingest(&[0.02; 480], 1);
            b.write(&mut out, 106);
        }
        assert!((out[958] - 0.02 * gain_for(106)).abs() < 0.0001);
    }
    #[test]
    fn drift_and_backlog_are_bounded() {
        let mut bridge = Bridge::new(960);
        bridge.ingest(&[-1.; 960], 1);
        bridge.ingest(&[1.; 480], 1);
        assert_eq!(bridge.dropped, 480);
        assert_eq!(bridge.queue.len(), 960);
        assert_eq!(bridge.queue.back(), Some(&[1., 1.]));
        let mut dest = [0.; 960];
        for i in 0..2000 {
            bridge.ingest(&[0.1; 481][..480 + usize::from(i % 40 == 0)], 1);
            bridge.write(&mut dest, 50);
        }
        assert_eq!(bridge.queue.len(), 480);
        assert_eq!(bridge.dropped, 1010);
    }
    // Explicit hardware check only. Never plays back samples or writes them to disk.
    #[test]
    #[ignore = "Requires the HX Stomp & Razer USB pair"]
    fn hardware_silent() {
        let s = Shared::default();
        s.analyze.store(true, Relaxed);
        let stats = connect::<true>(&s, Some(Duration::from_secs(6))).unwrap();
        println!("WASAPI at 48000 Hz (muted): {stats:?}");
        assert!(s.ready.load(Relaxed));
        assert!(stats.captured > 240000 && stats.delivered > 240000);
        assert!(stats.dropped < 960);
    }
}

#[test]
fn repeated_articulation_rearms_but_hold_does_not() {
    let mut t = PitchWindow::default();
    let mut held = PitchWindow::default();
    for _ in 0..4 {
        for i in 0..24_000 {
            let note = 0.12 * (std::f32::consts::TAU * 55. * i as f32 / 48000.).sin();
            held.add(&[note], 1);
            t.add(&[if i < 20000 { note } else { note * 0.08 }], 1);
        }
    }
    assert_eq!(held.attack.serial, 0);
    assert_eq!(t.attack.serial, 3);
}

#[test]
fn simulated_loss_keeps_note_until_manual_resume() {
    use crate::{app::App, data};
    let mut app = App::new(data::fresh());
    app.readonly = true;
    app.go(1);
    app.monitor.simulate();
    app.act(("coach_hx", 0));
    app.coach.follow.as_mut().unwrap().index = 2;
    app.monitor.stop();
    app.monitor.task = Some(thread::spawn(|| Err(LOST)));
    while !app.monitor.task.as_ref().unwrap().is_finished() {
        thread::yield_now()
    }
    app.tick();
    assert!(app.coach.follow.is_none() && !app.monitor.active());
    assert_eq!(app.study.resume, Some(2));
    app.monitor.simulate();
    app.tick();
    assert!(app.coach.follow.is_none());
    app.act(("coach_hx", 0));
    assert_eq!(app.coach.follow.as_ref().unwrap().index, 2);
}
#[test]
#[ignore = "Requires the HX Stomp & Razer USB pair; muted"]
fn muted_under_render_load() {
    use crate::{
        app::App,
        data,
        draw::{Art, Canvas},
    };
    let mut a = App::new(data::fresh());
    a.readonly = true;
    a.p["reduce"] = true.into();
    let art = Art::new();
    let mut c = Canvas::screen(1280, 840);
    for phase in 0..3 {
        a.go(if phase == 2 { 11 } else { 0 });
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        let job = thread::spawn(move || connect::<true>(&state, Some(Duration::from_secs(6))));
        while !shared.ready.load(Relaxed) && !job.is_finished() {
            thread::sleep(Duration::from_millis(3))
        }
        let mut times = vec![];
        while !job.is_finished() {
            if phase == 1 {
                a.go(times.len() % 16)
            }
            if phase == 2 {
                a.live = true;
                a.takes[0] = vec![100; crate::audio::RATE * 2 + times.len()];
            }
            let start = Instant::now();
            a.render(&mut c, &art);
            times.push(start.elapsed().as_micros());
            thread::sleep(Duration::from_millis(if phase == 0 { 80 } else { 16 }));
        }
        let stats = job.join().unwrap().unwrap();
        times.sort_unstable();
        assert!(times.len() >= 20);
        assert!(stats.captured > 240000 && stats.delivered > 240000);
        println!(
            "STRESS phase={phase} n={} p95_us={} discontinuities={} drop={} frames={} captured={}",
            times.len(),
            times[(times.len() * 95).div_ceil(100) - 1],
            stats.discontinuities,
            stats.dropped,
            stats.delivered,
            stats.captured
        );
    }
}
