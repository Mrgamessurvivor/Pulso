//! The score is the single source of musical time for playback, coaching and recording.
use crate::{
    app::App,
    data::{date, V},
    draw::*,
    music::*,
};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub lesson: Option<usize>,
    pub hint: Option<usize>,
    pub only_fret: bool,
    pub annotations: Vec<String>,
    pub voices: Vec<(f32, f32, i32)>,
    pub repeat: usize,
    pub preview: usize,
    pub key: i32,
    pub variant: bool,
    pub spelling: Vec<(i32, i32)>,
}
#[derive(Default)]
pub struct Study {
    pub key: i32,
    pub variant: bool,
    pub panel: bool,
    pub options: bool,
    pub help: usize,
    pub selected: Option<usize>,
    pub stand: bool,
    pub context: Option<(usize, usize)>,
    pub practice_voice: usize,
    pub fret_target: Option<(i32, i32)>,
    pub band_training: bool,
    pub band_closed: bool,
    pub accent: Option<i32>,
    pub reading: usize,
    pub return_to: bool,
    pub cut: Option<(usize, usize)>,
    pub reveal: bool,
    pub blind: Option<bool>,
    pub attack: u32,
    pub doubt: bool,
    pub resume: Option<usize>,
    pub trouble: Option<usize>,
    pub tutor: Option<usize>,
    pub correct: Option<bool>,
    pub positions: usize,
    pub focused: bool,
    last: Option<Instant>,
    touch: Option<Instant>,
    active: Duration,
    listening: Duration,
    idle: Duration,
}
impl Study {
    pub fn reset(&mut self) {
        self.key = 0;
        self.variant = false;
        self.panel = false;
        self.options = false;
        self.help = 0;
        self.selected = None;
        self.stand = false;
        self.context = None;
        self.accent = None;
        self.cut = None;
        self.resume = None;
        self.trouble = None;
        self.positions = 0;
        self.reveal = false;
        self.return_to = false;
        self.blind = None;
    }
    pub fn touch(&mut self) {
        self.touch = Some(Instant::now());
        self.focused = true;
    }
    pub fn track(&mut self, audible: bool) {
        let now = Instant::now();
        let dt = now.duration_since(self.last.replace(now).unwrap_or(now));
        if dt > Duration::from_secs(2) {
            return;
        }
        if audible {
            self.listening += dt;
        }
        if self.focused && (audible || self.touch.is_some_and(|t| t.elapsed().as_secs() < 45)) {
            self.active += dt;
        } else if !audible {
            self.idle += dt;
        }
    }
    pub fn account(&mut self, p: &mut V) {
        let day = date();
        for (kind, d) in [
            ("seconds", &mut self.active),
            ("listening", &mut self.listening),
            ("idle", &mut self.idle),
        ] {
            let s = d.as_secs();
            *d -= Duration::from_secs(s);
            let v = &mut p[kind][&day];
            *v = v.n().saturating_add(s.min(i32::MAX as u64) as i32).into();
        }
    }
}

