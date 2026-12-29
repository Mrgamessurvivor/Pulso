use crate::{audio::*, data::*, draw::*, files::*, music::*};
use std::{fs, time::Instant};
use windows_sys::Win32::Foundation::HWND;
pub const PAGES: [&str; 16] = [
    "Inicio",
    "Mi ruta",
    "Academia",
    "Armaduras",
    "Entrenar",
    "Partituras",
    "Diapasón",
    "Armonía",
    "Banda de jazz",
    "Oído musical",
    "Ritmo",
    "Toca y escucha",
    "Pedalera",
    "Progreso",
    "Ajustes",
    "Guía y fuentes",
];
pub const TASKS: [&str; 5] = ["Comprendí", "Reconocí", "Leí", "Toqué", "Recordé"];
pub const SKILLS: [&str; 5] = ["understood", "heard", "read", "played", "mastered"];
pub const EARS: [&str; 7] = [
    "Dirección",
    "Intervalos",
    "Acordes",
    "Inversiones",
    "Tensiones",
    "Cadencias",
    "Dictado",
];
pub const BASS: [&str; 4] = ["Fundamentales", "Raíz y quinta", "Notas guía", "Walking"];
pub const FX: [&str; 3] = ["Compresión", "Chorus", "Eco"];
pub const DATES: [i32; 5] = [1, 3, 7, 14, 30];
#[derive(Default)]
pub struct Round {
    pub assisted: bool,
    pub exposure_ended: bool,
    pub mental: bool,
    pub free: usize,
    pub stimuli: Vec<String>,
    pub retry: Option<(usize, i32)>,

