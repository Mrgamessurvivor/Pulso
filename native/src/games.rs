//! Short, independent practice rounds inside Primer contacto.
//! MIDI numbers are sounding bass pitches, as in music::open.
use crate::{
    app::{median, App},
    audio::Mixer,
    data::{date, V},
    draw::Act,
    music::{note, open, pick, BASE},
};
use std::time::Instant;

pub const FLY: usize = 0;
pub const MAP: usize = 1;
pub const ECHO: usize = 2;
pub const PAIRS: usize = 3;
pub const TIME: usize = 4;
pub const HUB: usize = 5;
pub const NAMES: [&str; 5] = [
    "Notas al vuelo",
    "Caza el traste",
    "Eco de cuerdas",
    "Parejas de Fa",
    "Clava el pulso",
];
pub const SUGGEST: [usize; 4] = [FLY, MAP, TIME, PAIRS];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Ask,
    Demo,
    Good,
    Miss,
    Done,
    Paused,
}
use Stage::*;

pub struct Game {
    pub kind: usize,
    pub blind: bool,
    pub zone: i32,
    pub extra: usize,
    pub double: [bool; 12],
    pub mistakes: Vec<(i32, i32)>,
    pub attack: u32,
    pub fast: bool,
    pub stage: Stage,
    paused_feedback: Option<Stage>,
    pub tuning: Vec<i32>,
    pub targets: Vec<i32>,
    pub round: usize,
    pub total: usize,
    pub correct: usize,
    pub tries: usize,
    pub streak: usize,
    pub best: usize,
    pub points: usize,
    pub record: bool,
    pub errors: Vec<i32>,
    pub times: Vec<u64>,
    pub clock: Instant,
    pub hint: bool,
    pub missed: bool,
    pub chosen: Option<i32>,
    pub keys: Vec<i32>,
    pub first: Option<usize>,
    pub second: Option<usize>,
    pub solved: Vec<bool>,
    pub cursor: usize,
    pub lit: Option<usize>,
    pub last_pad: Option<(i32, Instant)>,
    pub taps: [Option<i32>; 12],
    pub beat: f32,
    pub bpm: i32,
    pub hx: bool,
    pub latch: crate::coach::PitchLatch,
    pub audio_hits: usize,
    poll: Instant,
}

fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, pick(i + 1))
    }
}
pub fn slot(strings: usize, fast: bool, kind: usize) -> String {
    format!("{strings}-{}-{kind}", fast as u8)
}
pub fn game_id(n: usize, fast: bool, kind: usize, zone: i32, blind: bool) -> String {
    let base = slot(n, fast, kind);
    if kind == MAP && zone != 0 {
        format!("{base}-z{zone}")
    } else if kind == ECHO && blind {
        format!("{base}-ear")
    } else {
        base
    }
}
impl Game {
    pub fn new(kind: usize, n: i32, fast: bool, bpm: i32) -> Self {
        let tuning = open(n);
        let mut targets = vec![];
        let mut keys = vec![];
        let total = match kind {
            FLY | MAP => {
                let mut pool = tuning.clone();
                if kind == MAP {
                    pool = tuning
                        .iter()
                        .flat_map(|&m| m..=m + 4)
                        .filter(|m| fast || BASE.contains(&(m % 12)))
                        .collect();
                }
                let rounds = if fast { 12 } else { 10 };
                if !fast {
                    targets.extend(if kind == FLY { [33, 38] } else { [36, 35] });
                }
                while targets.len() < rounds {
                    shuffle(&mut pool);
                    for &m in &pool {
                        if targets.last() != Some(&m)
                            && !(!fast && targets.len() < pool.len() && targets.contains(&m))
                        {
                            targets.push(m);
                            if targets.len() == rounds {
                                break;
                            }
                        }
                    }
                }
                rounds
            }
            ECHO => {
                let mut a = tuning.clone();
                if !fast {
                    a.retain(|m| [28, 33, 38, 43].contains(m));
                }
                targets.push(if fast { a[pick(a.len())] } else { 33 });
                targets.push(if fast { different(&a, targets[0]) } else { 38 });
                if fast {
                    6
                } else {
                    5
                }
            }
            PAIRS => {
                keys = tuning.clone();
                shuffle(&mut keys);
                let mut back = tuning.clone();
                shuffle(&mut back);
                keys.extend(back);
                n as usize
            }
            TIME => 12,
            _ => 0,
        };
        let now = Instant::now();
        Self {
            kind,
            fast,
            stage: Ask,
            blind: false,
            zone: 0,
            extra: 0,
            double: [false; 12],
            mistakes: vec![],
            attack: 0,
            paused_feedback: None,
            solved: vec![false; keys.len()],
            keys,
            tuning,
            targets,
            total,
            round: 0,
            correct: 0,
            tries: 0,
            streak: 0,
            best: 0,
            points: 0,
            record: false,
            errors: Vec::new(),
            times: Vec::new(),
            clock: now,
            hint: false,
            missed: false,
            chosen: None,
            first: None,
            second: None,
            cursor: 0,
            lit: None,
            last_pad: None,
            taps: [None; 12],
            beat: -4.,
            bpm: bpm.clamp(40, 160),
            hx: false,
            latch: Default::default(),
            audio_hits: 0,
            poll: now,
        }
    }
    pub fn target(&self) -> i32 {
        let i = if self.kind == ECHO {
            self.cursor
        } else {
            self.round
        };
        self.targets
            .get(i)
            .copied()
            .or_else(|| self.targets.last().copied())
            .unwrap_or(0)
    }
    pub fn position(&self, m: i32) -> (usize, i32) {
        let i = self
            .tuning
            .iter()
            .rposition(|&s| s + self.zone <= m)
            .unwrap_or(0);
        (i, m - self.tuning[i])
    }
    pub fn where_is(&self, m: i32, abc: bool) -> String {
        let (i, f) = self.position(m);
        let s = note(self.tuning[i], abc);
        if f == 0 {
            format!("{s} al aire · cuerda {}", self.tuning.len() - i)
        } else {
            format!("{} · cuerda {s}, traste {f}", note(m, abc))
        }
    }
    pub fn elapsed(&self) -> u64 {
        self.clock.elapsed().as_millis() as u64
    }
    pub fn limit(&self) -> u64 {
        if !self.fast || self.hint || self.missed {
            return 0;
        }
        match self.kind {
            FLY => 4800 - self.round.min(11) as u64 * 225,
            MAP => 7500 - self.round.min(11) as u64 * 250,
            _ => 0,
        }
    }
    pub fn index(&self) -> String {
        game_id(
            self.tuning.len(),
            self.fast,
            self.kind,
            self.zone,
            self.blind,
        )
    }
    pub fn set(&mut self, stage: Stage) {
        self.stage = stage;
        self.clock = Instant::now();
    }
    fn add_win(&mut self, clean: bool) {
        self.round += 1;
        if clean {
            self.correct += 1;
            self.streak += 1;
            self.best = self.best.max(self.streak);
            self.points += 100 + 10 * self.streak.min(5);
        } else {
            self.points += 30;
            self.streak = 0;
        }
        self.set(Good);
    }
    fn remember(&mut self, m: i32) {
        self.streak = 0;
        if !self.errors.contains(&m) {
            self.errors.push(m)
        }
        // Revisit a missed pitch after two intervening questions.
        if !self.missed && matches!(self.kind, FLY | MAP) && self.round + 3 < self.total {
            let j = self.round + 3;
            if let Some(k) = (j..self.total).find(|&k| self.targets[k] == m) {
                self.targets.swap(j, k);
            } else if self.targets[j - 1] != m && self.targets.get(j + 1) != Some(&m) {
                if self.total < 18 {
                    self.targets.insert(j, m);
                    self.total += 1;
                }
            }
        }
        self.missed = true;
    }
    fn answer(&mut self, m: i32) {
        if self.stage != Ask || !matches!(self.kind, FLY | MAP | ECHO) {
            return;
        }
        let t = self.target();
        self.chosen = Some(m);
        self.tries += 1;
        if t != m {
            if m > 0 && !self.mistakes.contains(&(t, m)) {
                self.mistakes.push((t, m))
            }
            self.remember(t);
            self.set(Miss);
            return;
        }
        if self.kind == ECHO {
            self.last_pad = Some((m, Instant::now()));
            self.cursor += 1;
            if self.cursor < self.targets.len() {
                return;
            }
        } else if !self.missed && !self.hint {
            self.times.push(self.elapsed().max(1));
        }
        self.add_win(!self.missed && !self.hint)
    }
    fn flip(&mut self, i: usize) -> Option<i32> {
        if self.stage != Ask || self.kind != PAIRS || i >= self.keys.len() || self.solved[i] {
            return None;
        }
        let n = self.tuning.len();
        let m = self.keys[i];
        match self.first {
            Some(a) if a == i => {
                self.first = None;
                return None;
            }
            Some(a) if (a < n) != (i < n) => {
                self.second = Some(i);
                self.tries += 1;
                if self.keys[a] == m {
                    self.solved[a] = true;
                    self.solved[i] = true;
                    self.add_win(!self.missed);
                } else {
                    self.remember(self.keys[a]);
                    self.set(Miss);
                }
            }
            Some(_) => return None,
            None => self.first = Some(i),
        }
        Some(m)
    }
    fn tap(&mut self, b: f32) {
        if self.kind != TIME || self.stage != Ask || b < -0.45 || b >= 11.5 {
            return;
        }
        let i = b.round().clamp(0., 11.) as usize;
        if self.taps[i].is_some() {
            self.extra += 1;
            self.double[i] = true;
            self.streak = 0;
            return;
        }
        let offset = ((b - i as f32) * 60000. / self.bpm as f32).round() as i32;
        self.taps[i] = Some(offset);
        self.last_pad = Some((offset, Instant::now()));
    }
    pub fn tolerance(&self) -> i32 {
        if self.fast {
            85
        } else {
            150
        }
    }
    fn score_time(&mut self) {
        for (i, val) in self.taps.into_iter().enumerate() {
            if let Some(ms) = val {
                self.tries += 1;
                self.times.push(ms.unsigned_abs() as u64);
                if !self.double[i] && ms.abs() <= self.tolerance() {
                    self.streak += 1;
                    self.best = self.best.max(self.streak);
                    self.correct += 1;
                    self.points += 100 + 10 * self.streak.min(5);
                    continue;
                }
            }
            self.streak = 0;
        }
        self.round = self.total;
    }
    fn hx_input(&mut self, pitch: Option<i32>, a: &mut App) -> bool {
        let before = self.latch.heard;
        if let Some(p) = self.latch.sense(pitch) {
            if self.stage == Ask
                && p >= self.tuning[0]
                && p <= *self.tuning.last().unwrap() + self.zone + 4
            {
                if p == self.target() {
                    self.audio_hits += 1;
                    a.note_win(p);
                } else {
                    a.coach.clear();
                }
                self.answer(p);
                return true;
            }
        }
        before != self.latch.heard
    }
    pub fn median(&self) -> u64 {
        median(&self.times)
    }
    fn finish(&mut self, a: &mut App) {
        if self.stage == Done {
            return;
        }
        self.set(Done);
        self.hx = false;
        a.monitor.analyze(false);
        a.stop();
        let key = self.index();
        let item = &mut a.p["firstGames"][&key];
        let prev = item["best"].n().max(0) as usize;
        self.record = self.points > prev;
        item["best"] = prev.max(self.points).into();
        item["played"] = item["played"].n().max(0).saturating_add(1).into();
        item["review"] = V::A(self.errors.iter().map(|&m| m.into()).collect());
        item["pairs"] = V::A(
            self.mistakes
                .iter()
                .take(30)
                .map(|&(x, y)| V::A(vec![x.into(), y.into()]))
                .collect(),
        );
        item["day"] = date().into();
        let mut v = V::default();
        v["metric"] = if self.kind == TIME {
            "beat"
        } else {
            "reaction"
        }
        .into();
        v["timed"] = self.times.len().into();
        v["extra"] = self.extra.into();
        v["score"] = self.correct.into();
        v["total"] = self.total.into();
        v["ms"] = (self.median() as usize).into();
        v["name"] = NAMES[self.kind].into();
        v["day"] = date().into();
        let history = a.p["sessions"].list();
        history.insert(0, v);
        history.truncate(500);
        let qualifies = self.total > 0 && self.correct * 4 >= self.total * 3 && self.extra == 0;
        if qualifies && SUGGEST.get(a.idx[1]) == Some(&self.kind) && self.kind != TIME {
            a.route_progress(1);
        }
        if !qualifies {
            a.celebrate(
                "Fin de la ronda",
                if self.kind == TIME {
                    format!(
                        "{} de 12 en pulso   ·   {} dobles. Busca 9 sin dobles.",
                        self.correct, self.extra
                    )
                } else {
                    "Revisa los errores antes de subir la velocidad.".into()
                },
            );
        } else if self.audio_hits > 0 {
            a.celebrate(
                "¡Lo lograste con tu bajo!",
                format!("Notas con HX   {}  ·  {} pts", self.audio_hits, self.points),
            );
        } else {
            a.celebrate(
                if self.correct == self.total {
                    "¡Ronda perfecta!"
                } else {
                    "¡Reto completado!"
                },
                format!("{}  ·  {} pts", NAMES[self.kind], self.points),
            );
        }
        a.persist();
    }
    fn fire(&mut self, a: &mut App) {
        self.chosen = None;
        self.first = None;
        self.second = None;
        self.last_pad = None;
        self.cursor = 0;
        self.lit = None;
        self.set(Ask);
        if self.kind == ECHO {
            self.set(Demo);
            let bpm = if self.fast { 112 } else { 76 };
            let mut mix = Mixer::new(
                bpm,
                self.targets.len() as f32 + 0.45,
                a.p["volume"].n(),
                [0; 3],
            );
            for (i, &m) in self.targets.iter().enumerate() {
                mix.add(i as f32 + 0.22, 0.71, m, 0, 0.68);
            }
            a.start(("g_echo", 0), mix.finish(), 0., false);
        }
        if self.kind == TIME {
            self.beat = -4.;
            let mut mix = Mixer::new(self.bpm, 16.5, a.p["volume"].n(), [0; 3]);
            for i in 0..16 {
                if self.fast && i >= 8 && i % 2 == 1 {
                    continue;
                }
                mix.add(i as f32, 0.28, if i % 4 == 0 { 91 } else { 84 }, 2, 0.48);
            }
            a.start(("g_beat", 0), mix.finish(), 0., false);
        }
    }
    fn advance(&mut self, a: &mut App) {
        if self.round >= self.total {
            self.finish(a);
            return;
        }
        if self.stage == Good {
            self.hint = false;
            self.missed = false;
            if self.kind == ECHO {
                let prev = *self.targets.last().unwrap();
                self.targets.push(different(&self.tuning, prev));
            }
        }
        self.fire(a);
    }
    fn logical_beat(&self, a: &App, now: bool) -> f32 {
        let tempo = if self.kind == TIME {
            self.bpm
        } else if self.fast {
            112
        } else {
            76
        };
        if let Some(p) = a
            .play
            .as_ref()
            .filter(|p| matches!(p.action.0, "g_echo" | "g_beat"))
        {
            let seconds = if now {
                p.out.seconds().unwrap_or(p.start.elapsed().as_secs_f32())
            } else {
                p.beat * 60. / p.bpm as f32
            };
            seconds * tempo as f32 / 60.
        } else {
            self.elapsed() as f32 * tempo as f32 / 60000.
        }
    }
    fn tick(&mut self, a: &mut App) -> bool {
        if self.kind == HUB || self.stage == Paused {
            return false;
        }
        if self.stage == Done {
            return self.elapsed() < 780 && !a.p["reduce"].yes();
        }
        let ms = self.elapsed();
        if self.hx && !a.monitor.ready {
            a.monitor.analyze(false);
            self.set(Paused);
            a.stop();
            a.say("HX desconectada. Reconecta y continúa o sigue con el teclado.");
            return true;
        }
        match self.stage {
            Good | Miss => {
                if self.stage == Miss && !self.fast && !a.p["autoMiss"].yes() {
                    return ms < 350;
                }
                if ms
                    >= if self.stage == Miss && self.fast && a.p["slowMiss"].yes() {
                        3500
                    } else if self.stage == Good {
                        720
                    } else if self.kind == PAIRS {
                        1300
                    } else {
                        1750
                    }
                {
                    self.advance(a);
                }
                true
            }
            Demo => {
                let pos = self.logical_beat(a, false) - 0.22;
                self.lit = (!self.blind
                    && pos >= 0.
                    && pos < self.targets.len() as f32
                    && pos.fract() < 0.8)
                    .then_some(pos.floor() as usize);
                if pos >= self.targets.len() as f32 {
                    self.lit = None;
                    self.set(Ask);
                }
                true
            }
            Ask if self.kind == TIME => {
                self.beat = self.logical_beat(a, false) - 4.;
                if self.beat >= 11.55 {
                    self.score_time();
                    self.finish(a);
                }
                true
            }
            Ask => {
                let limit = self.limit();
                if limit > 0 && ms >= limit {
                    self.answer(-1);
                    return true;
                }
                if self.hx && self.poll.elapsed().as_millis() >= 55 {
                    self.poll = Instant::now();
                    if a.monitor.onset(&mut self.attack) {
                        self.latch = Default::default();
                    }
                    if self.hx_input(a.monitor.game_pitch(), a) {
                        return true;
                    }
                }
                if self
                    .last_pad
                    .is_some_and(|(_, at)| at.elapsed().as_millis() >= 290)
                {
                    self.last_pad = None;
                    return true;
                }
                limit > 0 || ms < 540 || self.last_pad.is_some()
            }
            _ => false,
        }
    }
}
fn different(v: &[i32], last: i32) -> i32 {
    let i = pick(v.len() - 1);
    if v[i] == last {
        v[v.len() - 1]
    } else {
        v[i]
    }
}

