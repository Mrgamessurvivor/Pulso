use crate::music::*;
use std::{f32::consts::TAU, ptr::null_mut};
use windows_sys::Win32::Media::Audio::*;
pub const RATE: usize = 22050;
pub fn hz(m: i32) -> f32 {
    440. * 2f32.powf((m - 69) as f32 / 12.)
}
pub struct Mixer {
    pub a: Vec<f32>,
    pub beat: f32,
    pub volume: f32,
    pub fx: [i32; 3],
}
impl Mixer {
    pub fn new(bpm: i32, beats: f32, volume: i32, fx: [i32; 3]) -> Self {
        let beat = RATE as f32 * 60. / bpm as f32;
        Self {
            a: vec![0.; (beats * beat) as usize],
            beat,
            volume: volume as f32 / 100.,
            fx,
        }
    }
    // 0 bass, 1 piano, 2 click, 3 kick, 4 brush, 5 drone
    pub fn add(&mut self, b: f32, len: f32, m: i32, kind: u8, g: f32) {
        let start = (b * self.beat) as usize;
        if start >= self.a.len() || m == 0 {
            return;
        }
        let rate = RATE as f32;
        let dt = 1. / rate;
        let step = TAU * hz(m) * dt;
        let size = ((len * self.beat) as usize).min(self.a.len() - start);
        let mut noise = 12345u32;
        for (i, v) in self.a[start..start + size].iter_mut().enumerate() {
            let t = i as f32 * dt;
            let x = i as f32 * step;
            let s = match kind {
                0 => {
                    (x.sin()
                        + 0.48 * (2. * x).sin()
                        + 0.23 * (3. * x).sin()
                        + 0.12 * (5. * x).sin() * (-12. * t).exp())
                        * (-2.1 * t).exp()
                }
                1 => {
                    (x.sin() + 0.36 * (2.003 * x).sin() + 0.15 * (3.002 * x).sin())
                        * (-2.6 * t).exp()
                }
                2 => x.sin() * (-54. * t).exp(),
                3 => (TAU * 52. * t - 7. * (-55. * t).exp()).sin() * (-15. * t).exp(),
                4 => {
                    noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
                    (noise as i32 as f32 / i32::MAX as f32) * (-29. * t).exp()
                }
                _ => (x.sin() + 0.25 * (x * 2.).sin()) * (t * 5.).min(1.),
            };
            *v += g
                * s
                * (t * if kind == 2 { 3200. } else { 230. }).min(1.)
                * ((size - i) as f32 * dt * 50.).min(1.);
        }
    }
    pub fn clicks(&mut self, count: usize, meter: usize, quiet: bool) {
        for i in 0..count {
            if quiet && i >= meter && (i / meter) % 2 == 0 {
                continue;
            }
            self.add(
                i as f32,
                0.32,
                if i % meter == 0 { 91 } else { 84 },
                2,
                0.48,
            )
        }
    }
    pub fn pattern(&mut self, count: usize, meter: usize, mode: i32, lead: usize) {
        for i in 0..count {
            let pulse = i % meter;
            let backbeat = matches!(pulse, 1 | 3);
            if i >= lead && mode == 2 && !backbeat {
                continue;
            }
            let strong = if i < lead || mode == 0 {
                pulse == 0
            } else {
                backbeat
            };
            self.add(i as f32, 0.3, if strong { 91 } else { 84 }, 2, 0.47)
        }
    }
    pub fn line(&mut self, line: &Line, mut start: f32) {
        for &(beat, len, m) in &line.plan.voices {
            self.add(start + beat, len, m, 1, 0.20);
        }

        for (&m, &d) in line.notes.iter().zip(&line.dur) {
            self.add(start, d * 0.94, m, 0, 0.63);
            start += d
        }
    }
    pub fn finish(mut self) -> Vec<i16> {
        let [comp, chorus, delay] = self.fx.map(|x| x as f32 / 100.);
        for i in 0..self.a.len() {
            if chorus > 0. && i > 600 {
                let k = (420. + 110. * (i as f32 * 0.0002).sin()) as usize;
                self.a[i] += self.a[i - k] * chorus * 0.52
            }
            let n = (self.beat * 0.75) as usize;
            if delay > 0. && i >= n {
                self.a[i] += self.a[i - n] * delay * 0.59
            }
        }
        self.a
            .into_iter()
            .map(|x| ((x * (1. + comp * 2.)).tanh() * self.volume * 29800.) as i16)
            .collect()
    }
}
pub fn wav(s: &[i16]) -> Vec<u8> {
    let n = (s.len() * 2) as u32;
    let mut a = b"RIFF".to_vec();
    a.extend((36 + n).to_le_bytes());
    a.extend(b"WAVEfmt ");
    for i in [16u32, 65537, RATE as u32, RATE as u32 * 2, 1048578] {
        a.extend(i.to_le_bytes())
    }
    a.extend(b"data");
    a.extend(n.to_le_bytes());
    for x in s {
        a.extend(x.to_le_bytes())
    }
    a
}
fn fmt() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: 1,
        nChannels: 1,
        nSamplesPerSec: RATE as u32,
        nAvgBytesPerSec: 2 * RATE as u32,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    }
}
struct Chunk {
    samples: Vec<i16>,
    head: Box<WAVEHDR>,
}
impl Chunk {
    fn new(mut samples: Vec<i16>) -> Self {
        let mut head = Box::<WAVEHDR>::default();
        head.lpData = samples.as_mut_ptr().cast();
        head.dwBufferLength = (samples.len() * 2) as u32;
        Self { samples, head }
    }
}
const HEAD: u32 = std::mem::size_of::<WAVEHDR>() as u32;
pub enum Output {
    Basic(Clip),
    Band(crate::trio::Stream),
}
impl Output {
    pub fn start(samples: Vec<i16>, repeat: bool, lead: usize) -> Option<Self> {
        Clip::start(samples, repeat, lead).map(Self::Basic)
    }
    pub fn seconds(&self) -> Option<f32> {
        match self {
            Self::Basic(x) => x.seconds(),
            Self::Band(b) => Some(b.seconds()),
        }
    }
}
pub struct Clip {
    h: HWAVEOUT,
    block: Chunk,
    intro: Option<Chunk>,
}
impl Clip {
    pub fn start(mut samples: Vec<i16>, repeat: bool, lead: usize) -> Option<Self> {
        unsafe {
            let mut h = null_mut();
            if waveOutOpen(&mut h, WAVE_MAPPER, &fmt(), 0, 0, 0) != 0 {
                return None;
            }
            let intro = if repeat && lead > 0 && lead < samples.len() {
                let tail = samples.split_off(lead);
                Some(Chunk::new(std::mem::replace(&mut samples, tail)))
            } else {
                None
            };
            let mut t = Self {
                h,
                block: Chunk::new(samples),
                intro,
            };
            if let Some(intro) = t.intro.as_mut() {
                let header = &mut *intro.head;
                if waveOutPrepareHeader(h, header, HEAD) != 0 || waveOutWrite(h, header, HEAD) != 0
                {
                    return None;
                }
            }
            let p = &mut *t.block.head;
            if repeat {
                p.dwFlags = WHDR_BEGINLOOP | WHDR_ENDLOOP;
                p.dwLoops = 0xffff_ffff
            }
            if waveOutPrepareHeader(h, p, HEAD) != 0 || waveOutWrite(h, p, HEAD) != 0 {
                return None;
            }
            Some(t)
        }
    }
    pub fn seconds(&self) -> Option<f32> {
        unsafe {
            use windows_sys::Win32::Media::*;
            let mut t = MMTIME::default();
            t.wType = TIME_SAMPLES;
            if waveOutGetPosition(self.h, &mut t, std::mem::size_of::<MMTIME>() as u32) != 0 {
                return None;
            }
            match t.wType {
                TIME_SAMPLES => Some(t.u.sample as f32 / RATE as f32),
                TIME_MS => Some(t.u.ms as f32 / 1000.),
                TIME_BYTES => Some(t.u.cb as f32 / (2 * RATE) as f32),
                _ => None,
            }
        }
    }
}
impl Drop for Clip {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.h);
            if let Some(i) = self.intro.as_mut() {
                waveOutUnprepareHeader(self.h, &mut *i.head, HEAD);
            }
            waveOutUnprepareHeader(self.h, &mut *self.block.head, HEAD);
            waveOutClose(self.h);
        }
    }
}
pub struct Mic {
    h: HWAVEIN,
    chunks: Vec<Chunk>,
    idx: usize,
    pub data: Vec<i16>,
}
impl Mic {
    pub fn devices() -> Vec<String> {
        unsafe {
            let mut names = vec!["Predeterminado".into()];
            for i in 0..waveInGetNumDevs() {
                let mut d = WAVEINCAPSW::default();
                waveInGetDevCapsW(
                    i as usize,
                    &mut d,
                    std::mem::size_of::<WAVEINCAPSW>() as u32,
                );
                let a = d.szPname;
                names.push(String::from_utf16_lossy(&a).trim_matches('\0').to_string())
            }
            names
        }
    }
    pub fn start(device: usize) -> Option<Self> {
        unsafe {
            let mut h = null_mut();
            if waveInOpen(&mut h, (device as u32).wrapping_sub(1), &fmt(), 0, 0, 0) != 0 {
                return None;
            }
            let mut mic = Self {
                h,
                chunks: vec![],
                idx: 0,
                data: vec![],
            };
            for _ in 0..10 {
                mic.chunks.push(Chunk::new(vec![0; 882]));
                let head = &mut *mic.chunks.last_mut()?.head;
                if waveInPrepareHeader(h, head, HEAD) != 0 || waveInAddBuffer(h, head, HEAD) != 0 {
                    return None;
                }
            }
            if waveInStart(h) != 0 {
                return None;
            }
            Some(mic)
        }
    }
    pub fn poll(&mut self) {
        unsafe {
            for _ in 0..self.chunks.len() {
                let c = &mut self.chunks[self.idx];
                let p = &mut *c.head;
                if (std::ptr::addr_of!(p.dwFlags).read_unaligned() & WHDR_DONE) == 0 {
                    break;
                }
                let n = (p.dwBytesRecorded as usize / 2).min(c.samples.len());
                self.data.extend_from_slice(&c.samples[..n]);
                p.dwBytesRecorded = 0;
                waveInAddBuffer(self.h, p, HEAD);
                self.idx = (self.idx + 1) % self.chunks.len();
            }
        }
    }
}
impl Drop for Mic {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.h);
            for c in &mut self.chunks {
                waveInUnprepareHeader(self.h, &mut *c.head, HEAD);
            }
            waveInClose(self.h);
        }
    }
}
pub struct Midi(HMIDIIN);
impl Midi {
    pub fn open(window: usize, dev: u32) -> Option<Self> {
        unsafe {
            let mut h = null_mut();
            if midiInOpen(&mut h, dev, window, 0, CALLBACK_WINDOW) != 0 {
                return None;
            }
            let x = Self(h);
            if midiInStart(h) != 0 {
                return None;
            }
            Some(x)
        }
    }
    pub fn count() -> u32 {
        unsafe { midiInGetNumDevs() }
    }
}
impl Drop for Midi {
    fn drop(&mut self) {
        unsafe {
            midiInStop(self.0);
            midiInClose(self.0);
        }
    }
}
// YIN cumulative mean difference with parabolic interpolation
pub const FULL_WINDOW: usize = 3584;
pub fn detect(data: &[i16]) -> Option<(i32, f32)> {
    if data.len() < FULL_WINDOW {
        return None;
    }
    estimate(data)
}
pub fn estimate(data: &[i16]) -> Option<(i32, f32)> {
    if data.len() < 1850 {
        return None;
    }
    let short = data.len() < FULL_WINDOW;
    let s: Vec<_> = data[data.len().saturating_sub(FULL_WINDOW)..]
        .iter()
        .step_by(2)
        .map(|&v| v as f32)
        .collect();
    if s.iter().map(|n| n * n).sum::<f32>() < s.len() as f32 * 70. * 70. {
        return None;
    }
    let mut a = [1f32; 420];
    let mut sum = 0.;
    for k in 1..420 {
        let mut v = 0.;
        for i in 0..1200.min(s.len() - 420) {
            v += (s[i] - s[i + k]).powi(2)
        }
        sum += v;
        a[k] = v * k as f32 / sum.max(1.);
        if k > 30 && a[k - 1] < (if short { 0.10 } else { 0.18 }) && a[k] > a[k - 1] {
            let (l, m, r) = (a[k - 2], a[k - 1], a[k]);
            let t = (k - 1) as f32 + 0.5 * (l - r) / (l - 2. * m + r).max(0.0000001);
            let p = 69. + 12. * (RATE as f32 / (2. * t * 440.)).log2();
            if short && (s.len() as f32 / t < 3. || (p - p.round()).abs() > 0.33) {
                return None;
            }
            return Some((p.round() as i32, (p - p.round()) * 100.));
        }
    }
    None
}
#[test]
fn bass() {
    assert!(detect(&vec![0; 4096]).is_none());
    for m in 23..63 {
        let mut a = Mixer::new(80, 1., 70, [0; 3]);
        a.add(0., 1., m, 0, 0.8);
        let b = a.finish();
        let (p, c) = detect(&b[..5500]).unwrap();
        assert_eq!(p, m);
        assert!(c.abs() < 4., "{c}");
        assert_eq!(wav(&b).len(), 44 + b.len() * 2)
    }
}

