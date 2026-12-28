//! Lesson-local audio. The profile and its exports never contain samples.
use crate::{
    app::App,
    audio::*,
    data::{self, V},
    draw::*,
    files,
    music::Line,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    mem,
    path::{Path, PathBuf},
};
#[derive(Default)]
struct Bank {
    audio: [Vec<i16>; 2],
    results: [String; 2],
    meta: [V; 2],
    slot: usize,
}
#[derive(Default)]
pub struct Vault {
    banks: BTreeMap<usize, Bank>,
    key: Option<usize>,
    meta: [V; 2],
    pub recover: bool,
    pub details: bool,
    pub page: usize,
    pub checkpoint: usize,
    pub route: String,
    pub spread: i32,
    pub sens: usize,
}
const FREE: usize = 24;
fn root() -> PathBuf {
    data::home().with_extension("tomas")
}
fn store(path: &Path, a: &[i16], v: &V) -> io::Result<()> {
    let meta = v.dump();
    let mut b = (meta.len() as u32).to_le_bytes().to_vec();
    b.extend(meta.as_bytes());
    b.extend(wav(a));
    data::save_bytes(path, &b)
}
fn restore(path: &Path) -> Option<(Vec<i16>, V)> {
    if fs::metadata(path).ok()?.len() > 5_000_000 {
        return None;
    }
    let b = fs::read(path).ok()?;
    let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    if n > 250000 {
        return None;
    }
    let v = data::json(std::str::from_utf8(b.get(4..4 + n)?).ok()?)?;
    let samples = b.get(n + 48..)?;
    if samples.is_empty() || samples.len() % 2 != 0 {
        return None;
    }
    let a: Vec<_> = samples
        .chunks_exact(2)
        .map(|p| i16::from_le_bytes([p[0], p[1]]))
        .collect();
    (wav(&a) == b[n + 4..]).then_some((a, v))
}
pub fn export(path: &Path, samples: &[i16]) -> Result<(), String> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| "Elige un nombre nuevo y una carpeta con permiso de escritura.")?;
    let bytes = wav(samples);
    f.write_all(&bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| "No se pudo completar el WAV. La toma sigue disponible.")?;
    drop(f);
    if fs::read(path).ok().as_ref() != Some(&bytes) {
        return Err("No se pudo verificar el WAV. Conservamos la toma.".into());
    }
    Ok(())
}
fn rms(a: &[i16]) -> f32 {
    (a.iter().map(|i| (*i as f32).powi(2)).sum::<f32>() / a.len().max(1) as f32).sqrt()
}
fn analyze(a: &[i16], l: &Line, bpm: i32, cal: i32) -> V {
    let mut m = V::default();
    m["title"] = l.title.clone().into();
    let mut peaks = attacks(a);
    let beat = RATE as f32 * 60. / bpm.max(1) as f32;
    let mut t = l.meter as f32 * beat + cal as f32 * RATE as f32 / 1000.;
    peaks.retain(|p| *p + RATE / 4 >= t as usize);
    let mut times = vec![];
    let mut anchors = vec![];
    let mut markers = vec![];
    let mut pitch_hits = 0;
    let (mut total, mut good, mut missed, mut rests, mut short, mut unsure) = (0, 0, 0, 0, 0, 0);
    let peak = a.chunks(RATE / 20).map(rms).fold(0., f32::max);
    let loud = |start: usize, end: usize| {
        rms(a.get(start..end.min(a.len())).unwrap_or_default()) > (peak * 0.08).max(70.)
    };
    for (i, (&pitch, &dur)) in l.notes.iter().zip(&l.dur).enumerate() {
        let goal = t as usize;
        let size = (beat * dur) as usize;
        t += beat * dur;
        let bar = l.bar_of(i);
        let mut bad = true;
        anchors.push(goal);
        let mut mark = "";
        let text = if pitch <= 0 {
            if peaks
                .iter()
                .any(|p| *p >= goal + size / 10 && *p < goal + size * 8 / 10)
                || loud(goal + size / 4, goal + size * 3 / 4)
            {
                rests += 1;
                if peaks
                    .iter()
                    .any(|p| *p >= goal && *p < goal + size * 8 / 10)
                {
                    "Ataque durante el silencio".to_string()
                } else {
                    "Apaga la nota anterior".into()
                }
            } else if a.len() < goal + size * 3 / 4 {
                rests += 1;
                "Silencio incompleto".into()
            } else {
                bad = false;
                "Silencio respetado".into()
            }
        } else {
            total += 1;
            let target = peaks
                .iter()
                .enumerate()
                .min_by_key(|(_, p)| p.abs_diff(goal))
                .map(|(j, p)| (j, *p));
            if let Some((j, pos)) =
                target.filter(|(_, p)| p.abs_diff(goal) < (RATE / 4).min(size * 46 / 100))
            {
                peaks.remove(j);
                let dt = (pos as i32 - goal as i32) * 1000 / RATE as i32;
                times.push(dt);
                let end = (pos + RATE / 5).min(a.len()).min(pos + size);
                let sound = detect(&a[pos..end]);
                if sound.is_some_and(|(n, _)| n == pitch) {
                    pitch_hits += 1;
                }
                let desc = match sound {
                    None => {
                        mark = "Duda";
                        unsure += 1;
                        "Señal dudosa".into()
                    }
                    Some((n, _)) if n != pitch => {
                        mark = "Altura";
                        format!("Sonó {}{}", crate::music::note(n, false), n / 12 - 1)
                    }
                    _ if dur >= 1. && !loud(pos + size * 55 / 100, pos + size * 72 / 100) => {
                        mark = "Corta";
                        short += 1;
                        let last = (0..dur as usize)
                            .take_while(|j| {
                                loud(
                                    pos + (*j as f32 * beat) as usize,
                                    pos + ((*j as f32 + 0.5) * beat) as usize,
                                )
                            })
                            .count();
                        format!("Duró ≈ {} de {} pulsos", last, dur)
                    }
                    _ if dt.abs() > 120 => {
                        mark = if dt < 0 { "Antes" } else { "Tarde" };
                        "Repite el pulso".into()
                    }
                    _ => {
                        bad = false;
                        good += 1;
                        "Bien".into()
                    }
                };
                format!("{}    ·    {desc}    ·    {dt:+} ms", l.display(i, false))
            } else {
                mark = "Falta";
                missed += 1;
                format!("Faltó {}", l.display(i, false))
            }
        };
        if pitch == 0 && bad {
            mark = "Silencio"
        }
        markers.push(mark.to_string());
        if bad && m["first"].n() == 0 {
            m["first"] = (i + 1).into();
        }
        m["steps"]
            .list()
            .push(format!("Compás {bar}    ·    {}    ·    {text}", i + 1).into());
    }
    let count = times.len().max(1) as i32;
    let signed = times.iter().sum::<i32>() / count;
    let err = times.iter().map(|n| n.abs()).sum::<i32>() / count;
    let spread = times.iter().map(|n| (n - signed).abs()).sum::<i32>() / count;
    m["spread"] = spread.into();
    m["pitch"] = pitch_hits.into();
    for p in &peaks {
        if let Some((j, _)) = anchors
            .iter()
            .enumerate()
            .min_by_key(|(_, g)| g.abs_diff(*p))
        {
            if !markers[j].contains('+') {
                markers[j].push_str(" +extra");
            }
            if m["first"].n() == 0 {
                m["first"] = (j + 1).into()
            }
        }
    }
    m["marks"] = V::A(markers.into_iter().map(V::from).collect());
    m["notes"] = format!("{:?}/{:?}", l.notes, l.dur).into();
    let full = a.len() + RATE / 20 >= t as usize;
    let win = full && good == total && total > 0 && rests == 0 && peaks.is_empty();
    m["win"] = win.into();
    m["mean"] = signed.into();
    m["error"] = err.into();
    m["total"] = total.into();
    m["good"] = good.into();
    m["summary"]=format!("{pitch_hits}/{total} alturas   ·   {missed} ausentes   ·   {} extra   ·   {short} cortas   ·   {rests} silencios fallidos   ·   {unsure} dudosas{}",peaks.len(),if full{""}else{"   ·   Incompleta"}).into();
    m["timing"] = if times.is_empty() {
        "Sin ataques alineados".into()
    } else {
        format!(
            "{} ms {}   ·   variación {spread} ms",
            signed.abs(),
            if signed < 0 { "antes" } else { "después" }
        )
        .into()
    };
    m
}
fn calibration_route(device: usize) -> String {
    use windows_sys::Win32::Media::Audio::*;
    // Ask the mapper for the actual endpoint behind the default device.
    unsafe {
        let mut i = u32::MAX;
        let mut o = u32::MAX;
        let mut status = 0u32;
        let mapper = u32::MAX as usize as *mut std::ffi::c_void;
        if device == 0 {
            waveInMessage(
                mapper,
                windows_sys::Win32::Media::Multimedia::DRVM_MAPPER_PREFERRED_GET,
                &mut i as *mut _ as usize,
                &mut status as *mut _ as usize,
            );
        } else {
            i = (device - 1) as u32;
        }
        waveOutMessage(
            mapper,
            windows_sys::Win32::Media::Multimedia::DRVM_MAPPER_PREFERRED_GET,
            &mut o as *mut _ as usize,
            &mut status as *mut _ as usize,
        );
        let mut src = WAVEINCAPSW::default();
        let mut dst = WAVEOUTCAPSW::default();
        waveInGetDevCapsW(i as usize, &mut src, mem::size_of_val(&src) as u32);
        waveOutGetDevCapsW(o as usize, &mut dst, mem::size_of_val(&dst) as u32);
        let a = src.szPname;
        let b = dst.szPname;
        format!(
            "{} · {} · {RATE}",
            String::from_utf16_lossy(&a).trim_matches('\0'),
            String::from_utf16_lossy(&b).trim_matches('\0')
        )
    }
}

