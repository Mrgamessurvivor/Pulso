//! In-app milestones and one small next step for each lesson.
//! Listening, playing the exercise and passing its quiz are different milestones.
use crate::{
    app::App,
    draw::*,
    games::{NAMES, SUGGEST},
    music::note,
};
use std::time::Instant;

#[derive(Default)]
pub struct PitchLatch {
    last: Option<i32>,
    candidate: Option<i32>,
    stable: u8,
    pub heard: Option<i32>,
}
impl PitchLatch {
    // Stable silence re-arms the same note. A sustained note can only score once.
    pub fn sense(&mut self, pitch: Option<i32>) -> Option<i32> {
        if pitch != self.candidate {
            self.candidate = pitch;
            self.stable = 1;
        } else {
            self.stable = self.stable.saturating_add(1)
        }
        if self.stable < 2 {
            return None;
        }
        self.heard = pitch;
        if self.last == pitch {
            return None;
        }
        self.last = pitch;
        pitch
    }
}
struct Award {
    title: String,
    detail: String,
    at: Instant,
    duration: u64,
}
pub struct Follow {
    pub index: usize,
    pub(crate) poll: Instant,
    latch: PitchLatch,
    error: Option<i32>,
}
#[derive(Default)]
pub struct Coach {
    award: Option<Award>,
    pub follow: Option<Follow>,
}
impl App {
    pub fn celebrate(&mut self, title: &str, detail: impl Into<String>) {
        self.coach.award = Some(Award {
            title: title.into(),
            detail: detail.into(),
            at: Instant::now(),
            duration: 3300,
        });
    }
    pub fn take_feedback(&mut self, slot: usize, correct: usize, total: usize, detected: usize) {
        let name = if slot == 0 { "A" } else { "B" };
        if total > 0 && correct == total && detected == total {
            self.celebrate(
                "¡Lo lograste!",
                format!("Toma {name}  ·  {correct} de {total} notas correctas"),
            );
        } else if detected > 0 {
            self.celebrate(
                "Toma terminada",
                format!("Toma {name}  ·  {correct} de {total} notas correctas"),
            );
        } else {
            self.coach.clear();
        }
    }
    pub fn note_win(&mut self, m: i32) {
        self.celebrate(
            "¡Bien tocado!",
            format!("{}  ·  Nota reconocida por HX", note(m, self.abc())),
        );
        self.coach.award.as_mut().unwrap().duration = 1250;
    }
    pub fn reward_ui(&self, d: &mut Canvas, available: i32) -> bool {
        let Some(w) = &self.coach.award else {
            return false;
        };
        let width = (available - 12).clamp(80, 365);
        let p = if self.p["reduce"].yes() {
            1.
        } else {
            ease(w.at.elapsed().as_secs_f32() * 5.)
        };
        let y = -29 + (7. * (1. - p)) as i32;
        d.rect(0, y, width, 58, 14, 0x263322);
        let icon = if width >= 241 { 52 } else { 10 };
        if icon > 10 {
            d.dot(26, y + 29, 32, 32, GREEN);
            d.line(18, y + 29, 24, y + 35, 3., INK);
            d.line(24, y + 35, 35, y + 22, 3., INK);
        }
        d.label(icon, y + 4, width - icon - 6, 25, &w.title, 17, GREEN, 700);
        d.label(icon, y + 28, width - icon - 6, 24, &w.detail, 14, FG, 500);
        true
    }
    pub fn end_follow(&mut self) {
        if self.coach.follow.take().is_some() {
            self.monitor.analyze(false);
        }
    }
    fn route_step(&self) -> i32 {
        self.p["coach"]["steps"][&self.idx[1].to_string()]
            .n()
            .clamp(0, 2)
    }
    pub fn route_progress(&mut self, step: i32) {
        if self.page != 1 {
            return;
        }
        self.p["coach"]["introduced"] = true.into();
        if self.route_step() < step {
            self.p["coach"]["steps"][&self.idx[1].to_string()] = step.into();
        }
    }
    pub fn heard_example(&mut self) {
        if self.page == 1 && self.quiz.is_none() && self.game.is_none() && self.route_step() == 0 {
            self.route_progress(1);
            self.celebrate("¡Primera escucha!", "Ahora intenta tocar el ejemplo.");
            self.persist();
        }
    }
    pub fn coach_action(&mut self, id: &str) -> bool {
        if self.page != 1 || self.game.is_some() || self.quiz.is_some() {
            return false;
        }
        match id {
            "coach_hx" => {
                if self.coach.follow.is_some() {
                    self.end_follow();
                    return true;
                }
                if !self.monitor.ready {
                    self.say("Activa «Oír bajo». Cuando diga «En vivo», elige «Opciones» y «Seguir con HX».");
                    return true;
                }
                if let Some(i) = self.line.notes.iter().position(|&m| m > 0) {
                    self.stop();
                    self.msg.clear();
                    self.monitor.analyze(true);
                    let i = self
                        .study
                        .resume
                        .take()
                        .or(self.study.cut.map(|c| c.0))
                        .filter(|j| self.line.notes.get(*j).is_some_and(|m| *m > 0))
                        .unwrap_or(i);
                    self.coach.follow = Some(Follow {
                        index: i,
                        poll: Instant::now(),
                        latch: PitchLatch::default(),
                        error: None,
                    });
                }
            }
            "coach_intro" => {
                self.p["coach"]["introduced"] = true.into();
                self.persist();
                if !self.playing("line") {
                    self.end_follow();
                    self.play(("line", 0));
                }
            }
            "coach_play" if self.idx[1] < 4 => {
                let k = SUGGEST[self.idx[1]];
                self.end_follow();
                self.act(("g_hub", 0));
                self.act(("g_play", k as i32));
            }
            "coach_practiced" => {
                self.practice_credit("Práctica manual");
                self.celebrate("¡Práctica hecha!", "Ahora prueba el quiz de lección.");
                self.persist();
            }
            _ => return false,
        }
        true
    }
    pub fn coach_tick(&mut self) -> bool {
        let mut dirty = false;
        if let Some(w) = &self.coach.award {
            let t = w.at.elapsed().as_millis() as u64;
            if t >= w.duration {
                self.coach.award = None;
                dirty = true;
            } else if t < 250 {
                dirty = true;
            }
        }
        if self.coach.follow.is_some() {
            if !self.monitor.ready || self.page != 1 || self.quiz.is_some() || self.game.is_some() {
                if !self.monitor.ready {
                    self.study.resume = self.coach.follow.as_ref().map(|f| f.index);
                    self.say("Guía en pausa. Reconecta la HX y pulsa Seguir para retomar la nota.");
                }
                self.end_follow();
                return true;
            }
            let f = self.coach.follow.as_mut().unwrap();
            if f.poll.elapsed().as_millis() >= 55 {
                f.poll = Instant::now();
                if self.monitor.onset(&mut self.study.attack) {
                    f.latch = PitchLatch::default();
                }
                let m = self.monitor.game_pitch();
                self.study.doubt = m.is_none() && self.monitor.signal;
                dirty |= self.study.doubt;
                dirty |= self.follow_input(m);
            }
        }
        dirty
    }
    fn follow_input(&mut self, input: Option<i32>) -> bool {
        let Some(f) = self.coach.follow.as_mut() else {
            return false;
        };
        let Some(m) = f.latch.sense(input) else {
            return false;
        };
        if self.line.notes.get(f.index) != Some(&m) {
            f.error = Some(m);
            self.study.trouble = Some(f.index);
            if let Some(c) = &mut self.study.cut {
                c.1 = 0;
            }
            self.coach.award = None;
            return true;
        }
        self.study.reveal = false;
        if let Some((start, passes)) = &mut self.study.cut {
            if f.index > *start {
                *passes += 1;
                if *passes == 3 {
                    self.study.cut = None;
                    self.study.help = 2;
                    self.end_follow();
                    self.celebrate(
                        "¡Tres cambios limpios!",
                        "Graba la frase completa al mismo tempo para comprobar el pulso.",
                    );
                } else {
                    f.index = *start;
                    f.error = None;
                    self.note_win(m);
                }
                return true;
            }
        }
        if let Some(j) = (f.index + 1..self.line.notes.len()).find(|&i| self.line.notes[i] > 0) {
            f.index = j;
            f.error = None;
            self.note_win(m);
        } else {
            self.end_follow();
            self.practice_credit("Guía HX");
            self.celebrate("¡Lo lograste!", "HX reconoció todas las notas en orden.");
            self.persist();
        }
        true
    }
    pub fn lesson_coach(&self, d: &mut Canvas, tip: &str) {
        let i = self.idx[1];
        let compact =
            self.p["coach"]["hidden"][&i.to_string()].yes() && self.coach.follow.is_none();
        if compact {
            d.rect(257, 684, 985, 1, 0, EDGE);
            d.label(259, 702, 450, 45, "Practica a tu ritmo", 18, DIM, 600);
            d.action(
                1010,
                702,
                232,
                45,
                '\u{e82d}',
                "Recuperar guía",
                ("coach_toggle", 0),
                FG,
            );
            return;
        }
        let done = self.p["done"].arr().contains(&i.into());
        let first = !self.p["coach"]["introduced"].yes() && !done;
        let step = self.route_step();
        let mut advice = tip.to_string();
        let (title, cta, action) = if let Some(f) = &self.coach.follow {
            let m = self.line.notes[f.index];
            let number = self.line.notes[..=f.index]
                .iter()
                .filter(|&&v| v > 0)
                .count();
            let total = self.line.notes.iter().filter(|&&v| v > 0).count();
            advice = if let Some(v) = f.error {
                format!(
                    "Sonó {}{}. Busca {}{} en {}. {}",
                    note(v, self.abc()),
                    v / 12 - 1,
                    self.line.display(f.index, self.abc()),
                    m / 12 - 1,
                    self.line.finger(f.index, self.strings(), self.abc()),
                    if (v - m) % 12 != 0 {
                        "Apaga las otras cuerdas."
                    } else if v > m {
                        "Busca una octava más grave."
                    } else {
                        "Busca una octava más aguda."
                    }
                )
            } else if self.study.doubt {
                "Señal dudosa. Deja sonar una sola cuerda. No cuenta como error.".into()
            } else if let Some((_, n)) = self.study.cut {
                format!("Cambio aislado   ·   {n} de 3. Repite las dos notas sin equivocarte.")
            } else {
                "Toca una nota a la vez y apágala antes de la siguiente. Practicamos las notas en orden, a tu ritmo.".into()
            };
            (
                format!(
                    "HX   ·   Nota {number} de {total}     Toca {} en {}",
                    note(m, self.abc()),
                    self.line.finger(f.index, self.strings(), self.abc())
                ),
                "Terminar escucha",
                ("coach_hx", 0),
            )
        } else if done {
            let all = self.p["done"].count() == 24;
            let next = (0..24usize)
                .map(|j| (i + 1 + j) % 24)
                .find(|k| !self.p["done"].arr().contains(&(*k).into()))
                .unwrap_or(i);
            (
                if all {
                    "¡Teoría completa! Revisa tus prácticas en Taller.".into()
                } else {
                    format!("¡Quiz superado!    Sigue con {}", self.c.route[next][1])
                },
                if all {
                    "Repetir quiz"
                } else {
                    "Siguiente lección"
                },
                if all {
                    ("begin", 1)
                } else {
                    ("lesson", next as i32 - i as i32)
                },
            )
        } else if first {
            advice=if i<4 {
                "Pulsa «Escuchar ejemplo» y sigue la nota verde. En «Opciones» encontrarás los juegos y el quiz. Acierta las dos preguntas para avanzar."
            }else{
                "Pulsa «Escuchar ejemplo» y sigue la nota verde. Después toca con entrada. Para avanzar, abre «Opciones» y acierta las dos preguntas del quiz."
            }.into();
            (
                "Paso 1 de 3    ·    Sigue la nota verde".into(),
                "Escuchar ejemplo",
                ("coach_intro", 0),
            )
        } else if step == 0 {
            (
                "1 de 3    ·    Escucha y sigue la nota verde".into(),
                "Escuchar ejemplo",
                ("line", 0),
            )
        } else if step == 1 && i < 4 {
            (
                format!(
                    "2 de 3    ·    Practica con «{}» o toca con la HX",
                    NAMES[SUGGEST[i]]
                ),
                "Jugar ahora",
                ("coach_play", 0),
            )
        } else if step == 1 {
            (
                "2 de 3    ·    Toca con la entrada o sigue nota a nota con HX".into(),
                "Ya lo practiqué",
                ("coach_practiced", 0),
            )
        } else {
            (
                "3 de 3    ·    Acierta las dos preguntas para avanzar".into(),
                "Hacer el quiz",
                ("begin", 1),
            )
        };
        let follow = self.coach.follow.is_some();
        d.rect(
            257,
            666,
            985,
            118,
            16,
            if follow { 0x1b3036 } else { PANEL },
        );
        d.rect(257, 685, 4, 80, 2, if follow { ICE } else { LILAC });
        d.label(
            280,
            675,
            717,
            30,
            &title,
            18,
            if follow { ICE } else { LILAC },
            700,
        );
        d.para(280, 712, 702, 65, advice, 16, FG);
        // The first step already has a play button in the transport.
        if follow {
            d.btn(1001, 680, 222, 42, "Detener guía", action, SUB);
            d.center(1001, 730, 222, 39, "Solo altura y orden", 16, ICE);
        } else {
            let next = done || (!first && step > 0);
            if next {
                d.btn(1001, 679, 222, 42, cta, action, SUB);
            }
            d.action(
                1001,
                if next { 728 } else { 704 },
                222,
                41,
                '\u{e711}',
                "Ocultar guía",
                ("coach_toggle", 0),
                DIM,
            );
        }
    }
}