pub const KEY_NAMES: [&str; 12] = [
    "Do", "Re♭", "Re", "Mi♭", "Mi", "Fa", "Sol♭", "Sol", "La♭", "La", "Si♭", "Si",
];
// Keep the scale degree even when two pitches are enharmonic.
fn respell(base: i32, m: i32, key: i32) -> (i32, i32) {
    let degree = BASE.iter().position(|&p| p >= base.rem_euclid(12)).unwrap() as i32;
    let j = (degree + [0, 1, 1, 2, 2, 3, 4, 4, 5, 5, 6, 6][key as usize]) % 7;
    let alt = (m - BASE[j as usize] + 6).rem_euclid(12) - 6;
    (((m - alt) / 12 - 2) * 7 + j - 4, alt)
}
pub fn lesson(c: &Course, i: usize, n: i32, key: i32, variant: bool) -> Line {
    let row = &c.route[i];
    let key = if i >= 22 || matches!(i, 16 | 17) {
        key.rem_euclid(12)
    } else {
        0
    };
    let mut l = Line::from(row[6], row[7]);
    let mut turns = 1;
    let mut sample = None;
    match i {
        0 => {
            let mut v = open(n);
            v.extend(open(n).into_iter().rev());
            while v.len() % 4 != 0 {
                v.push(0)
            }
            l = Line::new(v);
        }
        1 | 2 => {
            turns = if i == 1 { 4 } else { 8 };
            sample = Some(l.notes.len());
            l = Line::new(l.notes.repeat(turns));
        }
        3 => {
            turns = 2;
            l = Line::new(l.notes.repeat(2));
        }
        9 => {
            l.notes
                .extend(l.notes[..7].iter().rev().copied().collect::<Vec<_>>());
            l.notes.push(0);
            l.dur = vec![1.; 16];
        }
        12 | 14 => {
            let mut b = l.notes.clone();
            for x in &mut b {
                if (i == 12 && *x == 40) || (i == 14 && *x == 47) {
                    *x -= 1
                }
            }
            l.notes.extend(b);
            l.dur = vec![1.; 8];
            for j in 0..2 {
                for &m in &l.notes[4 * j..4 * j + if i == 12 { 3 } else { 4 }] {
                    l.plan.voices.push((j as f32 * 4., 3.8, m + 12))
                }
            }
        }
        16 | 17 => {
            if variant {
                l.notes = if i == 16 {
                    vec![41, 41, 40, 40]
                } else {
                    vec![38, 31, 36, 36]
                }
            }
            for (j, tones) in [
                [50, 53, 57, 60],
                [43, 47, 50, 53],
                [48, 52, 55, 59],
                [48, 52, 55, 59],
            ]
            .iter()
            .enumerate()
            {
                if !variant || j < 2 {
                    for m in tones {
                        l.plan.voices.push((4. * j as f32, 3.85, *m))
                    }
                }
            }
        }
        18 => {
            l.notes = vec![
                38, 40, 41, 43, 45, 47, 48, 50, 38, 39, 41, 43, 45, 46, 48, 50,
            ];
            l.dur = vec![1.; 16];
            l.plan.voices.push((0., 16., 38));
        }
        _ => {}
    }
    l.title = format!("{} · {}", i + 1, row[1]);
    let shift = if key >= 9 { key - 12 } else { key };
    for (_, _, m) in &mut l.plan.voices {
        *m += shift;
    }
    if i >= 22 || matches!(i, 16 | 17) {
        l.title.push_str(&format!(" · {}", KEY_NAMES[key as usize]));
    }
    for m in &mut l.notes {
        let orig = *m;
        if orig > 0 {
            *m += shift;
        }
        let p = if i == 21 && orig == 44 {
            (7, 1)
        } else if key != 0 {
            respell(orig, *m, key)
        } else {
            crate::visual::step(*m)
        };
        l.plan.spelling.push(p);
    }
    l.plan.key = key;
    l.plan.variant = variant;
    l.plan.lesson = Some(i);
    l.plan.repeat = turns;
    l.plan.preview = sample.unwrap_or(l.notes.len());
    l
}
impl Line {
    pub fn preview_len(&self, short: bool) -> f32 {
        if short && self.plan.preview > 0 {
            self.dur.iter().take(self.plan.preview).sum()
        } else {
            self.len()
        }
    }
    pub fn display(&self, i: usize, abc: bool) -> String {
        let abc = if self.plan.lesson == Some(3) {
            i >= 4
        } else {
            abc
        };
        if let Some(&(p, alt)) = self.plan.spelling.get(i) {
            let j = (p + 4).rem_euclid(7) as usize;
            format!("{}{}", if abc { ABC[j] } else { SOL[j] }, acc(alt))
        } else {
            note(self.notes[i], abc)
        }
    }
    pub fn finger(&self, i: usize, n: i32, abc: bool) -> String {
        if self.plan.lesson == Some(8) {
            format!("{}/{}", note(38, abc), self.notes[i] - 38)
        } else {
            position(
                self.notes[i],
                n,
                if self.plan.lesson == Some(3) {
                    i >= 4
                } else {
                    abc
                },
            )
        }
    }
    pub fn pages(&self) -> Vec<usize> {
        let mut starts = vec![0];
        let mut beat = 0.;
        let mut bar = 0;
        for (i, &v) in self.dur.iter().enumerate() {
            if beat % (self.meter.max(1) as f32) == 0. {
                bar = i;
            }
            if i - starts.last().unwrap() >= 8 {
                starts.push(if bar > *starts.last().unwrap() {
                    bar
                } else {
                    i
                });
            }
            beat += v;
        }
        starts
    }
    pub fn window(&self, start: usize, selected: usize) -> (usize, usize) {
        let starts = self.pages();
        let ix = if selected == usize::MAX {
            start
        } else {
            selected
        };
        let j = starts.partition_point(|&v| v <= ix).saturating_sub(1);
        (
            starts[j],
            starts.get(j + 1).copied().unwrap_or(self.notes.len()),
        )
    }
    pub fn bar_of(&self, i: usize) -> usize {
        (self.dur.iter().take(i).sum::<f32>() / self.meter as f32) as usize + 1
    }
    pub fn bars(&self) -> usize {
        (self.len() / self.meter.max(1) as f32).ceil() as usize
    }
}
impl App {
    pub fn accent(&self) -> i32 {
        self.study
            .accent
            .unwrap_or(if self.line.plan.lesson == Some(19) {
                1
            } else {
                0
            })
    }
    pub fn practice_credit(&mut self, source: &str) {
        let Some(id) = self.line.plan.lesson else {
            return;
        };
        let bpm = self.bpm();
        let rec = &mut self.p["skills"][&id.to_string()];
        rec["played"] = date().into();
        rec["how"] = source.into();
        rec["bpm"] = bpm.into();
        rec["helps"] = self.study.help.into();
        if id >= 22 || matches!(id, 16 | 17) {
            rec["tones"][&self.line.plan.key.to_string()] = true.into();
        }
        if self.page == 1 {
            self.route_progress(2);
        }
    }
    pub fn quiz_credit(&mut self) {
        let day = date();
        let id = self.idx[1].to_string();
        let r = &mut self.p["skills"][&id];
        if !r["understood"].s().is_empty() && r["understood"].s() < day.as_str() {
            r["remembered"] = day.clone().into();
        }
        if r["understood"].s().is_empty() {
            r["understood"] = day.into();
        }
        self.p["coach"]["introduced"] = true.into();
    }
    fn refocus(&mut self) {
        self.stop();
        self.end_follow();
        self.study.cut = None;
        self.idx[6] = 0;
        self.refresh_line()
    }
    pub fn study_action(&mut self, (id, z): Act) -> bool {
        self.study.touch();
        if id == "options"
            && matches!(self.page, 1 | 2 | 5)
            && self.quiz.is_none()
            && self.game.is_none()
        {
            self.study.options = !self.study.options;
            return true;
        }
        if matches!(
            id,
            "tools" | "stand" | "g_hub" | "back" | "piece" | "school" | "block" | "coach_hx"
        ) {
            self.study.options = false;
        }
        if self.studio_action(id, z) {
            return true;
        }
        if self.takes_action(id, z) {
            return true;
        }
        if self.page == 4 && self.quiz.is_none() && self.tutor_action(id, z) {
            return true;
        }
        if id == "return_course" {
            if self.page == 3 {
                self.drone = false;
            }
            self.study.return_to = false;
            self.go(1);
            return true;
        }
        if id == "reading_range" {
            self.study.reading = (self.study.reading + 1) % 4;
            return true;
        }
        if self.page != 1 || self.quiz.is_some() || self.game.is_some() {
            return false;
        }
        let i = self.idx[1];
        match id {
            "transition" => {
                let fallback = self.p["skills"][&i.to_string()]["trouble"]
                    .n()
                    .saturating_sub(1)
                    .max(1) as usize;
                let missed = self
                    .study
                    .trouble
                    .unwrap_or(fallback)
                    .max(1)
                    .min(self.line.notes.len().saturating_sub(1));
                let end = if self.line.bars() > 1 {
                    (1..self.line.notes.len())
                        .filter(|&j| self.line.bar_of(j) != self.line.bar_of(j - 1))
                        .min_by_key(|&j| j.abs_diff(missed))
                        .unwrap_or(missed)
                } else {
                    missed
                };
                let notes: Vec<_> = self
                    .line
                    .notes
                    .iter()
                    .enumerate()
                    .filter_map(|(j, &m)| (m > 0).then_some(j))
                    .collect();
                if notes.len() >= 2 {
                    let start = notes[notes
                        .partition_point(|&j| j < end)
                        .saturating_sub(1)
                        .min(notes.len() - 2)];
                    let next = *notes.iter().find(|&&j| j > start).unwrap();
                    self.study.resume = None;
                    self.study.panel = false;
                    self.end_follow();
                    self.stop();
                    if self.monitor.ready {
                        self.study.cut = Some((start, 0));
                        self.coach_action("coach_hx");
                    } else {
                        self.listen(
                            vec![self.line.notes[start], self.line.notes[next]].repeat(3),
                            false,
                        );
                        self.say("Escucha el cambio tres veces. Con la HX puedes comprobarlo.");
                    }
                }
            }
            "mode_fret" => {
                let j = self.study.positions % 4;
                if z == [2, 1, 4, 3][j] {
                    self.listen(vec![[40, 39, 47, 46][j]], false);
                    self.study.positions += 1;
                    if j == 3 {
                        self.celebrate(
                            "¡Dos diferencias!",
                            "Segunda y sexta. Mi baja a Mi♭ y Si baja a Si♭.",
                        )
                    }
                } else {
                    self.say("En frigio, retrocede un traste respecto al dórico.")
                }
            }
            "sol_pos" => {
                let j = self.study.positions % 3;
                let target = [0, 5, 10][j];
                if z == target {
                    self.listen(vec![43], false);
                    self.study.positions += 1;
                    if j == 2 {
                        self.celebrate(
                            "¡Tres posiciones!",
                            "Sol al aire, Re/5 y La/10 tienen la misma altura.",
                        )
                    }
                } else {
                    self.say("Sube cinco trastes al pasar a la cuerda más grave.")
                }
            }
            "tools" => {
                self.study.panel = !self.study.panel;
                self.study.cut = None;
                self.end_follow();
                self.stop();
            }
            "route_page" => {
                self.study.selected = None;
                self.study.reveal = false;
                self.study.context = None;
                self.stop();
                self.end_follow();
                self.idx[6] = crate::app::wrap(self.idx[6], z, self.line.pages().len());
                self.remember_position();
            }
            "accent" => {
                self.study.accent = Some((self.accent() + 1) % 3);
                self.stop();
            }
            "route_key" => {
                self.study.key = (self.study.key + z).rem_euclid(12);
                self.refocus();
            }
            "variant" => {
                self.study.variant = !self.study.variant;
                self.refocus();
            }
            "hint_once" => {
                self.study.reveal = !self.study.reveal;
                if self.study.reveal {
                    self.score_hint(
                        self.study
                            .selected
                            .unwrap_or(self.line.pages()[self.idx[6] % self.line.pages().len()]),
                    );
                }
                self.p["skills"][&i.to_string()]["helpLevel"] = self.study.help.into();
                self.p["skills"][&i.to_string()]["hint"] = date().into();
            }
            "scale_jump" => {
                self.study.return_to = true;
                self.f = match i {
                    9 => 1,
                    11 | 21 => 3,
                    18 => 2,
                    _ => 0,
                };
                self.parallel = true;
                self.idx[3] = match i {
                    11 => 1,
                    18 => 4,
                    21 => 2,
                    _ => 0,
                };
                self.drone = matches!(i, 11 | 18 | 21);
                self.go(3);
            }
            "ear_compare" => {
                self.stop();
                let second = pick(2) == 1;
                self.study.blind = Some(second);
                let mut m = self.mixer(3.);
                for k in 0..if i == 12 { 3 } else { 4 } {
                    m.add(
                        0.,
                        2.8,
                        self.line.notes[k + if second { 4 } else { 0 }] + 12,
                        1,
                        0.45,
                    )
                }
                self.start(("compare", 0), m.finish(), 0., false);
            }
            "ear_choose" => {
                if let Some(v) = self.study.blind.take() {
                    if (z == 1) == v {
                        self.celebrate(
                            "¡Buen oído!",
                            if i == 12 {
                                "Escuchaste la tercera."
                            } else {
                                "Escuchaste la séptima."
                            },
                        );
                    } else {
                        self.say(if i == 12 {
                            "Compara Mi y Mi♭. Escucha de nuevo."
                        } else {
                            "Compara Si y Si♭. Escucha de nuevo."
                        });
                    }
                } else {
                    self.say("Primero pulsa «Acorde sorpresa».");
                }
            }
            "recall" => {
                self.begin(1);
            }
            "open_strings" => {
                let mut v = open(self.strings());
                if z == 1 {
                    v.reverse()
                }
                self.listen(v, false);
            }
            "route_record" => {
                self.study.return_to = true;
                self.go(11);
            }
            "back" if self.study.panel => self.study.panel = false,
            _ => return false,
        }
        true
    }
}