    pub kind: i32,
    pub q: Q,
    pub count: usize,
    pub i: usize,
    pub points: usize,
    pub answer: Option<i32>,
    pub elapsed: u64,
    pub times: Vec<u64>,
    pub finished: bool,
    pub ids: Vec<usize>,
}
pub struct Play {
    pub out: Output,
    pub start: Instant,
    pub beat: f32,
    pub beats: f32,
    pub lead: f32,
    pub repeat: bool,
    pub action: Act,
    pub bpm: i32,
}
pub struct App {
    pub update: crate::update::Updater,
    pub c: Course,
    pub p: V,
    pub page: usize,
    pub explore: bool,
    pub finder: crate::finder::Finder,
    pub extra: bool,
    pub large: Option<usize>,
    pub focus_return: Option<Act>,
    pub page_entered: Instant,
    pub guide_tab: usize,
    pub source_start: i32,
    pub columns: bool,
    pub wheel: i32,
    pub entry: Instant,
    pub hover: Instant,
    pub msg: String,
    pub audio_notice: bool,
    pub stamp: Instant,
    pub window: HWND,
    pub study: crate::practice::Study,
    pub vault: crate::takes::Vault,
    pub readonly: bool,
    pub disk_error: bool,
    pub idx: [usize; 24],
    pub f: i32,
    pub parallel: bool,
    pub hidden: bool,
    pub repeat: bool,
    pub click: bool,
    pub tabs: bool,
    pub quiz: Option<Round>,
    pub game: Option<crate::games::Game>,
    pub coach: crate::coach::Coach,
    pub play: Option<Play>,
    pub line: Line,
    pub fx: [i32; 3],
    pub drone: bool,
    pub custom: Option<Line>,
    pub drill: Option<usize>,
    pub misses: usize,
    pub menu: Option<usize>,
    pub order: Vec<usize>,
    pub wait_ms: u64,
    pub chord_size: usize,
    pub mix: [i32; 3],
    pub taps: Vec<f32>,
    pub score: String,
    pub monitor: crate::monitor::Monitor,
    pub mic: Option<Mic>,
    pub devices: Vec<String>,
    pub pitch: Option<(i32, f32)>,
    pub needle: f32,
    pub peak: f32,
    pub last_poll: Instant,
    pub takes: [Vec<i16>; 2],
    pub live: bool,
    pub midi: Option<Midi>,
    pub learn: Option<usize>,
    pub journal: Option<String>,
    pub plan: Vec<(usize, usize)>,
    pub calibrating: bool,
    pub take_bpm: i32,
    pub take_start: Instant,
    pub results: [String; 2],
    pub reported: String,
    pub last_save: Instant,
    pub stepseq: Vec<usize>,
    pub gesture: Option<i32>,
    pub midi_count: usize,
}
pub fn wrap(n: usize, d: i32, size: usize) -> usize {
    (n as i32 + d).rem_euclid(size as i32) as usize
}
pub fn median(a: &[u64]) -> u64 {
    if a.is_empty() {
        0
    } else {
        let mut v = a.to_vec();
        v.sort();
        (v[v.len() / 2] + v[(v.len() - 1) / 2]) / 2
    }
}
pub fn studyid(id: usize) -> String {
    format!("c{}.{}", id / 2, id % 2)
}
impl App {
    pub fn new(p: V) -> Self {
        let now = Instant::now();
        let mut idx = [0; 24];
        idx[1] = p["current"].n() as usize;
        idx[2] = p["lab"]["last"].n() as usize;
        let fx = std::array::from_fn(|i| {
            p["fx"]
                .arr()
                .get(i)
                .map(|v| {
                    if v["on"].yes() {
                        v["v"].n().clamp(0, 100)
                    } else {
                        0
                    }
                })
                .unwrap_or(0)
        });
        let plan = p["lab"]["plan"]
            .arr()
            .iter()
            .filter_map(|a| {
                let s = a.arr();
                (s.len() == 2)
                    .then(|| (s[0].n().clamp(0, 6) as usize, s[1].n().clamp(0, 3) as usize))
            })
            .take(24)
            .collect();
        let c = Course::new();
        Self {
            finder: crate::finder::Finder::new(&c),
            c,
            update: Default::default(),
            p,
            page: 0,
            explore: false,
            extra: false,
            large: None,
            focus_return: None,
            page_entered: now,
            guide_tab: 0,
            source_start: 0,
            columns: false,
            wheel: 0,
            entry: now,
            hover: now,
            msg: "".into(),
            audio_notice: false,
            stamp: now,
            window: std::ptr::null_mut(),
            study: Default::default(),
            vault: Default::default(),
            readonly: false,
            disk_error: false,
            idx,
            f: 0,
            parallel: false,
            hidden: false,
            repeat: false,
            click: true,
            tabs: true,
            quiz: None,
            game: None,
            coach: Default::default(),
            play: None,
            line: starter(1),
            fx,
            drone: false,
            custom: None,
            drill: None,
            misses: 0,
            menu: None,
            order: vec![],
            wait_ms: 0,
            chord_size: 4,
            mix: [64, 52, 60],
            taps: vec![],
            score: String::new(),
            monitor: Default::default(),
            mic: None,
            devices: vec![],
            pitch: None,
            needle: 0.,
            peak: 0.,
            last_poll: now,
            takes: [vec![], vec![]],
            live: false,
            midi: None,
            learn: None,
            journal: None,
            plan,
            calibrating: false,
            take_bpm: 60,
            take_start: now,
            results: Default::default(),
            reported: String::new(),
            last_save: now,
            stepseq: vec![],
            gesture: None,
            midi_count: 0,
        }
    }
    pub fn bpm(&self) -> i32 {
        self.p["bpm"].n()
    }
    pub fn abc(&self) -> bool {
        self.p["letters"].yes()
    }
    pub fn strings(&self) -> i32 {
        self.p["strings"].n()
    }
    pub fn major(&self) -> Vec<Pitch> {
        scale(self.f, &self.c.scales[0], false, self.abc())
    }
    pub fn scale(&self) -> Vec<Pitch> {
        scale(
            self.f,
            &self.c.scales[self.idx[3]],
            self.parallel,
            self.abc(),
        )
    }
    pub fn say(&mut self, m: impl Into<String>) {
        self.audio_notice = false;
        self.msg = m.into();
        self.stamp = Instant::now()
    }
    pub fn persist(&mut self) {
        if self.readonly {
            return;
        }
        self.study.account(&mut self.p);
        self.remember_position();
        self.disk_error = save_profile(&home(), &self.p).is_err();
        if self.disk_error {
            self.say("No se pudo guardar. Exporta el progreso antes de salir.")
        }
        self.last_save = Instant::now();
    }
    pub fn refresh_line(&mut self) {
        self.end_follow();
        self.study.selected = None;
        self.study.context = None;
        self.coach.clear();
        let i = self.idx[self.page];
        self.line = match self.page {
            1 => crate::practice::lesson(
                &self.c,
                i,
                self.strings(),
                self.study.key,
                self.study.variant,
            ),
            2 => {
                let a = &self.c.academy[i];
                Line::from(a[5], a[6])
            }
            3 | 6 => {
                let a = self.scale();
                let mut l = Line::new(a.iter().map(|x| x.m).chain([a[0].m + 12]).collect());
                l.plan.spelling = a
                    .iter()
                    .chain(std::iter::once(&a[0]))
                    .zip(&l.notes)
                    .map(|(p, m)| (((m - p.alt) / 12 - 2) * 7 + p.j as i32 - 4, p.alt))
                    .collect();
                l
            }
            5 => {
                if i < 7 {
                    let a = &self.c.read[i];
                    Line {
                        title: a[0].into(),
                        ..Line::from(a[1], a[2])
                    }
                } else if i == 7 {
                    let a = self.major();
                    let mut l = Line::new((0..16).map(|_| a[pick(7)].m).collect());
                    l.title = "Lectura a primera vista".into();
                    l
                } else if i < 14 {
                    starter(i - 7)
                } else {
                    self.custom.clone().unwrap_or_default()
                }
            }
            7 => {
                let a = self.major();
                Line::new(
                    (0..self.chord_size)
                        .map(|x| {
                            let j = i + 2 * x;
                            a[j % 7].m + 12 * (j / 7) as i32
                        })
                        .collect(),
                )
            }
            _ => return,
        };
        self.drill = None;
        self.shuffle_scale()
    }
    fn shuffle_scale(&mut self) {
        self.stepseq.clear();
        self.order = (0..self.scale().len()).collect();
        for j in (1..self.order.len()).rev() {
            self.order.swap(j, pick(j + 1));
        }
    }
    pub fn go(&mut self, i: usize) {
        self.finder.open = false;
        if self.page == 1 {
            self.remember_position();
        }
        self.large = None;
        self.exit_games();
        self.explore = false;
        self.extra = false;
        self.study.stand = false;
        self.study.options = false;
        self.study.selected = None;
        self.study.fret_target = None;
        self.study.band_training = false;
        self.study.context = None;
        self.study.tutor = None;
        self.study.cut = None;
        self.study.resume = None;
        self.study.panel = false;
        if !matches!(i, 3 | 11) {
            self.study.return_to = false
        }
        self.stop();
        self.halt_mic();
        self.quiz = None;
        self.update.close();
        if self.vault.details {
            self.monitor.analyze(false);
            self.vault.details = false;
        }
        if self.page != i {
            self.page_entered = Instant::now();
        }
        self.page = i;
        self.entry = Instant::now();
        self.msg.clear();
        self.hidden = false;
        self.drill = None;
        self.learn = None;
        self.gesture = None;
        self.journal = None;
        self.menu = None;
        if i == 12 {
            self.midi_count = Midi::count() as usize;
            self.idx[14] %= self.midi_count.max(1)
        }
        if i == 1 {
            self.idx[6] = 0;
        }
        if i == 11 {
            self.devices = Mic::devices();
            self.idx[11] %= self.devices.len().max(1);
            self.switch_bank();
            self.device_settings();
        }
        if i == 2 {
            self.hidden = self.c.academy[self.idx[2]][0] == "Oído y transcripción"
        }
        self.refresh_line()
    }
    pub fn stop(&mut self) {
        self.play = None
    }
    pub fn mixer(&self, len: f32) -> Mixer {
        Mixer::new(self.bpm(), len, self.p["volume"].n(), self.fx)
    }
    pub fn start(&mut self, a: Act, s: Vec<i16>, lead: f32, repeat: bool) {
        self.stop();
        #[cfg(test)]
        if self.window.is_null() {
            return;
        }
        let bpm = self.bpm();
        let beats = s.len() as f32 / RATE as f32 * bpm as f32 / 60.;
        if let Some(out) =
            Output::start(s, repeat, (lead * RATE as f32 * 60. / bpm as f32) as usize)
        {
            self.play = Some(Play {
                out,
                start: Instant::now(),
                beat: -lead,
                beats,
                lead,
                repeat,
                action: a,
                bpm,
            })
        } else {
            self.say("Windows no pudo abrir la salida de sonido. Revisa el dispositivo de audio.")
        }
    }
    pub fn playing(&self, k: &str) -> bool {
        self.play.as_ref().is_some_and(|a| a.action.0 == k)
    }
    pub fn beat(&self) -> f32 {
        self.play.as_ref().map(|a| a.beat).unwrap_or(-99.)
    }
    pub fn listen(&mut self, notes: Vec<i32>, chord: bool) {
        let n = notes.len();
        let mut a = self.mixer(if chord { 2. } else { n as f32 * 0.65 + 0.35 });
        for (i, m) in notes.into_iter().enumerate() {
            if chord {
                a.add(0., 2., m, 1, 0.31)
            } else {
                a.add(i as f32 * 0.65, 0.64, m, 0, 0.65)
            }
        }
        self.start(("sound", 0), a.finish(), 0., false)
    }
    pub fn chart(&self) -> Vec<(usize, usize)> {
        if self.idx[8] == 4 {
            return self.plan.clone();
        }
        self.c.band[self.idx[8]][1]
            .split(',')
            .map(|s| {
                (
                    (s.as_bytes()[0] - b'0') as usize,
                    QUAL.iter().position(|&x| x == &s[1..]).unwrap(),
                )
            })
            .collect()
    }
    pub fn band(&self) -> Mixer {
        let chart = self.chart();
        let mut mix = self.mixer((chart.len() * 4) as f32);
        let style = &self.c.styles[self.idx[15]];
        let a = self.major();
        let [bass, drums, keys] = self.mix.map(|x| x as f32 / 100.);
        for (i, (d, q)) in chart.into_iter().enumerate() {
            let b = i as f32 * 4.;
            let m = root(a[d].m);
            let ii = intervals(QUAL[q]);
            for x in nums(style[1]) {
                mix.add(b + x, 0.4, 36, 3, drums * 0.45)
            }
            for x in nums(style[2]) {
                mix.add(b + x, 0.36, 36, 4, drums * 0.45)
            }
            for j in 0..8 {
                mix.add(
                    b + j as f32 * 0.5
                        + if self.idx[15] == 0 && j % 2 == 1 {
                            0.16
                        } else {
                            0.
                        },
                    0.2,
                    36,
                    4,
                    drums * 0.12,
                )
            }
            for x in nums(style[3]) {
                for j in [1, 2, 3] {
                    mix.add(b + x, 1., m + 12 + ii[j], 1, keys * 0.27)
                }
            }
            let pat: &[usize] = match self.idx[16] {
                0 => &[0],
                1 => &[0, 2],
                2 => &[1, 3],
                _ => &[0, 1, 2, 3],
            };
            let len = 4. / pat.len() as f32;
            for (j, &g) in pat.iter().enumerate() {
                mix.add(b + j as f32 * len, len * 0.91, m + ii[g], 0, bass * 0.72)
            }
        }
        mix
    }
    pub fn play(&mut self, a: Act) {
        if self.play.as_ref().is_some_and(|p| p.action == a) {
            self.stop();
            return;
        }
        self.stop();
        self.study.reveal = false;
        let (m, lead, looping) = match a.0 {
            "metro" => {
                let mut m = self.mixer(4.);
                m.pattern(4, 4, self.accent(), 0);
                (m, 0., true)
            }
            "tone" => {
                let mut m = self.mixer(8.);
                m.add(0., 8., self.scale()[0].m, 5, 0.55);
                (m, 0., true)
            }
            "band" => {
                if self.chart().is_empty() {
                    self.say("Añade un acorde para empezar.");
                    return;
                }
                (self.band(), 0., true)
            }
            "rhythm" => {
                let mut m = self.mixer(20.);
                m.clicks(20, 4, self.idx[10] == 5);
                self.taps.clear();
                self.score.clear();
                (m, 4., false)
            }
            _ => {
                if self.line.notes.is_empty() {
                    return;
                }
                let lead = if a.1 == 1 {
                    self.line.meter as usize
                } else {
                    0
                };
                let len = self.line.preview_len(a.1 == 0) + lead as f32;
                let mut m = self.mixer(len);
                m.line(&self.line, lead as f32);
                m.pattern(
                    if self.click {
                        len.ceil() as usize
                    } else {
                        lead
                    },
                    self.line.meter as usize,
                    self.accent(),
                    lead,
                );
                if self.drone {
                    m.add(0., len, self.scale()[0].m, 5, 0.24)
                }
                (m, lead as f32, self.repeat)
            }
        };
        self.start(a, m.finish(), lead, looping)
    }
    pub fn tap(&mut self) {
        if self.playing("rhythm") {
            let b = self.time();
            if b >= -0.25 && b < 16.25 {
                self.taps.push(b)
            }
        }
    }
    pub fn rhythm_result(&mut self) {
        let mut t = self.taps.clone();
        let targets = nums(self.c.rhythms[self.idx[10]][1]);
        let count = targets.len() * 4;
        let mut hit = 0;
        let mut sum = 0.;
        for bar in 0..4 {
            for x in &targets {
                let goal = x + 4. * bar as f32;
                if let Some((j, d)) = t
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (i, (v - goal).abs()))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                {
                    let ms = d * 60000. / self.bpm() as f32;
                    if ms < 145. {
                        sum += ms;
                        hit += 1;
                        t.remove(j);
                    }
                }
            }
        }
        let score = 100 * hit / (count + t.len());
        self.score=format!("{score}%    ·    {hit} de {count} a tiempo    ·    {} extra    ·    {} ms de error medio",t.len(),(sum/hit.max(1)as f32)as usize);
        let mut v = V::default();
        v["day"] = date().into();
        v["score"] = score.into();
        v["bpm"] = self.bpm().into();
        v["type"] = self.idx[10].into();
        self.p["taps"].list().push(v);
        let mut row = V::default();
        row["score"] = hit.into();
        row["total"] = (count + t.len()).into();
        row["metric"] = "beat".into();
        row["ms"] = ((sum / hit.max(1) as f32) as usize).into();
        row["timed"] = hit.into();
        row["name"] = "Ritmo".into();
        row["day"] = date().into();
        self.p["sessions"].list().insert(0, row);
        self.p["sessions"].list().truncate(500);
        if hit > 0 {
            self.celebrate(
                if score == 100 {
                    "¡Ritmo perfecto!"
                } else {
                    "Ritmo completado"
                },
                format!("{hit} de {count} pulsos a tiempo"),
            );
        }
        self.persist()
    }
    fn time(&self) -> f32 {
        if let Some(t) = &self.play {
            let b = t.out.seconds().unwrap_or(t.start.elapsed().as_secs_f32()) * t.bpm as f32 / 60.;
            if t.repeat && b >= t.lead {
                (b - t.lead) % (t.beats - t.lead).max(0.01)
            } else {
                b - t.lead
            }
        } else {
            -99.
        }
    }
    pub fn tick(&mut self) -> bool {
        let mut dirty = !self.p["reduce"].yes()
            && (self.entry.elapsed().as_millis() < 550 || self.hover.elapsed().as_millis() < 540);
        match self.monitor.poll() {
            Ok(changed) => dirty |= changed,
            Err(problem) => {
                if let Some(f) = &self.coach.follow {
                    self.study.resume = Some(f.index);
                }
                self.end_follow();
                self.say(problem);
                self.audio_notice = true;
                dirty = true;
            }
        }
        dirty |= self.poll_update();
        if self.page == 11
            && self.monitor.ready
            && !self.vault.details
            && self.last_poll.elapsed().as_millis() >= 125
        {
            dirty = true;
            if self.mic.is_none() {
                self.last_poll = Instant::now();
            }
        }
        if self.last_save.elapsed().as_secs() > 30 {
            self.persist();
            dirty = true
        }
        if !self.msg.is_empty() && self.stamp.elapsed().as_secs() >= 4 {
            self.msg.clear();
            dirty = true
        }
        let b = self.time();
        let mut completed = false;
        if let Some(p) = &mut self.play {
            dirty = true;
            completed = p.action.0 == "line" && p.repeat && p.beat > b;
            p.beat = b;
            if !p.repeat
                && (b + p.lead >= p.beats - 0.003
                    || p.start.elapsed().as_secs_f32() > p.beats * 60. / p.bpm as f32 + 0.4)
            {
                completed = p.action.0 == "line";
                if p.action.0 == "rhythm" {
                    self.rhythm_result()
                }
                self.stop()
            }
        }
        if completed {
            self.heard_example();
        }
        dirty |= self.game_tick();
        dirty |= self.coach_tick();
        let playing = self.play.is_some() || self.live;
        self.study.track(playing);
        // An untimed question can sit for minutes. Repaint only when the
        // exposure ends, or while the countdown actually moves.
        if self
            .quiz
            .as_ref()
            .is_some_and(|r| r.kind == 0 && !r.finished && r.answer.is_none())
        {
            let elapsed = self.elapsed_ms();
            let limit = LIMIT[self.idx[19]];
            let flash = FLASH[self.idx[20]];
            let r = self.quiz.as_mut().unwrap();
            if flash > 0
                && !r.exposure_ended
                && !r.assisted
                && r.q.audio.is_empty()
                && elapsed >= flash
            {
                r.exposure_ended = true;
                dirty = true;
            }
            if !r.mental && limit > 0 {
                dirty = true;
                if elapsed >= limit {
                    self.answer(-1);
                }
            }
        }
        if self.mic.is_some() {
            self.poll_mic();
            dirty = true
        }
        dirty
    }
    pub fn toggle_mic(&mut self, record: bool, cal: bool) {
        if self.mic.is_some() {
            self.halt_mic();
            return;
        }
        let prev = self.vault.route.clone();
        self.device_settings();
        if self.vault.route != prev && !prev.is_empty() {
            self.devices = Mic::devices();
            self.idx[11] %= self.devices.len().max(1);
            self.say("Cambió la ruta de audio. Comprueba la entrada y pulsa de nuevo.");
            return;
        }
        if record && !cal && crate::takes::short_notes(&self.line,self.bpm()) &&
        !confirm(self.window,"Hay notas de menos de 163 ms. En ellas medimos el ritmo y mostramos una altura orientativa, sin conceder estrella. ¿Grabar de todos modos?"){return}
        self.vault.checkpoint = 0;
        let slot = self.idx[12];
        if record
            && !cal
            && !self.takes[slot].is_empty()
            && !confirm(
                self.window,
                "¿Reemplazar la toma seleccionada? Guarda un WAV primero si quieres conservarla.",
            )
        {
            return;
        }
        if cal && self.p["volume"].n() == 0 {
            self.say("Sube el volumen de práctica para calibrar.");
            return;
        }
        if cal&&!confirm(self.window,"Usa auriculares. Oirás cuatro clics de entrada a 60 BPM. Después toca La al aire ocho veces, una vez por clic. Pulso escuchará durante 13 segundos para estimar tu desfase. ¿Empezar?"){return}
        self.stop();
        self.reported.clear();
        self.pitch = None;
        self.peak = 0.;
        self.take_bpm = if cal { 60 } else { self.bpm() };
        let lead = if cal { 4 } else { self.line.meter };
        let guide = if record {
            let len = if cal {
                13.
            } else {
                (lead as f32 + self.line.len() + 1.).min(95. * self.take_bpm as f32 / 60.)
            };
            let mut m = Mixer::new(self.take_bpm, len, self.p["volume"].n(), [0; 3]);
            m.pattern(
                if cal { 12 } else { (len - 1.).ceil() as usize },
                lead as usize,
                if cal { 0 } else { self.accent() },
                lead as usize,
            );
            Some(m.finish())
        } else {
            None
        };
        self.mic = Mic::start(self.idx[11]);
        if self.mic.is_none() {
            self.say("Sin entrada de audio. Comprueba el permiso de micrófono en Windows.");
            return;
        }
        self.take_start = Instant::now();
        self.remember_position();
        self.calibrating = cal;
        self.live = record;
        if let Some(s) = guide {
            self.start(
                (if cal { "cal" } else { "guide" }, 0),
                s,
                lead as f32,
                false,
            );
            if let Some(p) = &mut self.play {
                p.beats *= self.take_bpm as f32 / p.bpm as f32;
                p.bpm = self.take_bpm;
            } else {
                self.mic = None;
                self.live = false;
                self.calibrating = false
            }
        }
    }
    fn poll_mic(&mut self) {
        let m = self.mic.as_mut().unwrap();
        m.poll();
        let n = m.data.len();
        if self.last_poll.elapsed().as_millis() > 65 && n >= 3584 {
            self.last_poll = Instant::now();
            self.pitch = detect(&m.data);
            self.peak = m.data[n - 1800..]
                .iter()
                .map(|x| x.unsigned_abs())
                .max()
                .unwrap_or(0) as f32
                / 32768.;
            if let Some((_, delta)) = self.pitch {
                self.needle += if self.p["reduce"].yes() {
                    delta - self.needle
                } else {
                    (delta - self.needle) * 0.42
                };
            }
            if !self.live && n > RATE * 3 {
                m.data.drain(..n - 4096);
            }
        }
        self.checkpoint(n);
        if self.live
            && (n > RATE * 95
                || self.take_start.elapsed().as_secs_f32()
                    > if self.calibrating {
                        13.1
                    } else {
                        ((self.line.meter as f32 + self.line.len() + 1.) * 60.
                            / self.take_bpm as f32
                            + 0.12)
                            .min(95.1)
                    })
        {
            self.halt_mic()
        }
    }
    pub fn halt_mic(&mut self) {
        if let Some(mut m) = self.mic.take() {
            if self.playing("cal") || self.playing("guide") {
                self.stop()
            }
            m.poll();
            if self.calibrating {
                if let Some((offset, spread)) = calibration_stats(&m.data) {
                    self.save_cal(offset, spread as i32);
                    self.reported=format!("Desfase {offset:+} ms   ·   Dispersión {spread} ms   ·   Incluye tu reacción al clic.");
                    self.persist()
                } else {
                    self.reported="No se detectaron seis ataques estables de La. Se conserva la compensación anterior.".into()
                }
            } else if self.live && m.data.len() > 2000 {
                let i = self.idx[12];
                self.takes[i] = std::mem::take(&mut m.data);
                self.review_take(i);
            }
            self.live = false;
            self.calibrating = false;
            self.pitch = None;
            self.peak = 0.;
        }
    }
    pub fn begin(&mut self, k: i32) {
        self.explore = false;
        self.extra = false;
        self.study.options = false;
        self.end_follow();
        self.coach.clear();
        self.stop();
        let mut r = Round {
            kind: k,
            count: 10,
            ..Default::default()
        };
        match k {
            1 => {
                r.count = 2;
                r.ids = vec![self.idx[1] * 2, self.idx[1] * 2 + 1]
            }
            2 => {
                r.count = 1;
                r.ids = vec![48 + self.idx[2]]
            }
            3 => {
                let mut pool: Vec<_> = (0..48).collect();
                for _ in 0..10 {
                    r.ids.push(pool.swap_remove(pick(pool.len())))
                }
            }
            5 => {
                r.ids = self.due();
                r.count = r.ids.len().min(20);
                if r.count == 0 {
                    self.say("No tienes preguntas pendientes hoy.");
                    return;
                }
            }
            0 => r.count = [10, 20, 30][self.idx[21]],
            _ => {}
        }
        if k == 0 && self.idx[18] != 5 {
            let pending = &self.p["contrast"][&self.idx[4].to_string()];
            if let V::N(f) = pending {
                r.retry = Some((2, (*f as i32).clamp(-7, 7)))
            }
        }
        self.quiz = Some(r);
        self.next_question()
    }
    pub fn due(&self) -> Vec<usize> {
        crate::learning::queue(&self.p, &date())
    }
    fn next_question(&mut self) {
        let r = self.quiz.as_ref().unwrap();
        let mut q = match r.kind {
            0 => Q::speed(
                &self.c,
                self.idx[4],
                self.idx[18],
                self.f,
                self.idx[3],
                self.abc(),
            ),
            4 => ear(self.idx[9], self.abc()),
            6 => {
                let strings = open(self.strings());
                let (m, pos) = if self.study.reading == 0 {
                    let m = strings[0]
                        + pick((strings.last().unwrap() + 13 - strings[0]) as usize) as i32;
                    (m, position(m, self.strings(), self.abc()))
                } else {
                    let (lo, num) = [(0, 5), (5, 4), (9, 4)][self.study.reading - 1];
                    let s = strings[pick(strings.len())];
                    let fret = lo + pick(num) as i32;
                    (s + fret, format!("{}/{}", note(s, self.abc()), fret))
                };
                let mut q = Q::new(
                    "¿Qué nota lees en clave de Fa?",
                    &note(m, self.abc()),
                    (0..12).map(|i| note(i, self.abc())).collect(),
                    &format!("Puedes tocarla en {}.", pos),
                );
                q.staff = Some(m);
                q
            }
            _ => crate::learning::card(self, r.ids[r.i]),
        };
        if r.kind == 0 && q.ask == r.q.ask && q.sig == r.q.sig && self.idx[18] != 5 {
            q = Q::speed(
                &self.c,
                self.idx[4],
                self.idx[18],
                self.f,
                self.idx[3],
                self.abc(),
            )
        }
        if r.kind == 0 {
            if let Some((when, f)) = r.retry {
                if when == r.i {
                    q = Q::speed(&self.c, self.idx[4], 5, f, self.idx[3], self.abc());
                } else if when > r.i && q.tone == Some(f) {
                    let d = (when - r.i) as i32;
                    let g = match f {
                        -1 if d == 2 => -2,
                        -2 if d == 2 => -1,
                        -1 | -2 => 0,
                        -7..=-3 => f + d,
                        0..=4 => f + d,
                        _ => f - d,
                    };
                    q = Q::speed(&self.c, self.idx[4], 5, g, self.idx[3], self.abc());
                }
            }
        }
        self.wait_ms = if r.kind == 0 && !q.audio.is_empty() {
            ((q.audio.len() as f32 * 0.65 + 0.35) * 60000. / self.bpm() as f32) as u64
        } else {
            0
        };
        let r = self.quiz.as_mut().unwrap();
        r.assisted = false;
        r.exposure_ended = false;
        r.mental = r.kind == 0 && self.p["mental"].yes();
        if r.retry.is_some_and(|v| v.0 <= r.i) {
            r.retry = None;
            self.p["contrast"][&self.idx[4].to_string()] = V::Null;
        }
        let fingerprint = format!("{}|{:?}|{:?}|{:?}", q.ask, q.sig, q.staff, q.audio);
        if !r.stimuli.contains(&fingerprint) {
            r.stimuli.push(fingerprint)
        }
        r.q = q;
        r.answer = None;
        self.replay();
        self.entry = Instant::now()
    }
    fn replay(&mut self) {
        let Some(r) = &self.quiz else { return };
        if r.q.audio.is_empty() {
            return;
        }
        let v = r.q.audio.clone();
        if r.kind == 4 && self.idx[9] == 5 {
            let mut a = self.mixer(3.);
            for (i, m) in v.iter().enumerate() {
                a.add((i / 4) as f32, 0.97, *m, 1, 0.25)
            }
            self.start(("sound", 0), a.finish(), 0., false)
        } else {
            self.listen(v, r.q.chord)
        }
    }
    pub fn elapsed_ms(&self) -> u64 {
        (self.entry.elapsed().as_millis() as u64).saturating_sub(self.wait_ms)
    }
    pub fn answer(&mut self, k: i32) {
        let elapsed = self.elapsed_ms();
        let abc = self.abc();
        let Some(r) = self.quiz.as_mut() else { return };
        if r.finished || r.answer.is_some() || (r.mental && k >= 0) || k >= r.q.opts.len() as i32 {
            return;
        }
        r.answer = Some(k);
        r.elapsed = elapsed;
        let ok = k == r.q.right as i32;
        let day = date();
        let verified = ok && !r.assisted;
        if verified {
            r.free += 1;
        }
        let id = crate::learning::record(&mut self.p, r, k, &day, self.idx[4], abc);
        if verified {
            r.points += 1;
            if r.elapsed > 0 {
                r.times.push(r.elapsed)
            }
        }
        if let Some(f) = r.q.tone.filter(|_| r.kind == 0) {
            let rec = &mut self.p["tones"][&f.to_string()];
            rec["attempts"] = rec["attempts"].n().saturating_add(1).into();
            if verified {
                rec["right"] = rec["right"].n().saturating_add(1).into();
                if elapsed > 0 {
                    let times = rec["times"].list();
                    times.insert(0, (elapsed.min(600000) as usize).into());
                    times.truncate(50);
                }
            }
        }
        if let Some(id) = id {
            crate::learning::schedule(&mut self.p, id, verified, &day);
        }
        if r.kind == 2 && verified {
            self.p["lab"]["steps"][&self.idx[2].to_string()]["understood"] = true.into()
        }
        self.p["answers"] = self.p["answers"].n().saturating_add(1).into();
        if verified {
            self.p["correct"] = self.p["correct"].n().saturating_add(1).into()
        }
        self.persist()
    }
    pub fn advance(&mut self) {
        let Some(r) = &mut self.quiz else { return };
        if r.finished {
            self.quiz = None;
            return;
        }
        if r.answer.is_none() {
            return;
        }
        r.i += 1;
        if r.i < r.count {
            self.next_question();
            return;
        }
        r.finished = true;
        if r.kind == 1 && r.points == 2 {
            let id = self.idx[1].into();
            if !self.p["done"].arr().contains(&id) {
                self.p["done"].list().push(id)
            }
            self.p["current"] = (0usize..24)
                .find(|i| !self.p["done"].arr().contains(&(*i).into()))
                .unwrap_or(23)
                .into()
        }
        let mut v = V::default();
        if r.kind == 0 {
            let key = format!(
                "{}-{}-{}-{}-{}-{}-{}",
                self.idx[4],
                self.idx[18],
                self.idx[19],
                self.idx[20],
                self.idx[3],
                self.idx[21],
                if self.idx[18] == 5 { self.f } else { 0 }
            );
            let mixed = self.idx[18] != 5 && r.stimuli.len() > 1 && !self.p["mental"].yes();
            crate::learning::pace(
                &mut self.p,
                &key,
                &date(),
                mixed,
                r.free * 10 >= r.count * 9,
            );
        }
        v["unique"] = r.stimuli.len().into();
        v["free"] = r.free.into();
        v["timed"] = r.times.len().into();
        v["metric"] = "reaction".into();
        v["score"] = r.points.into();
        v["total"] = r.count.into();
        v["ms"] = (median(&r.times) as usize).into();
        v["name"] = match r.kind {
            0 if self.p["mental"].yes() => "Autoevaluación",
            0 if self.idx[18] == 5 || r.stimuli.len() == 1 => "Ensayo dirigido",
            0 => KINDS[self.idx[4]],
            1 => "Teoría",
            2 => "Academia",
            4 => EARS[self.idx[9]],
            6 => "Lectura",
            3 => "Quiz rápido",
            _ => "Repaso pendiente",
        }
        .into();
        v["day"] = date().into();
        let h = self.p["sessions"].list();
        h.insert(0, v);
        h.truncate(500);
        let (kind, points, count) = (r.kind, r.points, r.count);
        if kind == 0 && self.p["mental"].yes() {
            self.celebrate(
                "Autoevaluación terminada",
                "Haz otra ronda sin pistas para medir tu precisión.",
            );
        } else if kind == 1 && points == 2 {
            self.quiz_credit();
            if self.p["done"].count() == 24 {
                self.celebrate("¡Teoría completa!", "24 de 24 quizzes superados");
            } else {
                self.celebrate(
                    "¡Lo lograste!",
                    format!("Quiz {} superado  ·  2 de 2", self.idx[1] + 1),
                );
            }
        } else if kind == 1 {
            self.p["coach"]["introduced"] = true.into();
            self.p["coach"]["steps"][&self.idx[1].to_string()] = 1.into();
            self.celebrate(
                "Quiz terminado",
                format!("{points} de 2  ·  Vuelve al ejemplo"),
            );
        } else {
            self.celebrate(
                if points == count {
                    "¡Ronda perfecta!"
                } else {
                    "Ronda completada"
                },
                format!("{points} de {count} aciertos"),
            );
        }
        self.persist()
    }
}