impl Coach {
    pub fn announcement(&self) -> Option<String> {
        self.award
            .as_ref()
            .map(|w| format!("{} {}", w.title, w.detail))
    }
    pub fn has_award(&self) -> bool {
        self.award.is_some()
    }
    pub fn clear(&mut self) {
        self.award = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> App {
        let mut a = App::new(crate::data::fresh());
        a.readonly = true;
        a.go(1);
        a.monitor.ready = true;
        a
    }
    #[test]
    fn follow_all_lessons_and_tunings() {
        for n in 4..=6 {
            let mut a = setup();
            a.p["strings"] = n.into();
            for i in 0..24 {
                a.idx[1] = i;
                a.refresh_line();
                a.act(("coach_hx", 0));
                assert!(a.coach.follow.is_some());
                for m in a.line.notes.clone().into_iter().filter(|&v| v > 0) {
                    for v in [None, None, Some(m), Some(m)] {
                        a.follow_input(v);
                    }
                }
                assert!(a.coach.follow.is_none());
                assert!(a.coach.has_award());
                assert_eq!(a.route_step(), 2);
                assert_eq!(a.p["done"].count(), 0);
            }
        }
    }
    #[test]
    fn recorded_takes_only_celebrate_a_full_match() {
        let mut a = setup();
        a.take_feedback(0, 6, 6, 6);
        assert_eq!(a.coach.award.as_ref().unwrap().title, "¡Lo lograste!");
        a.take_feedback(1, 5, 6, 5);
        assert_eq!(a.coach.award.as_ref().unwrap().title, "Toma terminada");
        a.take_feedback(0, 0, 6, 0);
        assert!(!a.coach.has_award());
    }
    #[test]
    fn mismatch_hold_rest_and_quiz() {
        let mut a = setup();
        a.idx[1] = 2;
        a.refresh_line();
        a.act(("coach_hx", 0));
        for _ in 0..3 {
            a.follow_input(Some(45));
        }
        assert_eq!(a.coach.follow.as_ref().unwrap().index, 0);
        assert!(!a.coach.has_award());
        for _ in 0..8 {
            a.follow_input(Some(33));
        }
        assert_eq!(a.coach.follow.as_ref().unwrap().index, 1);
        a.act(("begin", 1));
        assert!(a.coach.follow.is_none());
        for _ in 0..2 {
            a.answer(a.quiz.as_ref().unwrap().q.right as i32);
            a.advance();
        }
        assert!(a.coach.has_award());
        assert_eq!(a.p["done"].count(), 1);
        assert!(a.route_step() < 2);
        assert!(a.p["skills"]["2"]["played"].s().is_empty());
        a.coach.award.as_mut().unwrap().at -= std::time::Duration::from_secs(4);
        assert!(a.coach_tick());
        assert!(!a.coach.has_award());
    }
}