impl App {
    fn goal_text(&self, i: usize, original: &str) -> String {
        let l = &self.line;
        match i{
            0=>format!("Empieza por la cuerda grave. Ve hasta la aguda y repítela al volver. Toca {} notas y respeta los silencios del final si aparecen. En Taller puedes escuchar cada dirección.",2*self.strings()),
            1|2=>format!("{} vueltas de {} pulsos. {} {} pulsos en total a {} BPM. La entrada de cuatro clics queda fuera de la cuenta.",l.plan.repeat,l.plan.preview,if i==1{"Di La, Si, Do, Si."}else{"Toca La en cada clic alternando índice y medio. Empieza a 60 BPM."},l.len() as usize,self.bpm()),
            3=>"Primera vuelta en español. Segunda en letras. C es Do, D es Re, E es Mi y F es Fa. Mantén el pulso.".into(),
            8=>"En Re toca 0, 2, 3 y 5. El último Sol también existe al aire, pero aquí buscamos Re/5. La HX reconoce el sonido, no el traste.".into(),
            9=>"Sube y baja Do mayor. Un solo Do arriba y un silencio al final. Abre Taller para pasar a Sol mayor y escuchar Fa♯.".into(),
            11=>"Canta La, Do, Mi y La. En Taller abre La menor natural con pedal y compara Do con Do♯.".into(),
            12|14=>"Escucha los dos compases y localiza la nota que cambia. En Taller prueba reconocer el acorde sin mirar la respuesta.".into(),
            16|17 if self.study.key!=0=>format!("ii–V–I en {}. Toca una nota por compás. Escucha cómo resuelve la voz superior y luego retira la banda en Taller.",KEY_NAMES[self.study.key as usize]),
            16|17=>if (i==16)^self.study.variant{"Toca las fundamentales Re, Sol, Do y Do. Cambia a las notas guía en Taller y resuelve sin acompañamiento los dos últimos compases de la variante."}else{"Sigue Fa, Fa, Mi, Mi sobre Dm7, G7 y Cmaj7. En Taller cambia a las fundamentales. Prueba cantar Do, Si, Si, Si."}.into(),
            18=>"Re dórico y Re frigio sobre el mismo pedal. Cambian Mi y Si por Mi♭ y Si♭. Busca ambos cambios antes de ocultar las pistas.".into(),
            19=>"Marca 2 y 4 con el pie. Toca cuatro negras. Prueba «Solo 2 y 4» en Taller y conserva mentalmente el 1 y el 3.".into(),
            21=>"Toca Si, Mi, Sol♯ y La. Sol♯ es la tercera de E7 y conduce a La. En Taller escucha La menor armónica.".into(),
            22|23=>format!("Tono de {}. {} Cambia de tono en Taller sin mover el tempo. Guarda una toma por tono.",KEY_NAMES[self.study.key as usize],if i==22{"Dos ii–V–I separados por una cuarta."}else{"Prueba a 65 BPM. Revisa una cosa en cada vuelta."}),
            _=>original.into()
        }
    }
    pub fn practice_ui(&self, d: &mut Canvas, r: &[&str]) {
        let i = self.idx[1];
        let l = &self.line;
        if self.study.stand {
            self.stand_ui(d);
            return;
        }
        if self.study.panel || self.study.options {
            d.stepper(257, 96, 284, r[0], "chapter");
            d.rect(549, 108, 1, 18, 0, EDGE);
            d.stepper(
                558,
                96,
                215,
                format!("Lección {} de {}", i + 1, self.c.route.len()),
                "lesson",
            );
        } else {
            d.stepper(
                257,
                96,
                396,
                format!("{}   ·   {} de {}", r[0], i + 1, self.c.route.len()),
                "lesson",
            );
        }
        if self.study.panel {
            if i < 4 {
                d.action(784, 96, 140, 42, '\u{e7fc}', "Juegos", ("g_hub", 0), DIM);
            }
            d.action(
                929,
                96,
                143,
                42,
                '\u{e8fd}',
                "Hacer quiz",
                ("begin", 1),
                DIM,
            );
            d.action(1081, 96, 161, 42, '\u{e72b}', "Volver", ("tools", 0), GREEN);
        } else {
            d.action(1096, 96, 146, 42, '\u{e90f}', "Taller", ("tools", 0), DIM);
            if self.study.help > 0 {
                d.action(
                    878,
                    96,
                    194,
                    42,
                    '\u{ea80}',
                    if self.study.reveal {
                        "Ocultar pista"
                    } else {
                        "Ver una pista"
                    },
                    ("hint_once", 0),
                    SUN,
                );
            }
        }
        d.label(257, 143, 985, 54, r[1], 31, FG, 700);
        if self.study.panel {
            self.workshop(d, i);
            return;
        }
        d.rect(257, 205, 985, 151, 14, PANEL);
        d.para(277, 220, 455, 131, r[3], 17, FG);
        d.rect(749, 224, 1, 112, 0, EDGE);
        if let Some(k) = self.study.selected.filter(|&k| k < l.notes.len()) {
            self.position_ui(d, k);
        } else {
            d.para(770, 220, 456, 131, self.goal_text(i, r[4]), 17, ICE);
        }
        let pages = l.pages();
        let selected = self.note_index();
        let page = if selected == usize::MAX {
            self.idx[6] % pages.len()
        } else {
            pages.partition_point(|&v| v <= selected).saturating_sub(1)
        };
        let b = self.beat();
        let running = self.playing("line");
        let preview =
            running && self.play.as_ref().unwrap().action.1 == 0 && l.plan.preview < l.notes.len();
        let bar = if selected != usize::MAX {
            l.bar_of(selected)
        } else {
            l.bar_of(pages[page])
        };
        let status = if running {
            crate::studio::counter(b, l.meter, l.preview_len(preview))
        } else {
            format!(
                "Compás {bar} de {}   ·   {} pulsos{}",
                l.bars(),
                l.len(),
                if i >= 22 {
                    format!("   ·   {}", KEY_NAMES[self.study.key as usize])
                } else {
                    String::new()
                }
            )
        };
        d.label(
            260,
            360,
            435,
            39,
            &status,
            17,
            if running { GREEN } else { FG },
            600,
        );
        let pulse = if running {
            Some(b.floor() as i32)
        } else if selected != usize::MAX {
            Some(l.dur.iter().take(selected).sum::<f32>() as i32)
        } else {
            None
        };
        for j in 0..4 {
            let hot = pulse.is_some_and(|p| p.rem_euclid(4) == j);
            let x = 692 + j * 38;
            if hot {
                d.dot(x, 380, 29, 29, if b < 0. && running { SUN } else { GREEN });
            }
            d.center(
                x - 17,
                363,
                34,
                34,
                (j + 1).to_string(),
                16,
                if hot { INK } else { DIM },
            );
        }
        if pages.len() > 1 {
            d.stepper(
                995,
                359,
                247,
                format!("Vista {} de {}", page + 1, pages.len()),
                "route_page",
            );
        } else {
            d.center(
                1020,
                360,
                222,
                39,
                ["Acento en 1", "Acentos en 2 y 4", "Solo 2 y 4"][self.accent() as usize],
                16,
                DIM,
            );
        }
        self.lesson_score(d, 257, 403, 985, 189, pages[page], selected);
        self.transport(d, 606);
        if self.study.options && self.coach.follow.is_none() {
            d.rect(257, 668, 985, 112, 14, PANEL);
            d.label(280, 676, 710, 28, "Practicar la lección", 16, DIM, 600);
            let mut commands = vec![
                ('\u{e7f6}', "Seguir con HX", ("coach_hx", 0)),
                ('\u{e720}', "Mis tomas", ("route_record", 0)),
                ('\u{e740}', "Modo atril", ("stand", 0)),
                ('\u{e8fd}', "Hacer quiz", ("begin", 1)),
            ];
            if i < 4 {
                commands.insert(3, ('\u{e7fc}', "5 juegos", ("g_hub", 0)));
            }
            let width = 957 / commands.len() as i32;
            for (j, (icon, name, action)) in commands.into_iter().enumerate() {
                let x = 272 + j as i32 * width;
                d.action(x, 711, width - 6, 50, icon, name, action, FG);
                if j > 0 {
                    d.rect(x - 3, 725, 1, 22, 0, EDGE);
                }
            }
        } else {
            self.lesson_coach(d, r[5]);
        }
    }
    fn workshop(&self, d: &mut Canvas, i: usize) {
        let r = &self.p["skills"][&i.to_string()];
        let understood = self.p["done"].arr().contains(&i.into());
        for (j, (name, ok)) in [
            ("Entendí", understood),
            ("Toqué", !r["played"].s().is_empty()),
            ("Recordé", !r["remembered"].s().is_empty()),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 257 + j as i32 * 333;
            d.card(x, 216, 318, 76);
            d.label(x + 16, 224, 280, 25, name, 16, DIM, 600);
            d.label(
                x + 16,
                250,
                287,
                33,
                if ok {
                    if j == 1 {
                        r["how"].s()
                    } else {
                        "Completado"
                    }
                } else {
                    [
                        "Haz el quiz",
                        "Toca o registra tu práctica",
                        "Repite el quiz otro día",
                    ][j]
                },
                18,
                if ok { GREEN } else { FG },
                600,
            );
        }
        d.card(257, 309, 985, 220);
        let (name,tip)=match i{
            0=>("Escucha tu afinación","Sin compás. Identifica las cuerdas por el sonido antes de volver a la partitura."),
            8=>("Un Sol en tres cuerdas","Busca el mismo Sol. Empieza en la cuerda Sol, pasa a Re y termina en La. Elige el traste que produce exactamente la misma altura."),
            12|14=>("Acorde sorpresa","Escucha y elige qué acorde sonó. La respuesta se revela al elegir."),
            16|17=>("Cambiar la resolución","En Do, Dm7 → G7 → Cmaj7. Toca las fundamentales y después las notas guía. Al cambiar de parte se retira la banda en la resolución. Prueba ahora otro tono."),
            18=>("Encuentra las diferencias","Toca Mi y Mi♭ en la cuerda Re. Después, Si y Si♭ en Sol. Elige el traste de la nota indicada. En la partitura escucharás las dos escalas sobre Re."),
            22|23=>("Los doce tonos","Cambia la tónica y conserva las duraciones. La guía por HX y las tomas correctas registran el tono."),
            9|11|21=>("Prueba en otra pantalla","Abre la escala con su tónica preparada. Vuelve a la lección desde el botón inferior."),
            _=>("Práctica deliberada","Oculta las ayudas por etapas. Cuando termines con tu propio instrumento puedes registrar una práctica manual.")
        };
        d.t(282, 324, 927, name, 24, FG, true);
        d.para(282, 365, 917, 60, tip, 18, DIM);
        let y = 442;
        match i {
            8 => {
                let j = self.study.positions % 3;
                d.label(
                    281,
                    y,
                    329,
                    50,
                    &format!("Cuerda {}   ·   {} de 3", ["Sol", "Re", "La"][j], j + 1),
                    19,
                    ICE,
                    600,
                );
                for (x, k) in [5, 10, 0].into_iter().enumerate() {
                    d.btn(
                        635 + x as i32 * 190,
                        y,
                        172,
                        50,
                        format!("Traste {k}"),
                        ("sol_pos", k),
                        SUB,
                    );
                }
            }
            0 => {
                d.btn(
                    282,
                    y,
                    345,
                    50,
                    "De grave a aguda",
                    ("open_strings", 0),
                    ICE,
                );
                d.btn(
                    640,
                    y,
                    345,
                    50,
                    "De aguda a grave",
                    ("open_strings", 1),
                    SUB,
                );
            }
            12 | 14 => {
                d.btn(282, y, 302, 50, "Acorde sorpresa", ("ear_compare", 0), ICE);
                for j in 0..2 {
                    d.btn(
                        599 + j * 310,
                        y,
                        292,
                        50,
                        if i == 12 {
                            ["Do mayor", "Do menor"]
                        } else {
                            ["Cmaj7", "C7"]
                        }[j as usize],
                        ("ear_choose", j),
                        SUB,
                    );
                }
            }
            16 | 17 => {
                d.btn(
                    282,
                    y,
                    370,
                    50,
                    if (i == 16) ^ self.study.variant {
                        "Pasar a notas guía"
                    } else {
                        "Pasar a fundamentales"
                    },
                    ("variant", 0),
                    ICE,
                );
                d.btn(668, y, 220, 50, "Escuchar", ("line", 0), SUB);
                d.btn(
                    905,
                    y,
                    307,
                    50,
                    format!("{}  ·  Otro tono →", KEY_NAMES[self.study.key as usize]),
                    ("route_key", 1),
                    LILAC,
                );
            }
            22 | 23 => {
                d.btn(282, y, 65, 50, "‹", ("route_key", -1), SUB);
                d.center(
                    351,
                    y,
                    137,
                    50,
                    KEY_NAMES[self.study.key as usize],
                    22,
                    GREEN,
                );
                d.btn(493, y, 65, 50, "›", ("route_key", 1), SUB);
                d.btn(582, y, 285, 50, "Escuchar en este tono", ("line", 0), ICE);
                let count = (0..12).filter(|k| r["tones"][&k.to_string()].yes()).count();
                d.center(
                    890,
                    y,
                    300,
                    50,
                    format!("{} de 12 tonos tocados", count),
                    19,
                    DIM,
                );
            }
            18 => {
                let j = self.study.positions % 4;
                d.label(
                    277,
                    y,
                    294,
                    49,
                    ["Mi en Re", "Mi♭ en Re", "Si en Sol", "Si♭ en Sol"][j],
                    20,
                    FG,
                    600,
                );
                for z in 1..=4 {
                    d.btn(
                        457 + z * 82,
                        y,
                        70,
                        48,
                        z.to_string(),
                        ("mode_fret", z),
                        SUB,
                    );
                }
                d.btn(815, y, 196, 49, "Re dórico", ("modes", 0), ICE);
                d.btn(1020, y, 194, 49, "Re frigio", ("modes", 1), LILAC);
            }
            9 | 11 | 21 => d.btn(
                282,
                y,
                407,
                50,
                [
                    "Abrir Sol mayor",
                    "La menor natural",
                    "Re dórico con pedal",
                    "La menor armónica",
                ][[9, 11, 18, 21].iter().position(|v| *v == i).unwrap()],
                ("scale_jump", 0),
                ICE,
            ),
            _ => {
                d.btn(
                    282,
                    y,
                    355,
                    50,
                    "Registrar que lo toqué",
                    ("coach_practiced", 0),
                    ICE,
                );
                d.btn(652, y, 290, 50, "Revisar de memoria", ("recall", 0), SUB);
            }
        }
        d.action(
            257,
            550,
            249,
            53,
            '\u{e916}',
            ["Acento en 1", "Acentos en 2 y 4", "Solo 2 y 4"][self.accent() as usize],
            ("accent", 0),
            FG,
        );
        d.action(
            519,
            550,
            296,
            53,
            '\u{e768}',
            if self.playing("metro") {
                "Detener metrónomo"
            } else {
                "Escuchar metrónomo"
            },
            ("metro", 0),
            FG,
        );
        d.action(
            968,
            550,
            274,
            53,
            '\u{e720}',
            "Mis tomas A y B",
            ("route_record", 0),
            FG,
        );
        d.card(257, 621, 985, 148);
        d.action(
            898,
            632,
            321,
            40,
            '\u{e8d6}',
            "Practicar dos notas",
            ("transition", 0),
            DIM,
        );
        d.label(
            281,
            631,
            604,
            38,
            &format!(
                "Mi práctica    ·    {} estrellas en esta lección",
                r["stars"].n()
            ),
            19,
            LILAC,
            700,
        );
        d.para(282,679,574,78,"Para ganar una estrella, graba una toma completa. Practica el pulso difícil con sus vecinos.",17,FG);
        d.btn(
            898,
            686,
            321,
            52,
            "Aislar pulso difícil",
            ("isolate", 0),
            SUB,
        );
    }
}