impl App {
    pub fn switch_bank(&mut self) {
        let key = self.line.plan.lesson.unwrap_or(FREE);
        self.vault.details = false;
        self.vault.page = 0;
        if self.vault.key != Some(key) {
            if let Some(old) = self.vault.key {
                self.vault.banks.insert(
                    old,
                    Bank {
                        audio: mem::take(&mut self.takes),
                        results: mem::take(&mut self.results),
                        meta: mem::take(&mut self.vault.meta),
                        slot: self.idx[12],
                    },
                );
            }
            let bank = self.vault.banks.remove(&key).unwrap_or_default();
            self.takes = bank.audio;
            self.results = bank.results;
            self.vault.meta = bank.meta;
            self.idx[12] = bank.slot;
            self.vault.key = Some(key);
        }
        self.reported = self.results[self.idx[12]].clone();
    }
    pub fn device_settings(&mut self) {
        let old = mem::replace(&mut self.vault.route, calibration_route(self.idx[11]));
        if !old.is_empty()
            && old != self.vault.route
            && self.p["deviceCal"][&self.vault.route]["date"]
                .s()
                .is_empty()
        {
            self.say("Equipo distinto. Calibra con ocho negras para ajustar la evaluación.");
        }
        let r = &self.p["deviceCal"][&self.vault.route];
        self.vault.spread = r["spread"].n();
        self.p["lab"]["cal"] = r["offset"].n().clamp(-250, 450).into();
    }
    pub fn save_cal(&mut self, offset: i32, spread: i32) {
        self.vault.spread = spread;
        self.p["lab"]["cal"] = offset.into();
        let v = &mut self.p["deviceCal"][&self.vault.route];
        v["offset"] = offset.into();
        v["spread"] = spread.into();
        v["date"] = data::date().into();
    }
    fn all_audio(&self) -> impl Iterator<Item = (usize, usize, &[i16], &V)> {
        self.vault
            .banks
            .iter()
            .map(|(k, b)| (*k, &b.audio, &b.meta))
            .chain(std::iter::once((
                self.vault.key.unwrap_or(FREE),
                &self.takes,
                &self.vault.meta,
            )))
            .flat_map(|(k, a, v)| {
                (0..2).filter_map(move |i| {
                    (!a[i].is_empty()).then_some((k, i, a[i].as_slice(), &v[i]))
                })
            })
    }
    pub fn pending(&self) -> bool {
        self.all_audio().any(|(_, _, _, m)| !m["saved"].yes())
    }
    pub fn save_all(&mut self) -> bool {
        if !self.pending() {
            self.say("Todas las tomas disponibles están guardadas.");
            return true;
        }
        let Some(base) = files::dialog(self.window, "wav") else {
            return false;
        };
        let name = base.file_stem().unwrap_or_default().to_string_lossy();
        let mut saved = vec![];
        let mut fail = None;
        for (key, i, a, m) in self.all_audio() {
            if m["saved"].yes() {
                continue;
            }
            let prefix = if key == FREE {
                "Libre".to_string()
            } else {
                format!("L{:02}", key + 1)
            };
            let path = base.with_file_name(format!("{name}-{prefix}-{}.wav", ["A", "B"][i]));
            if let Err(e) = export(&path, a) {
                fail = Some(e);
                break;
            }
            saved.push((key, i));
        }
        for (k, i) in saved {
            if let Some(b) = self.vault.banks.get_mut(&k) {
                b.meta[i]["saved"] = true.into()
            } else {
                self.saved_take(i)
            }
        }
        if let Some(e) = fail {
            self.say(e);
            false
        } else {
            self.say("Tomas WAV verificadas por lección.");
            true
        }
    }
    pub fn saved_take(&mut self, i: usize) {
        self.vault.meta[i]["saved"] = true.into()
    }
    pub fn remember_position(&mut self) {
        if self.readonly || !self.vault.recover {
            return;
        }
        if let Some(id) = self.line.plan.lesson {
            let mut state = V::default();
            state["lesson"] = id.into();
            state["page"] = self.idx[6].into();
            state["key"] = self.study.key.into();
            state["variant"] = self.study.variant.into();
            state["help"] = self.study.help.into();
            if data::save(&root().join("cursor.json"), &state.dump()).is_err() {
                self.say("No se pudo guardar el punto de práctica.")
            }
        }
    }
    pub fn load_recovery(&mut self) {
        self.recover_banks(true)
    }
    fn recover_banks(&mut self, resume: bool) {
        if self.readonly || !root().join("activo").is_file() {
            return;
        }
        self.vault.recover = true;
        if resume {
            if let Some(m) = files::bounded(&root().join("cursor.json"), 8192)
                .ok()
                .and_then(|b| data::json(std::str::from_utf8(&b).ok()?))
            {
                self.idx[1] = m["lesson"].n().clamp(0, 23) as usize;
                self.study.key = m["key"].n().clamp(0, 11);
                self.study.variant = m["variant"].yes();
                self.study.help = m["help"].n().clamp(0, 2) as usize;
                self.go(1);
                self.idx[6] = (m["page"].n().max(0) as usize).min(self.line.pages().len() - 1);
            }
        }
        let mut count = 0;
        let mut bad = 0;
        for key in 0..=FREE {
            for i in 0..2 {
                let path = root().join(format!("{key}-{i}.take"));
                if !path.is_file() {
                    continue;
                }
                let Some((a, mut m)) = restore(&path) else {
                    bad += 1;
                    continue;
                };
                if self.vault.key == Some(key) {
                    if !self.takes[i].is_empty() {
                        continue;
                    }
                    m["saved"] = true.into();
                    self.takes[i] = a;
                    self.results[i] = format!("Recuperada   ·   {}", m["summary"].s());
                    self.vault.meta[i] = m;
                } else {
                    let bank = self.vault.banks.entry(key).or_default();
                    if !bank.audio[i].is_empty() {
                        continue;
                    }
                    m["saved"] = true.into();
                    bank.audio[i] = a;
                    bank.results[i] = format!("Recuperada   ·   {}", m["summary"].s());
                    bank.meta[i] = m;
                }
                count += 1;
            }
        }
        if count + bad > 0 {
            self.say(format!(
                "{count} tomas recuperadas en sus lecciones   ·   {bad} copias ilegibles"
            ))
        }
    }
    pub fn checkpoint(&mut self, n: usize) {
        if !self.vault.recover
            || self.readonly
            || !self.live
            || self.calibrating
            || n < self.vault.checkpoint + 4 * RATE
        {
            return;
        }
        self.vault.checkpoint = n;
        let i = self.idx[12];
        let key = self.vault.key.unwrap_or(FREE);
        if let Some(mic) = &self.mic {
            let mut v = V::default();
            v["summary"] = "Toma parcial recuperable".into();
            v["bpm"] = self.take_bpm.into();
            if store(&root().join(format!("{key}-{i}.take")), &mic.data, &v).is_err() {
                self.say("Sin copia de recuperación. Guarda en WAV al terminar.")
            }
        }
    }
    fn recover_toggle(&mut self) -> io::Result<()> {
        if self.readonly {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let flag = root().join("activo");
        if self.vault.recover {
            fs::remove_file(flag)?;
            self.vault.recover = false;
            self.say("Recuperación apagada. Las copias anteriores siguen en el PC.");
        } else {
            if self.all_audio().any(|(k,i,_,_)|root().join(format!("{k}-{i}.take")).is_file())&&!files::confirm(self.window,"Hay copias locales anteriores. ¿Sustituir las que coincidan con las tomas actuales y activar la recuperación?"){return Ok(())}
            data::save(&flag, "1")?;
            self.recover_banks(false);
            for (k, i, a, m) in self.all_audio() {
                store(&root().join(format!("{k}-{i}.take")), a, m)?;
            }
        }
        Ok(())
    }
    pub fn review_take(&mut self, i: usize) {
        let cal = self.p["lab"]["cal"].n().clamp(-250, 450);
        let mut v = analyze(&self.takes[i], &self.line, self.take_bpm, cal);
        let name = ["A", "B"][i];
        v["bpm"] = self.take_bpm.into();
        v["date"] = data::date().into();
        v["phrase"] = format!(
            "{:?}/{:?}/{}/{}/{}/{}/{}",
            self.line.notes,
            self.line.dur,
            self.line.meter,
            self.take_bpm,
            cal,
            self.vault.route,
            self.strings()
        )
        .into();
        v["setup"] = format!(
            "{} BPM   ·   Compensación {cal:+} ms   ·   {} cuerdas",
            self.take_bpm,
            self.strings()
        )
        .into();
        self.reported = format!("{name}   ·   {}", v["summary"].s());
        self.results[i] = self.reported.clone();
        if let Some(id) = self.line.plan.lesson {
            self.p["skills"][&id.to_string()]["trouble"] = v["first"].clone();
            if v["win"].yes() {
                let r = &mut self.p["skills"][&id.to_string()];
                r["stars"] = r["stars"].n().saturating_add(1).into();
                self.practice_credit(&format!("Toma {name}"));
                self.celebrate(
                    "¡Ganaste una estrella!",
                    format!("Lección {}   ·   Toma {name} completa", id + 1),
                );
            } else {
                self.celebrate("Toma terminada", "Abre Detalles para revisar cada pulso.")
            }
            self.persist();
        } else if v["win"].yes() {
            self.take_feedback(
                i,
                v["good"].n() as usize,
                v["total"].n() as usize,
                v["total"].n() as usize,
            )
        } else {
            self.celebrate("Toma terminada", "Revisa el detalle de cada nota.")
        }
        self.vault.meta[i] = v;
        if self.vault.recover && !self.readonly {
            let key = self.vault.key.unwrap_or(FREE);
            if store(
                &root().join(format!("{key}-{i}.take")),
                &self.takes[i],
                &self.vault.meta[i],
            )
            .is_err()
            {
                self.say("No se pudo respaldar la toma. Guárdala en WAV.")
            } else {
                self.saved_take(i)
            }
        }
    }
    pub fn annotated(&self) -> (Line, usize) {
        let mut l = self.line.clone();
        let m = &self.vault.meta[self.idx[12]];
        let mut start = 0;
        if !self.live && m["notes"].s() == format!("{:?}/{:?}", l.notes, l.dur) {
            l.plan.annotations = m["marks"].arr().iter().map(|v| v.s().to_string()).collect();
            start = m["first"].n().saturating_sub(1).max(0) as usize;
        }
        (l, start)
    }
    pub fn takes_action(&mut self, id: &str, z: i32) -> bool {
        match id {
            "recover" => {
                if self.recover_toggle().is_err() {
                    self.say("No se pudo completar la operación de recuperación. Comprueba el espacio y los permisos.")
                }
            }
            "save_all" => {
                self.halt_mic();
                self.save_all();
            }
            "details" => {
                if self.live {
                    self.say("Termina la toma antes de revisar.")
                } else {
                    self.vault.details = !self.vault.details;
                    self.vault.page = 0;
                    self.monitor.analyze(self.vault.details);
                }
            }
            "steps" => {
                let n = self.vault.meta[self.idx[12]]["steps"].count();
                self.vault.page = crate::app::wrap(self.vault.page, z, n.div_ceil(6).max(1));
            }
            "sens_reset" => {
                self.vault.sens = 0;
                self.p["hxLevels"] = V::default();
                self.load_levels();
                self.persist();
                self.say("Sensibilidad predeterminada.");
            }
            "sensitivity" => self.sensitivity(),
            _ => return false,
        }
        true
    }
    pub fn take_details(&self, d: &mut Canvas) {
        let i = self.idx[12];
        let a = &self.vault.meta[i];
        let b = &self.vault.meta[1 - i];
        d.label(
            257,
            103,
            790,
            50,
            &format!(
                "Mis tomas   /   {}",
                if a["title"].s().is_empty() {
                    "Comparar"
                } else {
                    a["title"].s()
                }
            ),
            26,
            FG,
            700,
        );
        d.btn(1070, 107, 172, 43, "Volver", ("details", 0), GREEN);
        for (j, m) in self.vault.meta.iter().enumerate() {
            let x = 257 + j as i32 * 498;
            d.card(x, 165, 487, 143);
            d.btn(
                x + 14,
                176,
                118,
                38,
                ["Toma A", "Toma B"][j],
                ("slot", j as i32),
                if i == j { ICE } else { SUB },
            );
            d.label(x + 143, 179, 326, 33, m["timing"].s(), 15, DIM, 600);
            d.para(
                x + 15,
                223,
                451,
                52,
                if m["summary"].s().is_empty() {
                    "Graba desde la lección para comparar."
                } else {
                    m["summary"].s()
                },
                16,
                FG,
            );
            d.t(x + 15, 277, 457, m["setup"].s(), 15, LILAC, false);
        }
        let msg = if a["phrase"].s().is_empty() || b["phrase"].s().is_empty() {
            "Compara dos tomas completas de la misma frase y con los mismos ajustes.".to_string()
        } else if a["phrase"] != b["phrase"] {
            "Cambió la frase, el tempo, las cuerdas o el equipo. Repite en las mismas condiciones."
                .into()
        } else {
            format!(
                "B frente a A    ·    {:+} notas correctas    ·    {:+} ms de error medio",
                self.vault.meta[1]["good"].n() - self.vault.meta[0]["good"].n(),
                self.vault.meta[1]["error"].n() - self.vault.meta[0]["error"].n()
            )
        };
        d.label(257, 316, 985, 46, &msg, 17, ICE, 600);
        d.card(257, 371, 985, 245);
        let steps = a["steps"].arr();
        if steps.is_empty() {
            d.label(283, 412, 893, 44, "Tu primera toma", 22, FG, 700);
            d.para(284,467,745,105,"Vuelve a la partitura y elige tu entrada. Pulsa Grabar, cuenta cuatro clics y toca. Aquí verás la altura y el pulso de cada nota.",18,DIM);
        }
        let n = self.vault.page.min(steps.len().saturating_sub(1) / 6);
        for (j, row) in steps.iter().skip(6 * n).take(6).enumerate() {
            d.label(276, 382 + 37 * j as i32, 781, 35, row.s(), 17, FG, 500);
        }
        if steps.len() > 6 {
            d.btn(1073, 389, 70, 39, "‹", ("steps", -1), SUB);
            d.btn(1151, 389, 70, 39, "›", ("steps", 1), SUB);
        }
        if !self.takes[i].is_empty() {
            d.btn(1073, 551, 148, 43, "Escuchar", ("take", 0), SUB);
        }
        d.t(
            257,
            634,
            980,
            format!(
                "{}   ·   Desvío típico {} ms   ·   Incluye tu reacción al clic.",
                self.vault.route, self.vault.spread
            ),
            15,
            DIM,
            false,
        );
        d.btn(
            257,
            687,
            339,
            48,
            [
                "Medir silencio HX",
                "Toca suave y pulsa aquí",
                "Toca fuerte y pulsa aquí",
            ][self.vault.sens],
            ("sensitivity", 0),
            ICE,
        );
        d.btn(
            257,
            742,
            339,
            40,
            "Restablecer sensibilidad",
            ("sens_reset", 0),
            SUB,
        );
        d.para(614,683,619,82,"Activa Oír bajo y mide los tres niveles para ajustar la detección. La ganancia de tus audífonos se mantiene.",17,FG);
    }
}

impl App {
    fn sensitivity(&mut self) {
        if !self.monitor.ready {
            self.say("Activa Oír bajo con la HX conectada.");
            return;
        }
        let Some(level) = self.monitor.measure() else {
            self.monitor.analyze(true);
            self.say("Espera un segundo y vuelve a medir.");
            return;
        };
        match self.vault.sens {
            0 => {
                self.p["hxLevels"]["noise"] = level.into();
                self.vault.sens = 1;
            }
            1 => {
                if level < self.p["hxLevels"]["noise"].n() * 2 + 10 {
                    self.say("Señal demasiado cercana al ruido. Prueba otra vez.");
                    return;
                }
                self.p["hxLevels"]["soft"] = level.into();
                self.vault.sens = 2;
            }
            _ => {
                let soft = self.p["hxLevels"]["soft"].n().max(1);
                if level <= soft {
                    self.say("Haz sonar la cuerda con más intensidad y vuelve a medir.");
                    return;
                }
                self.p["hxLevels"]["threshold"] = (self.p["hxLevels"]["noise"].n()
                    + (soft - self.p["hxLevels"]["noise"].n()) / 3)
                    .into();
                self.p["hxLevels"]["scale"] = (300 / soft).min(18000 / level).clamp(1, 16).into();
                self.vault.sens = 0;
                self.load_levels();
                self.persist();
                self.say("Sensibilidad HX guardada.");
            }
        }
    }
    pub fn load_levels(&mut self) {
        self.monitor.threshold = self.p["hxLevels"]["threshold"].n().clamp(0, 32767);
        self.monitor.level_scale = self.p["hxLevels"]["scale"].n().clamp(1, 16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(line: &Line) -> Vec<i16> {
        let mut pos = 4 * RATE;
        let mut samples = vec![0; pos + RATE * line.len() as usize];
        for (&m, &d) in line.notes.iter().zip(&line.dur) {
            let size = (d * RATE as f32) as usize;
            if m > 0 {
                for i in 0..size * 8 / 10 {
                    samples[pos + i] = (8500.
                        * (std::f32::consts::TAU * hz(m) * i as f32 / RATE as f32).sin())
                        as i16;
                }
            }
            pos += size;
        }
        samples
    }
    #[test]
    fn reward_only_for_clean_complete_take() {
        let mut a = App::new(data::fresh());
        a.readonly = true;
        a.idx[1] = 2;
        a.go(1);
        a.go(11);
        a.take_bpm = 60;
        let all = sample(&a.line);
        a.takes[0] = all[..8 * RATE].to_vec();
        a.review_take(0);
        assert_eq!(a.p["skills"]["2"]["stars"].n(), 0);
        a.takes[1] = all;
        a.review_take(1);
        assert_eq!(a.p["skills"]["2"]["stars"].n(), 1, "{}", a.reported);
        assert!(a.coach.has_award());
        assert_eq!(a.p["done"].count(), 0);
        assert_ne!(a.p["skills"]["2"]["played"].s(), "");
        a.go(1);
        a.idx[1] = 3;
        a.refresh_line();
        a.go(11);
        assert!(a.takes.iter().all(|s| s.is_empty()));
        a.go(1);
        a.idx[1] = 2;
        a.refresh_line();
        a.go(11);
        assert_eq!(a.takes[1].len(), 36 * RATE);
        assert_eq!(a.p["skills"]["2"]["stars"].n(), 1);
    }
    #[test]
    fn measured_rests_duration_and_signed_offsets() {
        let c = crate::music::Course::new();
        for id in [6, 7] {
            let l = crate::practice::lesson(&c, id, 5, 0, false);
            let mut a = sample(&l);
            assert!(analyze(&a, &l, 60, 0)["win"].yes());
            if id == 6 {
                a[9 * RATE..].fill(0)
            } else {
                a.copy_within(4 * RATE..4 * RATE + RATE / 4, 5 * RATE + RATE / 4);
            }
            let m = analyze(&a, &l, 60, 0);
            assert!(!m["win"].yes());
            assert!(m["steps"].arr().iter().any(|v| v.s().contains(if id == 6 {
                "Duró"
            } else {
                "Ataque"
            })));
        }
        let l = Line::new(vec![33; 4]);
        let a = sample(&l);
        assert!(analyze(&a, &l, 60, 80)["mean"].n() < -60);
        assert!(analyze(&a, &l, 60, -80)["mean"].n() > 60);
        assert!(!analyze(&vec![0; a.len()], &l, 60, 0)["win"].yes());
    }
    #[test]
    fn recovery_is_opt_in_verified_and_bounded() {
        let a = App::new(data::fresh());
        assert!(!a.vault.recover);
        let base = std::env::temp_dir().join(format!(
            "pulso-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&base).unwrap();
        let path = base.join("test.take");
        let mut v = V::default();
        v["summary"] = "Análisis de prueba".into();
        let samples = [-123, 0, 123];
        store(&path, &samples, &v).unwrap();
        let (audio, meta) = restore(&path).unwrap();
        assert_eq!(&audio, &samples);
        assert_eq!(v, meta);
        assert!(export(&path, &samples).is_err());
        assert_eq!(restore(&path).unwrap().0, samples);
        fs::write(&path, [0xff; 12]).unwrap();
        assert!(restore(&path).is_none());
        assert!(store(&path.join("imposible"), &samples, &v).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(base).unwrap();
    }
}