// Short RMS windows separate repeated attacks even when the pitch stays the same.
pub fn attacks(samples: &[i16]) -> Vec<usize> {
    let hop = RATE / 100;
    let env: Vec<f32> = samples
        .chunks_exact(hop)
        .map(|win| (win.iter().map(|x| (*x as f32).powi(2)).sum::<f32>() / hop as f32).sqrt())
        .collect();
    let floor = env.iter().copied().fold(0f32, f32::max).mul_add(0.075, 80.);
    let mut peaks = Vec::new();
    for i in 3..env.len().saturating_sub(1) {
        let prev = env[i - 3..i].iter().sum::<f32>() / 3.;
        if env[i] > floor
            && env[i] > prev * 1.9
            && env[i + 1] > floor * 0.65
            && peaks.last().is_none_or(|p| i * hop > p + RATE / 8)
        {
            peaks.push(i * hop)
        }
    }
    peaks
}
#[cfg(test)]
pub fn calibration(data: &[i16]) -> Option<i32> {
    calibration_stats(data).map(|a| a.0)
}
pub fn calibration_stats(data: &[i16]) -> Option<(i32, u32)> {
    let peaks = attacks(data);
    let mut offsets = Vec::new();
    for t in 4..12 {
        let target = RATE * t;
        if let Some(&a) = peaks
            .iter()
            .filter(|&&i| i + RATE / 4 >= target && i <= target + RATE * 45 / 100)
            .min_by_key(|&&i| target.abs_diff(i))
        {
            let end = (a + RATE / 5).min(data.len());
            if detect(&data[a..end]).is_some_and(|(p, _)| p == 33) {
                offsets.push((a as i32 - target as i32) * 1000 / RATE as i32)
            }
        }
    }
    if offsets.len() < 6 {
        return None;
    }
    offsets.sort();
    let med = offsets[offsets.len() / 2];
    let mut dev: Vec<_> = offsets.iter().map(|v| v.abs_diff(med)).collect();
    dev.sort();
    (dev[dev.len() / 2] <= 65).then_some((med, dev[dev.len() / 2]))
}
#[cfg(test)]
pub fn evaluate(data: &[i16], line: &Line, bpm: i32, cal: i32) -> (usize, usize, usize) {
    let mut at = attacks(data);
    let mut correct = 0;
    let mut count = 0;
    let mut error = 0;
    let beat = RATE as f32 * 60. / bpm as f32;
    let mut b = line.meter as f32;
    for (&m, &dur) in line.notes.iter().zip(&line.dur) {
        if m > 0 {
            let goal = (b * beat + cal as f32 * RATE as f32 / 1000.) as usize;
            if let Some((ix, &pos)) = at
                .iter()
                .enumerate()
                .min_by_key(|&(_, &i)| i.abs_diff(goal))
            {
                let dif = pos.abs_diff(goal);
                if dif < (RATE / 4).min((beat * dur * 0.47) as usize) {
                    count += 1;
                    error += dif;
                    at.remove(ix);
                    if detect(&data[pos..(pos + RATE / 5).min(data.len())])
                        .is_some_and(|(n, _)| n == m)
                    {
                        correct += 1;
                    }
                }
            }
        }
        b += dur;
    }
    (correct, count, error * 1000 / RATE / count.max(1))
}
#[test]
fn calibration_and_timing() {
    let mut m = Mixer::new(60, 13., 60, [0; 3]);
    let lag = 0.094;
    let l = Line::new(vec![33; 8]);
    m.line(&l, 4. + lag);
    let samples = m.finish();
    let offset = calibration(&samples).unwrap();
    assert!((offset - 94).abs() < 15);
    let (p, n, ms) = evaluate(&samples, &l, 60, offset);
    assert_eq!((p, n), (8, 8));
    assert!(ms < 15);
    assert!(calibration(&vec![0; RATE * 13]).is_none())
}