impl App {
    pub fn game_tick(&mut self) -> bool {
        let Some(mut g) = self.game.take() else {
            return false;
        };
        let dirty = g.tick(self);
        self.game = Some(g);
        dirty
    }
    pub fn exit_games(&mut self) {
        if self.game.take().is_some() {
            self.monitor.analyze(false);
            self.stop();
        }
    }
    pub fn pause_game(&mut self) {
        if let Some(g) = self.game.as_mut() {
            if g.kind != HUB && !matches!(g.stage, Done | Paused) {
                g.paused_feedback = matches!(g.stage, Good | Miss).then_some(g.stage);
                g.set(Paused);
                self.stop();
                self.monitor.analyze(false);
            }
        }
    }
    pub fn game_key(&self, code: u16) -> Option<Act> {
        let g = self.game.as_ref()?;
        let n = match code {
            48..=57 => Some(code as i32 - 48),
            96..=105 => Some(code as i32 - 96),
            _ => None,
        };
        if code == 80 && g.kind != HUB {
            return Some(("g_pause", 0));
        }
        if g.stage == Done {
            return (code == 13 || code == 32).then_some(("g_play", g.kind as i32));
        }
        if g.stage == Paused {
            return (code == 13 || code == 32).then_some(("g_pause", 0));
        }
        if g.stage == Miss && matches!(code, 13 | 32) {
            return Some(("g_next", 0));
        }
        let count = g.tuning.len() as i32;
        match g.kind {
            HUB => n
                .filter(|&i| (1..=5).contains(&i))
                .map(|i| ("g_play", i - 1)),
            TIME => (code == 32).then_some(("g_tap", 0)),
            PAIRS => {
                let i = if (65..=70).contains(&code) {
                    let k = code as i32 - 65;
                    if k >= count {
                        return None;
                    }
                    count + k
                } else {
                    n.filter(|&x| x > 0 && x <= count)? - 1
                };
                Some(("g_flip", i))
            }
            _ if code == 32 => Some(("g_listen", 0)),
            _ if code == 72 => Some(("g_hint", 0)),
            MAP => n.filter(|&x| x <= 4 && (g.zone == 0 || x > 0)).map(|i| {
                let (s, _) = g.position(g.target());
                ("g_note", g.tuning[s] + g.zone + i)
            }),
            _ => n
                .filter(|&i| i > 0 && i <= count)
                .map(|i| ("g_note", g.tuning[(count - i) as usize])),
        }
    }
    pub fn game_action(&mut self, (id, value): Act) -> bool {
        if self.game.is_none() && id != "g_hub" {
            return false;
        }
        if !id.starts_with("g_") && !matches!(id, "back" | "line" | "metro" | "stop" | "tempo") {
            return false;
        }
        if id == "g_hub" && (self.page != 1 || self.idx[1] >= 4 || self.quiz.is_some()) {
            return true;
        }
        let n = self.strings();
        let mut g = self
            .game
            .take()
            .unwrap_or_else(|| Game::new(HUB, n, false, self.bpm()));
        match id {
            "g_exit" | "back" if id == "g_exit" || g.kind == HUB => {
                self.stop();
                self.monitor.analyze(false);
                self.msg.clear();
                return true;
            }
            "g_hub" | "back" => {
                self.stop();
                self.monitor.analyze(false);
                self.msg.clear();
                g = Game::new(HUB, n, g.fast, self.bpm());
            }
            "g_zone" => {
                self.p["gameZone"] = ((self.p["gameZone"].n().clamp(0, 8) + 4) % 12).into();
                self.persist();
            }
            "g_blind" => {
                self.p["blindEcho"] = (!self.p["blindEcho"].yes()).into();
                self.persist();
            }
            "g_wait" => {
                let k = if g.fast { "slowMiss" } else { "autoMiss" };
                self.p[k] = (!self.p[k].yes()).into();
                self.persist();
            }
            "g_full" if g.stage == Done && g.kind == TIME && self.idx[1] == 2 => {
                self.repeat = false;
                self.click = true;
                self.play(("line", 1));
                return true;
            }
            "g_mode" if g.kind == HUB => g.fast = value == 1,
            "g_play" | "g_review" if (0..HUB as i32).contains(&value) => {
                self.stop();
                self.monitor.analyze(false);
                self.msg.clear();
                self.coach.clear();
                let kind = value as usize;
                let fast = g.fast;
                let mut next = Game::new(kind, n, fast, self.bpm());
                next.blind = kind == ECHO && self.p["blindEcho"].yes();
                if kind == MAP {
                    next.zone = self.p["gameZone"].n().clamp(0, 8) / 4 * 4;
                    if next.zone != 0 {
                        let mut pool: Vec<i32> = next
                            .tuning
                            .iter()
                            .flat_map(|&s| s + next.zone + 1..=s + next.zone + 4)
                            .filter(|m| fast || BASE.contains(&(m % 12)))
                            .collect();
                        shuffle(&mut pool);
                        next.targets = pool.into_iter().cycle().take(next.total).collect();
                    }
                }
                if matches!(kind, MAP | FLY) {
                    let list = &self.p["firstGames"][&next.index()]["review"];
                    let mut retry: Vec<i32> = Vec::new();
                    for v in list.arr().iter().take(12) {
                        let m = v.n();
                        if next.tuning.iter().any(|&s| {
                            (kind == FLY && m == s)
                                || (kind == MAP
                                    && m >= s + next.zone + i32::from(next.zone > 0)
                                    && m <= s + next.zone + 4
                                    && (fast || BASE.contains(&(m % 12))))
                        }) && !retry.contains(&m)
                        {
                            retry.push(m)
                        }
                    }
                    if id == "g_review" && !retry.is_empty() {
                        next.total = (retry.len() * 2).clamp(4, 12);
                        let len = retry.len();
                        if len == 1 {
                            retry.push(
                                *next
                                    .targets
                                    .iter()
                                    .find(|&&m| m != retry[0])
                                    .unwrap_or(&retry[0]),
                            )
                        }
                        next.targets = retry.iter().copied().cycle().take(next.total).collect();
                    } else if let Some(&m) = retry.first() {
                        if let Some(i) = next.targets.iter().position(|&v| v == m) {
                            next.targets.swap(0, i)
                        } else {
                            next.targets.insert(0, m);
                            next.total += 1;
                        }
                    }
                }
                let item = &self.p["firstGames"][&next.index()];
                if (id == "g_review" || item["day"].s() < date().as_str())
                    && matches!(kind, MAP | FLY)
                {
                    if let Some(pair) = item["pairs"].arr().first() {
                        if let [a, b] = pair.arr() {
                            let ok = |m: i32| {
                                next.tuning.iter().any(|&s| {
                                    if kind == FLY {
                                        s == m
                                    } else {
                                        (s + next.zone + i32::from(next.zone > 0)
                                            ..=s + next.zone + 4)
                                            .contains(&m)
                                    }
                                })
                            };
                            if ok(a.n()) && ok(b.n()) && a != b {
                                if let Some(other) = next
                                    .targets
                                    .iter()
                                    .copied()
                                    .find(|m| *m != a.n() && *m != b.n())
                                {
                                    next.targets.splice(0..0, [a.n(), other, b.n()]);
                                } else {
                                    next.targets.splice(0..0, [a.n(), b.n()]);
                                }
                                next.total = next.targets.len();
                                self.say(format!(
                                    "Repaso   ·   Distingue {} de {}",
                                    note(a.n(), self.abc()),
                                    note(b.n(), self.abc())
                                ));
                            }
                        }
                    }
                }
                g = next;
                g.fire(self);
            }
            "g_quiz" if g.stage == Done => {
                self.begin(1);
                return true;
            }
            "g_pause" | "stop" | "metro" if g.kind != HUB => {
                if g.stage == Paused {
                    if g.kind == TIME {
                        g.extra = 0;
                        g.double = [false; 12];
                        g.taps = [None; 12]
                    }
                    if g.hx && self.monitor.ready {
                        self.monitor.analyze(true)
                    } else {
                        g.hx = false
                    }
                    if let Some(feedback) = g.paused_feedback.take() {
                        g.set(feedback);
                        g.advance(self);
                    } else {
                        g.fire(self);
                    }
                } else if matches!(g.stage, Demo | Ask) {
                    g.set(Paused);
                    self.stop();
                    self.monitor.analyze(false);
                }
            }
            "g_hx" if g.kind <= ECHO && matches!(g.stage, Ask | Demo) => {
                if self.monitor.ready {
                    g.hx = !g.hx;
                    self.monitor.analyze(g.hx);
                    g.latch = Default::default();
                } else {
                    self.say("Primero pulsa Oír bajo. Cuando se conecte, activa Responder con HX.");
                }
            }
            "g_tap" if g.kind == TIME && g.stage == Ask => {
                let b = g.logical_beat(self, true) - 4.;
                g.tap(b)
            }
            "g_flip" if g.kind == PAIRS => {
                if let Some(p) = g.flip(value as usize) {
                    self.listen(vec![p], false)
                }
            }
            "g_note" if g.stage == Ask && g.kind <= ECHO => {
                if g.tuning.iter().any(|&s| {
                    (g.kind != MAP && value == s)
                        || (g.kind == MAP
                            && (s + g.zone + i32::from(g.zone > 0)..=s + g.zone + 4)
                                .contains(&value))
                }) {
                    g.answer(value);
                    self.listen(vec![value], false);
                }
            }
            "g_hint" if g.stage == Ask && g.kind <= MAP => {
                g.hint = true;
                self.listen(vec![g.target()], false)
            }
            "line" | "g_listen" if g.stage == Ask && g.kind <= ECHO => {
                if g.kind == ECHO {
                    g.hint = true;
                    g.fire(self);
                } else {
                    self.listen(vec![g.target()], false)
                }
            }
            "g_next" if matches!(g.stage, Good | Miss) => g.advance(self),
            "tempo" if g.kind == HUB => {
                self.p["bpm"] = (self.bpm().clamp(40, 160) + value * 5)
                    .clamp(40, 160)
                    .into();
            }
            _ => {}
        }
        self.game = Some(g);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let mut a = App::new(crate::data::fresh());
        a.readonly = true;
        a.go(1);
        a
    }
    #[test]
    fn tuning_and_goals() {
        for n in 4..=6 {
            for fast in [false, true] {
                for _ in 0..30 {
                    let g = Game::new(FLY, n, fast, 80);
                    assert!(g.tuning.iter().all(|m| g.targets.contains(m)));
                    assert!(!g.targets.windows(2).any(|v| v[0] == v[1]));
                    let m = Game::new(MAP, n, fast, 80);
                    for &pitch in &m.targets {
                        assert!(fast || BASE.contains(&(pitch % 12)));
                        let (s, f) = m.position(pitch);
                        assert!((0..5).contains(&f) && m.tuning[s] + f == pitch);
                    }
                }
                let mut g = Game::new(PAIRS, n, fast, 80);
                for i in 0..n as usize {
                    let m = g.flip(i).unwrap();
                    let j = (n as usize..g.keys.len())
                        .find(|&j| g.keys[j] == m)
                        .unwrap();
                    assert!(g.flip((i + 1) % n as usize).is_none());
                    assert_eq!(g.flip(j), Some(m));
                    assert_eq!(g.stage, Good);
                    g.first = None;
                    g.second = None;
                    g.set(Ask);
                }
                assert!(g.solved.iter().all(|&s| s));
                assert_eq!(g.round, n as usize);
            }
        }
    }
    #[test]
    fn clock_and_retries() {
        let mut a = app();
        let mut g = Game::new(MAP, 6, true, 90);
        g.clock -= std::time::Duration::from_secs(9);
        g.tick(&mut a);
        assert_eq!(g.stage, Miss);
        let m = g.target();
        g.advance(&mut a);
        assert_eq!(g.limit(), 0);
        g.answer(m);
        assert_eq!((g.round, g.correct, g.points), (1, 0, 30));
        let mut t = Game::new(TIME, 4, false, 60);
        t.tap(-2.);
        for i in 0..12 {
            t.tap(i as f32 + 0.1);
            t.tap(i as f32 + 0.2);
        }
        t.score_time();
        assert_eq!((t.tries, t.correct, t.best, t.median()), (12, 0, 0, 100));
        let mut t = Game::new(TIME, 4, true, 60);
        t.tap(0.1);
        t.score_time();
        assert_eq!((t.tries, t.correct), (1, 0));
    }
    #[test]
    fn echo_by_instrument() {
        let mut a = app();
        let mut g = Game::new(ECHO, 6, false, 70);
        g.fire(&mut a);
        assert_eq!(g.stage, Demo);
        g.answer(33);
        assert_eq!(g.cursor, 0);
        g.set(Ask);
        for _ in 0..6 {
            g.hx_input(Some(33), &mut a);
        }
        assert!(a.coach.has_award());
        assert_eq!(g.cursor, 1);
        g.hx_input(Some(38), &mut a);
        g.hx_input(Some(38), &mut a);
        assert_eq!((g.stage, g.audio_hits), (Good, 2));
        g.advance(&mut a);
        assert_eq!(g.targets.len(), 3);
        assert_eq!(&g.targets[..2], [33, 38]);
    }
}