pub fn future(days: i32) -> String {
    let dt = date();
    let mut a = dt.split('-').map(|s| s.parse::<i32>().unwrap());
    let (mut y, mut m, mut d) = (a.next().unwrap(), a.next().unwrap(), a.next().unwrap());
    for _ in 0..days {
        d += 1;
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        if d > [
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][(m - 1) as usize]
        {
            d = 1;
            m += 1;
            if m == 13 {
                m = 1;
                y += 1
            }
        }
    }
    format!("{y:04}-{m:02}-{d:02}")
}
pub fn ear(k: usize, abc: bool) -> Q {
    let m = 35 + pick(9) as i32;
    let mut chord = false;
    let (ask, pool, a, sound, why) = match k {
        0 => {
            let j = pick(3);
            (
                "¿Qué hace la segunda nota?",
                vec!["Sube", "Baja", "Se repite"],
                j,
                vec![m, m + [4, -4, 0][j]],
                "Compara la altura final con el comienzo.",
            )
        }
        1 => {
            let j = pick(8);
            (
                "¿Qué intervalo ascendente oyes?",
                vec![
                    "2ª mayor",
                    "3ª menor",
                    "3ª mayor",
                    "4ª justa",
                    "5ª justa",
                    "6ª mayor",
                    "7ª menor",
                    "Octava",
                ],
                j,
                vec![m, m + [2, 3, 4, 5, 7, 9, 10, 12][j]],
                "Canta las notas y cuenta la distancia en semitonos.",
            )
        }
        2 => {
            let j = pick(4);
            chord = true;
            (
                "¿Qué tipo de séptima suena?",
                QUAL.to_vec(),
                j,
                intervals(QUAL[j]).iter().map(|x| x + m + 12).collect(),
                "Compara la tercera, la quinta y la séptima con la fundamental.",
            )
        }
        3 => {
            let j = pick(4);
            let mut a = vec![m, m + 4, m + 7, m + 11];
            for _ in 0..j {
                let t = a.remove(0);
                a.push(t + 12)
            }
            chord = true;
            (
                "¿En qué posición está el acorde mayor con séptima mayor?",
                vec!["Fundamental", "Primera", "Segunda", "Tercera"],
                j,
                a,
                "La nota grave es la raíz, tercera, quinta o séptima, respectivamente.",
            )
        }
        4 => {
            let j = pick(4);
            chord = true;
            (
                "¿Qué tensión se suma al dominante?",
                vec!["♭9", "9", "♯11", "13"],
                j,
                vec![m, m + 4, m + 10, m + [13, 14, 18, 21][j]],
                "La nota superior está a 13, 14, 18 o 21 semitonos de la fundamental.",
            )
        }
        5 => {
            let j = pick(4);
            let mut v = vec![];
            for (d, q) in [
                [(2, 0), (7, 1), (0, 2)],
                [(5, 2), (7, 1), (0, 2)],
                [(0, 2), (9, 0), (5, 2)],
                [(0, 2), (5, 2), (0, 2)],
            ][j]
            {
                v.extend(intervals(QUAL[q]).iter().map(|x| x + m + d))
            }
            (
                "¿Qué progresión oyes?",
                vec!["ii – V – I", "IV – V – I", "I – vi – IV", "I – IV – I"],
                j,
                v,
                "Canta la fundamental de cada uno de los tres acordes.",
            )
        }
        _ => {
            let j = pick(4);
            (
                "Dictado en mayor. ¿Qué grados suenan?",
                vec!["1  2  3  5", "1  3  2  5", "1  5  3  2", "1  2  5  3"],
                j,
                [[0, 2, 4, 7], [0, 4, 2, 7], [0, 7, 4, 2], [0, 2, 7, 4]][j]
                    .map(|x| m + x)
                    .to_vec(),
                "Primero canta el movimiento. Después localiza el salto.",
            )
        }
    };
    let mut q = Q::new(
        ask,
        pool[a],
        pool.iter().map(|s| s.to_string()).collect(),
        &format!(
            "{}    {}",
            why,
            sound
                .iter()
                .map(|&i| note(i, abc))
                .collect::<Vec<_>>()
                .join("  ")
        ),
    );
    q.audio = sound;
    q.chord = chord;
    q
}
impl App {
    pub fn act(&mut self, a: Act) {
        let (k, d) = a;
        if self.update.busy {
            return;
        }
        if matches!(
            k,
            "find"
                | "find_exit"
                | "find_open"
                | "find_top"
                | "find_clear"
                | "find_mode"
                | "find_pick"
                | "find_save"
                | "find_page"
                | "find_all"
        ) {
            self.finder_action(a);
            return;
        }
        if k == "theme" {
            self.p["dark"] = (!self.p["dark"].yes()).into();
            self.persist();
            self.focus_return = Some(a);
            return;
        }
        if !matches!(k, "update" | "updates" | "shield") {
            self.update.notice = false;
        }
        if self.live
            && matches!(
                k,
                "tempo"
                    | "line"
                    | "metro"
                    | "vol"
                    | "cal"
                    | "clearcal"
                    | "slot"
                    | "device"
                    | "menu"
                    | "choose"
                    | "tune"
            )
        {
            self.say("Detén la grabación antes de cambiar los ajustes.");
            return;
        }
        if k == "explore" {
            self.explore = !self.explore;
            return;
        }
        if k == "extra" {
            if self.page == 12 && self.extra {
                self.learn = None;
            }
            if self.page == 2 {
                self.study.options = false;
            }
            self.extra = !self.extra;
            return;
        }
        if matches!(
            k,
            "back"
                | "details"
                | "tools"
                | "game"
                | "g_hub"
                | "begin"
                | "stand"
                | "rec"
                | "cal"
                | "take"
                | "options"
                | "tune"
        ) {
            self.extra = false;
        }
        if self.recall_action(k) {
            return;
        }
        if self.study_action(a) {
            return;
        }
        if self.coach_action(k) {
            return;
        }
        if matches!(
            k,
            "line" | "g_hub" | "back" | "metro" | "monitor" | "updates" | "stop"
        ) {
            self.end_follow();
        }
        if self.game_action(a) {
            return;
        }
        let z = d.max(0) as usize;
        let idx = match k {
            "lesson" => 1,
            "school" => 2,
            "mode" => 3,
            "kind" => 4,
            "piece" => 5,
            "chord" => 7,
            "form" => 8,
            "ear" => 9,
            "rhythmkind" => 10,
            "device" => 11,
            "feel" => 15,
            "bass" => 16,
            "level" => 18,
            "limit" => 19,
            "flash" => 20,
            "count" => 21,
            "deg" => 22,
            "quality" => 23,
            _ => 0,
        };
        if idx > 0 {
            let n = [
                0,
                24,
                240,
                18,
                12,
                if self.custom.is_some() { 15 } else { 14 },
                0,
                7,
                5,
                7,
                6,
                self.devices.len().max(1),
                0,
                0,
                0,
                9,
                4,
                0,
                6,
                7,
                7,
                3,
                7,
                4,
            ][idx];
            self.stop();
            self.halt_mic();
            self.idx[idx] = wrap(self.idx[idx], d, n);
            if idx == 11 {
                self.device_settings()
            }
            if idx == 5 {
                self.idx[6] = 0
            }
            if idx == 1 {
                self.study.reset();
                self.idx[6] = 0;
                self.hidden = false;
                self.p["current"] = self.idx[1].into();
                self.persist()
            }
            if idx == 2 {
                self.p["lab"]["last"] = self.idx[2].into();
                self.hidden = self.c.academy[self.idx[2]][0] == "Oído y transcripción";
                self.persist()
            }
            self.entry = Instant::now();
            self.refresh_line();
            if idx == 1 {
                self.remember_position();
            }
            return;
        }
        match k {
            "stop" => {
                self.stop();
                self.halt_mic()
            }
            "monitor" => {
                if self.monitor.active() {
                    self.monitor.stop();
                    if self.audio_notice {
                        self.msg.clear();
                    }
                } else {
                    match self.monitor.start() {
                        Ok(()) => self.say(
                            "HX → Razer   ·   Usa + para añadir ganancia de 3 en 3 dB. Esc apaga la escucha.",
                        ),
                        Err(e) => self.say(e),
                    }
                    self.audio_notice = true;
                }
            }
            "monitor_level" => self.monitor.adjust(d),
            "go" => self.go(z),
            "guide" => self.guide_tab = z.min(1),
            "columns" => {
                self.columns = !self.columns;
                self.wheel = 0;
            }
            "scroll" => self.source_start = (self.source_start + d).clamp(0, 6),
            "guidetab" => self.guide_tab = 1 - self.guide_tab,
            "source" => self.open_source(z),
            "license" => {
                crate::install::confirm(include_str!("../../LICENSE"), 0);
            }
            "updates" => self.show_updates(),
            "dismiss" => self.update.close(),
            "shield" => {}
            "check" => self.check_updates(true),
            "auto" => {
                self.p["manualUpdates"] = (!self.p["manualUpdates"].yes()).into();
                self.persist();
                if !self.p["manualUpdates"].yes() {
                    self.check_updates(true)
                } else {
                    self.update.cancel();
                    self.update.status = "Avisos automáticos desactivados.".into();
                }
            }
            "update" => self.request_update(),
            "release" => self.open_link(RELEASE),
            "continue" => {
                self.study.reset();
                self.idx[1] = self.p["current"].n() as usize;
                self.go(1)
            }
            "back" => {
                self.stop();
                self.quiz = None;
                self.drill = None;
                self.journal = None;
                self.learn = None;
                self.halt_mic()
            }
            "tempo" => {
                let d = 5 * d;
                let playing = self.play.as_ref().map(|t| t.action);
                self.p["bpm"] = (self.bpm() + d).clamp(35, 220).into();
                self.stop();
                if let Some(act) = playing.filter(|a| matches!(a.0, "metro" | "band" | "tone")) {
                    self.play(act)
                }
            }
            "key" | "fifth" => {
                self.entry = Instant::now();
                self.stop();
                self.f = if k == "key" {
                    (self.f + d + 7).rem_euclid(15) - 7
                } else {
                    d
                };
                self.refresh_line()
            }
            "parallel" => {
                self.stop();
                self.parallel = !self.parallel;
                self.refresh_line()
            }
            "mask" if self.page == 1 => {
                self.study.reveal = false;
                self.study.help = (self.study.help + 1) % 3
            }
            "mask" => {
                self.hidden = !self.hidden;
                self.shuffle_scale()
            }
            "tabs" => self.tabs = !self.tabs,
            "click" => self.click = !self.click,
            "repeat" => self.repeat = !self.repeat,
            "drone" => self.drone = !self.drone,
            "strings" => {
                self.p["strings"] = d.into();
                self.refresh_line();
                self.persist()
            }
            "language" | "reduce" => {
                let field = if k == "language" { "letters" } else { "reduce" };
                self.p[field] = (!self.p[field].yes()).into();
                self.persist()
            }
            "vol" => {
                let d = 5 * d;
                self.p["volume"] = (self.p["volume"].n() + d).clamp(0, 100).into();
                self.stop()
            }
            "goal" => self.p["goal"] = (self.p["goal"].n() + 5 * d).clamp(5, 90).into(),
            "block" => {
                let i = self.idx[2];
                let rows = &self.c.academy;
                let mut n = wrap(i, d, 240);
                while rows[n][0] == rows[i][0] {
                    n = wrap(n, d, 240)
                }
                while n > 0 && rows[n - 1][0] == rows[n][0] {
                    n -= 1
                }
                self.act(("school", n as i32 - i as i32))
            }
            "chapter" => self.act(("lesson", 4 * d)),
            "step" => {
                let mark = &mut self.p["lab"]["steps"][&self.idx[2].to_string()];
                if z == 4
                    && (!SKILLS[..4].iter().all(|&field| mark[field].yes())
                        || mark["first"].s().is_empty()
                        || mark["first"].s() >= date().as_str())
                {
                    self.say("Completa las cuatro primeras prácticas y vuelve otro día.");
                    return;
                }
                mark[SKILLS[z]] = (!mark[SKILLS[z]].yes()).into();
                if z < 4 {
                    mark["mastered"] = false.into()
                }
                if z == 3 {
                    mark["first"] = date().into()
                }
                if mark[SKILLS[z]].yes() {
                    self.celebrate(
                        "¡Buen trabajo!",
                        format!("Academia   ·   Paso {} completado", z + 1),
                    );
                }
                self.persist()
            }
            "begin" => self.begin(d),
            "ans" => self.answer(d),
            "next" => self.advance(),
            "replay" => self.replay(),
            "line" | "band" | "metro" | "tone" | "rhythm" => {
                if k == "line" {
                    self.study.selected = None;
                    self.study.context = None;
                }
                self.play(a)
            }
            "tap" => self.tap(),
            "note" => {
                self.gesture = Some(d);
                self.hover = Instant::now();
                self.listen(vec![d], false)
            }
            "size" => {
                self.chord_size = 7 - self.chord_size;
                self.refresh_line()
            }
            "chordnote" => {
                self.idx[7] = z;
                self.refresh_line();
                self.listen(self.line.notes.iter().map(|m| m + 12).collect(), true)
            }
            "menu" => self.menu = if self.menu.is_some() { None } else { Some(0) },
            "choose" => {
                self.menu = None;
                if (1..=6).contains(&z) {
                    self.stop();
                    self.halt_mic();
                    self.idx[5] = 7 + z;
                    self.idx[6] = 0;
                    self.drill = None;
                    self.hidden = false;
                    self.line = starter(z);
                    self.entry = Instant::now();
                    self.msg.clear();
                    self.reported.clear();
                    if self.page == 11 {
                        self.switch_bank();
                    }
                }
            }
            "new" => {
                self.idx[5] = 7;
                self.idx[6] = 0;
                self.stop();
                self.refresh_line()
            }
            "drill" => {
                self.stop();
                self.misses = 0;
                self.drill = if self.drill.is_some() {
                    None
                } else {
                    self.line.notes.iter().position(|m| *m > 0)
                }
            }
            "read" => {
                if let Some(i) = self.drill {
                    let m = self.line.notes[i];
                    if d != m % 12 {
                        self.misses += 1;
                        self.say(if self.misses % 3 == 0 {
                            format!(
                                "Busca {} en {}.",
                                note(m, self.abc()),
                                position(m, self.strings(), self.abc())
                            )
                        } else {
                            "Vuelve a contar las líneas desde Sol.".into()
                        })
                    } else {
                        self.listen(vec![m], false);
                        self.msg.clear();
                        self.drill =
                            (i + 1..self.line.notes.len()).find(|&x| self.line.notes[x] != 0);
                        if self.drill.is_none() {
                            self.celebrate(
                                "¡Lectura completada!",
                                format!("{} errores", self.misses),
                            )
                        }
                    }
                }
            }
            "seek" => {
                self.stop();
                self.drill = None;
                self.idx[6] = wrap(self.idx[6], d, self.line.pages().len())
            }
            "fret" => {
                self.study.fret_target = None;
                self.idx[17] = wrap(self.idx[17], d, 13)
            }
            "mix" | "fx" => {
                let i = (d.unsigned_abs() as usize) - 1;
                let arr = if k == "mix" {
                    &mut self.mix
                } else {
                    &mut self.fx
                };
                arr[i] = (arr[i] + d.signum() * 10).clamp(0, 100);
                if k == "fx" {
                    let mut list = vec![];
                    for x in self.fx {
                        let mut v = V::default();
                        v["on"] = (x > 0).into();
                        v["v"] = x.into();
                        list.push(v)
                    }
                    self.p["fx"] = V::A(list)
                }
                if self.playing("band") {
                    self.stop();
                    self.play(("band", 0))
                }
            }
            "plan" => {
                self.stop();
                if d > 0 && self.plan.len() < 24 {
                    self.plan.push((self.idx[22], self.idx[23]))
                } else if d < 0 {
                    self.plan.pop();
                }
                self.p["lab"]["plan"] = V::A(
                    self.plan
                        .iter()
                        .map(|(a, b)| V::A(vec![(*a).into(), (*b).into()]))
                        .collect(),
                );
                self.persist()
            }
            "tune" | "rec" | "cal" => self.toggle_mic(k != "tune", k == "cal"),
            "slot" => {
                self.halt_mic();
                self.stop();
                self.idx[12] = z;
                self.reported = self.results[z].clone()
            }
            "clearcal" => {
                self.save_cal(0, 0);
                self.persist();
                self.reported = "Compensación restablecida.".into()
            }
            "take" => {
                self.halt_mic();
                if self.playing("take") {
                    self.stop()
                } else if !self.takes[self.idx[12]].is_empty() {
                    self.start(a, self.takes[self.idx[12]].clone(), 0., self.repeat)
                } else {
                    self.say("Graba primero en la toma seleccionada.")
                }
            }
            "midi" => {
                if self.midi.is_some() {
                    self.midi = None;
                    self.learn = None
                } else {
                    self.midi = Midi::open(self.window as usize, self.idx[14] as u32);
                    if self.midi.is_none() {
                        self.say("No se pudo abrir una entrada MIDI.")
                    }
                }
            }
            "mdev" => {
                self.midi = None;
                self.midi_count = Midi::count() as usize;
                self.idx[14] = wrap(self.idx[14], d, self.midi_count.max(1))
            }
            "learn" => {
                if self.midi.is_some() {
                    self.learn = Some(z)
                } else {
                    self.say("Conecta primero una entrada MIDI.")
                }
            }
            "journal" => self.journal = Some(String::new()),
            "commit" => {
                if let Some(t) = self.journal.take().filter(|x| !x.trim().is_empty()) {
                    let mut v = V::default();
                    v["text"] = t.into();
                    v["day"] = date().into();
                    v["bpm"] = self.bpm().into();
                    self.p["journal"].list().insert(0, v);
                    self.persist()
                }
            }
            "journalpage" => self.idx[13] = wrap(self.idx[13], d, self.p["journal"].count().max(1)),
            "build" => {
                let sc = self.scale();
                if self.stepseq.len() == sc.len() {
                    self.shuffle_scale();
                    return;
                }
                if z == self.stepseq.len() {
                    self.stepseq.push(z);
                    self.listen(vec![sc[z].m], false);
                    if self.stepseq.len() == sc.len() {
                        self.say("¡Escala completa! Tócala ahora sobre el pedal.")
                    }
                } else {
                    self.say(format!("Busca el grado {}.", sc[self.stepseq.len()].deg))
                }
            }
            "reset" => self.shuffle_scale(),
            "metrics" | "import" | "export" | "music" | "wav" | "gif" | "print" => {
                if let Err(e) = self.file(k) {
                    self.say(e)
                }
            }
            _ => {}
        }
    }
    pub fn cc(&mut self, msg: usize) {
        if self.midi.is_none() || msg & 0xf0 != 0xb0 || (msg >> 16) & 127 < 64 {
            return;
        }
        let cc = ((msg >> 8) & 127) as i32;
        if let Some(i) = self.learn.take() {
            for j in 0..3 {
                if self.p["cc"][&j.to_string()] == cc.into() {
                    self.p["cc"][&j.to_string()] = V::Null
                }
            }
            self.p["cc"][&i.to_string()] = cc.into();
            self.say(format!("Asignado CC {cc}"));
            self.persist();
            return;
        }
        for (i, a) in [("line", 1), ("metro", 0), ("stop", 0)]
            .into_iter()
            .enumerate()
        {
            if self.p["cc"][&i.to_string()] == cc.into() {
                self.act(a);
                return;
            }
        }
    }
    pub fn file(&mut self, k: &str) -> Result<(), String> {
        self.stop();
        self.halt_mic();
        if k == "print" {
            return crate::visual::print(self);
        }
        if k == "wav" && self.takes[self.idx[12]].is_empty() {
            return Err("La toma seleccionada está vacía.".into());
        }
        let Some(path) = dialog(self.window, k) else {
            return Ok(());
        };
        let err = |_| "No se pudo escribir el archivo.".to_string();
        match k {
            "import" => {
                let v = bounded(&path, 12_000_000)?;
                let p = read(std::str::from_utf8(&v).unwrap_or(""))
                    .ok_or("Formato de progreso incompatible. Se conserva el actual.")?;
                if !confirm(self.window,&format!("La copia contiene {} lecciones y {} entradas de bitácora. ¿Reemplazar el progreso actual? Se conservará una copia anterior.",p["done"].count(),p["journal"].count())){return Ok(())}
                let h = home();
                if h.exists() {
                    fs::copy(
                        &h,
                        h.with_file_name(format!(
                            "antes-{}.json",
                            std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_nanos()
                        )),
                    )
                    .map_err(|_| "No se pudo respaldar el progreso anterior.")?;
                }
                save(&h, &export(&p)).map_err(err)?;
                let mut fresh = App::new(p);
                fresh.window = self.window;
                fresh.takes = std::mem::take(&mut self.takes);
                fresh.results = std::mem::take(&mut self.results);
                fresh.vault = std::mem::take(&mut self.vault);
                fresh.idx[12] = self.idx[12];
                fresh.load_levels();
                *self = fresh;
                self.go(13);
            }
            "metrics" => save(&path, &crate::learning::export_events(&self.p)).map_err(err)?,
            "export" => save(&path, &export(&self.p)).map_err(err)?,
            "music" => {
                let a = bounded(&path, 1500000)?;
                let mut l = parse_music(&a).ok_or(
                    "Usa un MIDI o MusicXML monofónico, sin comprimir, con figuras sencillas.",
                )?;
                l.title = path.file_stem().unwrap().to_string_lossy().to_string();
                self.custom = Some(l);
                self.idx[5] = 14;
                self.idx[6] = 0;
                self.refresh_line()
            }
            "wav" => {
                let i = self.idx[12];
                crate::takes::export(&path, &self.takes[i])?;
                self.saved_take(i);
            }
            "gif" => crate::visual::export_gif(self, &path)?,
            _ => {}
        }
        self.say("Archivo procesado correctamente.");
        Ok(())
    }
}
