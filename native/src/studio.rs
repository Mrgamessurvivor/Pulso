//! Lesson interaction and transfer to fretboard / band. Nothing starts on restore.
use crate::{app::App, data::V, draw::*, music::*, visual::staff};

pub fn counter(beat: f32, meter: i32, total: f32) -> String {
    let n = meter.max(1);
    if beat < 0. {
        return format!(
            "Entrada  ·  {} de {n}",
            (n + beat.floor() as i32 + 1).clamp(1, n)
        );
    }
    let end = total.ceil().max(1.) as i32;
    let i = (beat.floor() as i32).min(end - 1);
    format!(
        "Compás {} de {}   ·   Pulso {} de {n}   ·   {}/{end}",
        i / n + 1,
        (end + n - 1) / n,
        i % n + 1,
        i + 1
    )
}
pub fn fragment(l: &Line, at: usize, full: bool) -> (usize, usize) {
    let at = at.min(l.notes.len().saturating_sub(1));
    let t = l.dur.iter().take(at).sum::<f32>().floor();
    let n = l.meter.max(1) as f32;
    let lo = if full {
        (t / n).floor() * n
    } else {
        (t - 1.).max(0.)
    };
    let hi = if full { lo + n } else { t + 2. };
    let mut start = 0;
    let mut end = 0;
    let mut b = 0.;
    for (i, d) in l.dur.iter().enumerate() {
        if b + d <= lo {
            start = i + 1
        }
        if b < hi {
            end = i + 1
        }
        b += d;
    }
    (start, end)
}
impl App {
    pub fn save_view(&mut self) {
        if self.page != 1 || self.line.plan.lesson != Some(self.idx[1]) {
            return;
        }
        let v = &mut self.p["viewV2"];
        v["id"] = self.idx[1].into();
        v["page"] = self.idx[6].into();
        v["key"] = self.study.key.into();
        v["help"] = self.study.help.into();
        v["variant"] = self.study.variant.into();
        v["note"] = self.study.selected.map(|i| i.into()).unwrap_or(V::Null);
        v["stand"] = self.study.stand.into();
        v["panel"] = self.study.panel.into();
        v["click"] = self.click.into();
        v["repeat"] = self.repeat.into();
    }
    pub fn resume_view(&mut self) {
        let v = self.p["viewV2"].clone();
        if v["id"] == V::Null {
            return;
        }
        self.idx[1] = v["id"].n().clamp(0, 23) as usize;
        self.study.key = v["key"].n().rem_euclid(12);
        self.study.variant = v["variant"].yes();
        self.study.help = v["help"].n().clamp(0, 2) as usize;
        self.go(1);
        self.study.panel = v["panel"].yes();
        self.study.stand = !self.study.panel && v["stand"].yes();
        self.repeat = v["repeat"].yes();
        self.click = v["click"].yes();
        self.idx[6] = (v["page"].n().max(0) as usize).min(self.line.pages().len() - 1);
        if let V::N(n) = v["note"] {
            self.study.selected =
                (n >= 0. && n < self.line.notes.len() as f64).then_some(n as usize)
        }
    }
    pub fn lesson_score(
        &self,
        d: &mut Canvas,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start: usize,
        sel: usize,
    ) {
        let mut l = self.line.clone();
        let (lo, end) = l.window(start, sel);
        let space = (w - 124) / ((end - lo).max(1) as i32);
        l.plan.only_fret = self.study.help == 1;
        if self.study.reveal {
            l.plan.hint = Some(self.study.selected.unwrap_or(lo).clamp(lo, end - 1))
        }
        staff(
            d,
            &l,
            x,
            y,
            w,
            h,
            sel,
            self.study.help == 2 && !self.study.reveal,
            self.study.help < 2,
            self.abc(),
            self.strings(),
            lo,
        );
        for i in lo..end {
            if l.notes[i] <= 0 {
                continue;
            }
            d.hit(
                x + 107 + (i - lo) as i32 * space,
                y + 5,
                space,
                h - 10,
                ("score_note", i as i32),
            );
            *d.labels.last_mut().unwrap() = if self.study.help == 0 || l.plan.hint == Some(i) {
                format!(
                    "Nota {} · {} · {}",
                    i + 1,
                    l.display(i, self.abc()),
                    l.finger(i, self.strings(), self.abc())
                )
            } else {
                format!("Escuchar nota {}", i + 1)
            };
        }
    }
    pub fn position_ui(&self, d: &mut Canvas, k: usize) {
        let m = self.line.notes[k];
        if self.study.help == 2 && !self.study.reveal {
            d.label(
                769,
                232,
                443,
                97,
                "Escucha y busca la posición. Pulsa «Ver una pista» para comprobarla.",
                19,
                ICE,
                600,
            );
            return;
        }
        let s = if self.line.plan.lesson == Some(8) {
            38
        } else {
            open(self.strings())
                .into_iter()
                .rev()
                .find(|&s| s <= m)
                .unwrap_or(23)
        };
        let f = m - s;
        let label = if self.study.help == 1 && !self.study.reveal {
            "¿Qué nota es?".into()
        } else {
            self.line.display(k, self.abc())
        };
        d.label(
            774,
            215,
            428,
            40,
            &format!(
                "{label}    ·   Cuerda {}    ·    Traste {f}",
                note(s, self.abc())
            ),
            20,
            ICE,
            700,
        );
        for j in 0..7 {
            let x = 787 + 64 * j;
            let v = (f - 3).max(0) + j;
            d.center(x - 23, 260, 46, 27, v.to_string(), 15, DIM);
            d.line(x + 30, 289, x + 30, 337, 2., EDGE);
            d.line(x - 31, 313, x + 31, 313, 2., DIM);
            if v == f {
                d.dot(x, 313, 28, 28, GREEN);
                d.dot(x, 313, 8, 8, INK);
            }
        }
    }
    pub fn stand_ui(&self, d: &mut Canvas) {
        let pages = self.line.pages();
        let sel = self.note_index();
        let start = pages[self.idx[6] % pages.len()];
        let current = if sel == usize::MAX { start } else { sel };
        let b = if self.playing("line") {
            self.beat()
        } else {
            self.line.dur.iter().take(current).sum()
        };
        d.label(259, 112, 972, 65, self.c.route[self.idx[1]][1], 32, FG, 700);
        d.label(
            259,
            185,
            962,
            47,
            &counter(b, self.line.meter, self.line.len()),
            24,
            ICE,
            600,
        );
        d.zoom_notation(257, 257, 1.40, |d| {
            self.lesson_score(d, 0, 0, 703, 246, start, sel)
        });
        d.btn(
            257,
            648,
            357,
            70,
            if self.playing("line") {
                "Detener"
            } else {
                "Tocar con entrada"
            },
            if self.playing("line") {
                ("stop", 0)
            } else {
                ("line", 1)
            },
            GREEN,
        );
        d.btn(625, 648, 308, 70, "Siguiente vista", ("route_page", 1), SUB);
        d.btn(945, 648, 297, 70, "Salir · Esc", ("stand", 0), SUB);
    }
    pub fn studio_action(&mut self, id: &str, z: i32) -> bool {
        if self.quiz.is_some() || self.game.is_some() {
            return false;
        }
        match id {
            "back" if self.page == 1 && self.study.stand => self.study.stand = false,
            "stand" => {
                self.study.stand = !self.study.stand;
                self.study.panel = false;
            }
            "coach_toggle" => {
                let k = self.idx[1].to_string();
                let v = &mut self.p["coach"]["hidden"][&k];
                *v = (!v.yes()).into();
                self.persist()
            }
            "score_note" if self.page == 1 => {
                let i = z as usize;
                let Some(&m) = self.line.notes.get(i) else {
                    return true;
                };
                self.end_follow();
                self.study.reveal = false;
                self.study.selected = Some(i);
                self.idx[6] = self
                    .line
                    .pages()
                    .partition_point(|&j| j <= i)
                    .saturating_sub(1);
                self.listen(vec![m], false);
            }
            "isolate" | "full_bar" if self.page == 1 => {
                let k = self.p["skills"][&self.idx[1].to_string()]["trouble"]
                    .n()
                    .saturating_sub(1)
                    .max(0) as usize;
                let i = self
                    .study
                    .trouble
                    .or(self.study.selected)
                    .unwrap_or(k)
                    .min(self.line.notes.len() - 1);
                let full = id == "full_bar";
                let (lo, end) = fragment(&self.line, i, full);
                self.study.panel = false;
                self.end_follow();
                self.study.selected = Some(i);
                self.idx[6] = self
                    .line
                    .pages()
                    .partition_point(|&j| j <= i)
                    .saturating_sub(1);
                self.study.context = (!full).then_some((lo, end));
                let mut l = Line::new(self.line.notes[lo..end].to_vec());
                l.dur = self.line.dur[lo..end].to_vec();
                let mut m = self.mixer(l.len());
                m.line(&l, 0.);
                m.clicks(l.len().ceil() as usize, self.line.meter as usize, false);
                self.start(("fragment", 0), m.finish(), 0., false);
                self.say(if full {
                    "Escucha el compás completo."
                } else {
                    "Escucha el pulso y sus vecinos. Después toca «Compás entero»."
                });
            }
            "fret_challenge" => {
                let strings = open(self.strings());
                let src = strings[1 + pick(strings.len() - 1)];
                let m = src + self.idx[17] as i32 + pick(8) as i32;
                self.study.fret_target = Some((src, m));
                self.listen(vec![m], false);
            }
            "find_pitch" if self.study.fret_target.is_some() => {
                let (src, m) = self.study.fret_target.unwrap();
                let s = z / 100;
                let sounded = s + z % 100;
                self.listen(vec![sounded], false);
                if m == sounded && s != src {
                    self.celebrate(
                        "¡Misma altura!",
                        format!(
                            "{} / {} y {} / {}",
                            note(src, self.abc()),
                            m - src,
                            note(s, self.abc()),
                            m - s
                        ),
                    );
                    self.study.fret_target = None;
                } else if m == sounded {
                    self.say("Prueba en otra cuerda. Busca cinco trastes más en la cuerda grave contigua.")
                } else if (m - sounded) % 12 == 0 {
                    self.say("Mismo nombre, otra octava. Conserva también la altura.")
                } else {
                    self.say("En la cuerda inferior suma cinco trastes.")
                }
            }
            "modes" => {
                let notes = if z == 0 {
                    [38, 40, 41, 43, 45, 47, 48, 50]
                } else {
                    [38, 39, 41, 43, 45, 46, 48, 50]
                };
                let mut m = self.mixer(8.);
                m.add(0., 8., 38, 5, 0.33);
                for (j, p) in notes.into_iter().enumerate() {
                    m.add(j as f32, 0.91, p + 12, 0, 0.55)
                }
                self.start(("modes", z), m.finish(), 0., false);
                self.say(if z == 0 {
                    "Re dórico · escucha Mi y Si sobre el pedal de Re."
                } else {
                    "Re frigio · Mi♭ y Si♭ bajan un semitono."
                });
            }
            "voices" => {
                self.study.practice_voice = z as usize;
                if self.playing("voices") && self.play.as_ref().unwrap().action.1 == z {
                    self.stop()
                } else {
                    self.start_combo(Some(z as usize))
                }
            }
            "trio_mode" => {
                self.study.band_training = false;
                self.study.band_closed = false;
                self.combo.mine = z == 1;
                self.apply_combo();
            }
            "trio_tone" => {
                match z {
                    0 => self.combo.sax = !self.combo.sax,
                    1 => self.combo.colors = !self.combo.colors,
                    _ => self.combo.dry = !self.combo.dry,
                }
                self.apply_combo();
            }
            "fade_band" => {
                if self.chart().is_empty() {
                    self.say("Añade primero un acorde.");
                    return true;
                }
                self.study.band_training = true;
                self.study.band_closed = false;
                self.combo.mine = false;
                if !self.playing("band") {
                    self.start_combo(None)
                } else {
                    self.apply_combo();
                }
            }
            "close_band" if self.playing("band") => {
                let b = self.beat();
                let n = self.chart().len() as f32 * 4.;
                let played = self
                    .play
                    .as_ref()
                    .map(|p| match &p.out {
                        crate::audio::Output::Band(x) => x.beats(),
                        _ => 0.,
                    })
                    .unwrap_or(0.);
                self.study.band_closed = close_on_one(b, n, played, self.bpm());
                if self.study.band_closed {
                    self.stop();
                    self.celebrate("¡Cierre a tiempo!", "Ya puedes cambiar de tono.");
                } else {
                    self.say("Marca el primer pulso al volver al inicio de la vuelta.")
                }
            }
            "key" | "fifth" if self.page == 8 && self.study.band_training => {
                if self.study.band_closed {
                    self.study.band_training = false;
                    self.study.band_closed = false;
                    return false;
                }
                self.say("Marca el cierre a tiempo o sal del reto.");
            }
            "end_band" => {
                self.study.band_training = false;
                self.stop();
            }
            _ => return false,
        }
        true
    }
}

fn close_on_one(beat: f32, length: f32, played: f32, bpm: i32) -> bool {
    let tolerance = (bpm as f32 * 0.15 / 60.).min(0.45);
    length >= 4.
        && played >= length - tolerance
        && beat >= 0.
        && ((length - beat).abs() <= tolerance || beat <= tolerance)
}
#[test]
fn closure_unlocks_after_a_full_turn() {
    assert!(!close_on_one(0., 16., 0., 60));
    assert!(!close_on_one(15.5, 16., 15.5, 60));
    assert!(close_on_one(0.04, 16., 16.04, 60));
    assert!(close_on_one(15.95, 16., 15.95, 60));
    let mut a = App::new(crate::data::fresh());
    a.readonly = true;
    a.go(8);
    a.act(("fade_band", 0));
    assert_eq!(a.mix[0], 64); // El reto atenúa sin modificar el nivel del usuario.
    a.act(("key", 1));
    assert_eq!(a.f, 0);
    a.study.band_closed = true;
    a.act(("key", 1));
    assert_eq!(a.f, 1);
}