impl App {
    fn tutor_action(&mut self, id: &str, z: i32) -> bool {
        match id {
            "reason" => {
                self.study.tutor = Some(0);
                self.study.correct = None;
                self.stop()
            }
            "reason_exit" | "back" if self.study.tutor.is_some() => self.study.tutor = None,
            "reason_answer" if self.study.tutor.is_some() => {
                let step = self.study.tutor.unwrap();
                let right = [1, 3, 0, 2, 1, 0, 1, 0][step];
                if self.study.correct != Some(true) {
                    self.study.correct = Some(z == right);
                }
            }
            "reason_next" if self.study.correct == Some(true) => {
                let n = self.study.tutor.unwrap_or(0) + 1;
                if n == 8 {
                    self.study.tutor = None;
                    self.celebrate(
                        "¡Ocho casos resueltos!",
                        "Empieza sin límite y busca precisión.",
                    );
                } else {
                    self.study.tutor = Some(n)
                }
                self.study.correct = None;
            }
            _ => return false,
        }
        true
    }
    pub fn reason_ui(&self, d: &mut Canvas, i: usize) {
        let f = [0, -1, 3, -4, 0, 0, 2, 2][i];
        let majors = scale(f, &self.c.scales[0], false, self.abc());
        let root = &majors[0].label;
        let minor = &majors[5].label;
        d.label(
            257,
            106,
            741,
            50,
            &format!("Entender armaduras   /   {} de 8", i + 1),
            29,
            FG,
            700,
        );
        d.btn(1025, 110, 217, 42, "Volver", ("reason_exit", 0), SUB);
        d.card(257, 180, 985, 205);
        crate::visual::signature(d, 278, 200, 427, 155, f, 1.);
        d.para(735,204,473,158,if i<4{"Sin signos, Do mayor. Un bemol, Fa mayor. Con sostenidos, sube un semitono desde el último. Con dos o más bemoles, busca el penúltimo."}else{"La relativa menor usa las mismas notas y empieza en el sexto grado. La paralela menor conserva la tónica y baja los grados 3, 6 y 7."},19,FG);
        let q = if i < 4 {
            "¿Cómo encuentras la tónica mayor de esta armadura?".into()
        } else {
            format!(
                "{root} mayor y {} menor natural   ·   ¿Qué conservan?",
                if i % 2 == 0 { minor } else { root }
            )
        };
        d.label(257, 400, 978, 58, &q, 23, FG, 700);
        let choices = if i < 4 {
            vec![
                "Subo desde el último ♯",
                "Sin signos, parto de Do",
                "Busco el penúltimo ♭",
                "Un solo ♭, parto de Fa",
            ]
        } else {
            vec!["La tónica", "La armadura"]
        };
        for (j, x) in choices.iter().enumerate() {
            d.btn(
                257 + (j as i32 % 2) * 496,
                467 + (j as i32 / 2) * 62,
                481,
                51,
                *x,
                ("reason_answer", j as i32),
                SUB,
            );
        }
        if let Some(ok) = self.study.correct {
            let tip = if i < 4 {
                rule(f, &majors, self.abc())
            } else if i % 2 == 0 {
                format!("{minor} menor es la relativa de {root} mayor. Comparten la armadura.")
            } else {
                format!("{root} menor es paralela a {root} mayor. Ambas empiezan en {root}.")
            };
            d.para(
                259,
                613,
                681,
                113,
                format!(
                    "{}   ·   {tip}",
                    if ok { "¡Bien!" } else { "Intenta otra vez" }
                ),
                19,
                if ok { GREEN } else { SUN },
            );
            if ok {
                d.btn(
                    977,
                    625,
                    265,
                    51,
                    if i == 7 { "Terminar" } else { "Siguiente" },
                    ("reason_next", 0),
                    GREEN,
                );
            }
        }
    }
    pub fn speed_tip(&self) -> String {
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
        let v = &self.p["tones"][&self.f.to_string()];
        let times: Vec<_> = v["times"]
            .arr()
            .iter()
            .map(|m| m.n().max(0) as u64)
            .collect();
        let acc = v["right"].n() as i64 * 100 / v["attempts"].n().max(1) as i64;
        let stat = if times.is_empty() {
            format!("{} intentos sin aciertos cronometrados.", v["attempts"].n())
        } else {
            format!(
                "{} %   ·   Mediana {} ms en {} aciertos.",
                acc,
                crate::app::median(&times),
                times.len()
            )
        };
        format!(
            "{stat} {}",
            if self.idx[18] != 5 && self.p["pace"][&key]["days"].n() >= 2 {
                "Dos días ≥ 90 %. Acorta solo el tiempo visible."
            } else {
                if self.idx[18] == 5 {
                    "Ensayo dirigido. Para avanzar mezcla tonos en dos días."
                } else {
                    "Busca 90 % sin ayuda en dos días antes de acortar la exposición."
                }
            }
        )
    }
}
