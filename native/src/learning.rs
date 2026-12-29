//! Stable review IDs. Original course cards 0..48, academy 48..288,
//! written bass pitches 288..384, key signatures 384..399.
use crate::{
    app::{future, studyid, App, Round, DATES},
    data::{date, V},
    music::*,
};
const KEYS: usize = 384;
fn valid(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}
pub fn queue(p: &V, day: &str) -> Vec<usize> {
    let mut ids: Vec<_> = (0..KEYS + 15)
        .filter(|&i| {
            let c = &p["study"][&studyid(i)];
            let due = c["due"].s();
            !due.is_empty() && due <= day
        })
        .collect();
    ids.sort_by_key(|&i| {
        let v = &p["study"][&studyid(i)];
        (v["attempt"].s() == day, v["due"].s(), v["turn"].n(), i)
    });
    ids
}
pub fn schedule(p: &mut V, id: usize, success: bool, day: &str) {
    let turn = p["reviewTurn"].n().saturating_add(1);
    p["reviewTurn"] = turn.into();
    let v = &mut p["study"][&studyid(id)];
    if v["attempt"].s() > day && valid(v["attempt"].s()) {
        return;
    }
    v["turn"] = turn.into();
    v["attempt"] = day.into();
    if !success {
        v["rank"] = (-1).into();
        v["due"] = future(if (48..KEYS).contains(&id) { 1 } else { 0 }).into();
        v["failed"] = day.into();
        return;
    }
    if valid(v["due"].s()) && v["due"].s() > day {
        return;
    }
    if v["credit"].s() >= day || v["failed"].s() == day {
        v["due"] = future(1).into();
        return;
    }
    let rank = if !valid(v["due"].s()) {
        0
    } else {
        (v["rank"].n().clamp(-1, 4) + 1).min(4)
    };
    v["rank"] = rank.into();
    v["credit"] = day.into();
    v["due"] = future(DATES[rank as usize]).into();
    v["cycle"] = (v["cycle"].n().rem_euclid(4) + 1).into();
}
pub fn pace(p: &mut V, key: &str, today: &str, mixed: bool, good: bool) {
    if !mixed {
        return;
    }
    let v = &mut p["pace"][key];
    if v["day"].s() > today {
        return;
    }
    if !good {
        v["days"] = 0.into();
        v["day"] = today.into();
    } else if v["day"].s() != today {
        v["days"] = (v["days"].n().clamp(0, 1) + 1).into();
        v["day"] = today.into()
    }
}
fn reading(m: i32, n: i32, abc: bool) -> Q {
    let mut q = Q::new(
        "¿Qué nota lees en clave de Fa?",
        &note(m, abc),
        (0..12).map(|k| note(k, abc)).collect(),
        &format!("Busca {} en {}.", note(m, abc), position(m, n, abc)),
    );
    q.staff = Some(m);
    q
}
pub fn card(a: &App, id: usize) -> Q {
    let v = &a.p["study"][&studyid(id)];
    let cycle = v["cycle"].n().rem_euclid(4);
    let mut q = match id {
        0..48 => Q::lesson(&a.c, id),
        48..288 => {
            let row = &a.c.academy[id - 48];
            let line = Line::from(row[5], row[6]);
            let tones: Vec<_> = line.notes.into_iter().filter(|&m| m > 0).collect();
            let n = a.p["academyRuns"][&id.to_string()].n().max(0) as usize;
            if n > 0 && !tones.is_empty() {
                let index = (n - 1) % tones.len();
                let m = tones[index];
                let mut t = reading(m, a.strings(), a.abc());
                t.ask = format!(
                    "{} · Toca la nota {} del ejemplo y nómbrala",
                    row[1],
                    index + 1
                );
                t.why = format!("{} · {} {}", row[1], t.why, row[3]);
                t
            } else {
                Q::lesson(&a.c, id)
            }
        }
        288..384 => reading((id - 288) as i32, a.strings(), a.abc()),
        _ => {
            let f = (id - KEYS) as i32 - 7;
            let pitches = scale(f, &a.c.scales[0], false, a.abc());
            match cycle {
                0 => Q::speed(&a.c, 0, 5, f, 0, a.abc()),
                1 => Q::speed(&a.c, 2, 5, f, 0, a.abc()),
                2 => Q::speed(&a.c, 5, 5, f, 0, a.abc()),
                _ => {
                    let s = open(a.strings())[0];
                    let fret = (pitches[0].m - s).rem_euclid(12);
                    Q::new(
                        &format!(
                            "{} mayor · ¿En qué traste de {} está la tónica entre 0 y 11?",
                            pitches[0].label,
                            note(s, a.abc())
                        ),
                        &fret.to_string(),
                        (0..12).map(|i| i.to_string()).collect(),
                        &format!(
                            "{} + {} semitonos = {}.",
                            note(s, a.abc()),
                            fret,
                            pitches[0].label
                        ),
                    )
                }
            }
        }
    };
    q.source = id;
    q
}

fn event(p: &mut V, id: usize, skill: i32, out: i32, help: bool, elapsed: u64, day: &str) {
    let mut v = V::default();
    v["task"] = id.into();
    v["skill"] = skill.into();
    v["help"] = help.into();
    v["result"] = out.into();
    v["ms"] = (elapsed.min(600000) as usize).into();
    v["day"] = day.into();
    let log = p["attemptsV2"].list();
    log.push(v);
    if log.len() > 4000 {
        log.drain(..log.len() - 4000);
    }
    let n = &mut p["skillCounts"][&skill.to_string()][&out.to_string()];
    *n = n.n().saturating_add(1).into();
}
pub fn export_events(p: &V) -> String {
    let mut res = V::default();
    res["skills"] =
        "1 Ruta, 2 Academia, 4 Oído, 6 Lectura, 7 Partitura, 10–21 Ejercicios de Entrenar".into();
    res["resultCodes"] =
        "0 libre, 1 con ayuda, 2 error, 3 tiempo, 4 autoevaluación, 5 pista en partitura".into();
    for e in p["attemptsV2"].arr().iter().take(4000) {
        let mut v = V::default();
        for k in ["task", "skill", "result", "ms"] {
            v[k] = e[k].n().into()
        }
        v["help"] = e["help"].yes().into();
        if valid(e["day"].s()) {
            v["day"] = e["day"].s().into();
        }
        res["events"].list().push(v)
    }
    res.dump()
}
pub fn record(
    p: &mut V,
    r: &mut Round,
    k: i32,
    day: &str,
    kind: usize,
    abc: bool,
) -> Option<usize> {
    let ok = k == r.q.right as i32;
    let out = if k < 0 {
        3
    } else if !ok {
        2
    } else if r.assisted {
        1
    } else {
        0
    };
    let id = match r.kind {
        0 => KEYS + (7 + r.q.tone.unwrap_or(0)) as usize,
        6 => 288 + r.q.staff.unwrap_or(0) as usize,
        _ => r.q.source,
    };
    let skill = match id {
        48..288 => 2,
        288..384 => 6,
        384.. => 10 + kind as i32,
        _ => {
            if r.kind == 4 {
                4
            } else {
                1
            }
        }
    };
    event(p, id, skill, out, r.assisted, r.elapsed, day);
    if (48..288).contains(&id) {
        let n = &mut p["academyRuns"][&id.to_string()];
        *n = n.n().saturating_add(1).into();
    }
    if r.kind == 0 && !ok && kind <= 4 && r.retry.is_none() {
        let f = r.q.tone.unwrap_or(0);
        if k >= 0 && (-2..=-1).contains(&f) {
            let decisive = signs(-2, abc);
            r.q.why = format!(
                "Fa mayor lleva {}. Si♭ mayor añade {}. {}",
                decisive[0], decisive[1], r.q.why
            );
        }
        if r.i + 3 < r.count {
            r.retry = Some((r.i + 3, f));
        } else {
            p["contrast"][&kind.to_string()] = f.into();
        }
    }
    if r.kind == 4
        || (r.kind == 0
            && (kind > 4 || ok && !r.assisted && p["study"][&studyid(id)]["due"].s().is_empty()))
    {
        None
    } else {
        Some(id)
    }
}
impl App {
    pub fn score_hint(&mut self, i: usize) {
        event(&mut self.p, self.idx[1] * 256 + i, 7, 5, true, 0, &date());
    }
    pub fn recall_action(&mut self, k: &str) -> bool {
        if k == "mental_first" {
            self.p["mental"] = (!self.p["mental"].yes()).into();
            self.persist();
            return true;
        }
        if k == "revalidate" {
            for id in 0..399 {
                let v = &self.p["study"][&studyid(id)];
                if !v["due"].s().is_empty()
                    && v["credit"].s().is_empty()
                    && v["attempt"].s().is_empty()
                {
                    self.p["study"][&studyid(id)]["due"] = date().into()
                }
            }
            self.persist();
            self.say("Tarjetas anteriores disponibles para repasar.");
            return true;
        }
        let Some(r) = &mut self.quiz else {
            return false;
        };
        if r.finished || r.answer.is_some() {
            return false;
        }
        match k {
            "cue" | "replay" => {
                if k == "cue" || !r.q.audio.is_empty() {
                    r.assisted = true
                }
                k == "cue"
            }
            "mental" => {
                r.mental = true;
                true
            }
            "reveal" if r.mental => {
                r.assisted = true;
                r.answer = Some(-2);
                r.elapsed = self.entry.elapsed().as_millis() as u64;
                let (id, skill) = match r.kind {
                    0 => (
                        KEYS + (r.q.tone.unwrap_or(0) + 7) as usize,
                        10 + self.idx[4] as i32,
                    ),
                    6 => (288 + r.q.staff.unwrap_or(0) as usize, 6),
                    _ => (r.q.source, r.kind),
                };
                event(&mut self.p, id, skill, 4, true, r.elapsed, &date());
                self.persist();
                true
            }
            _ => false,
        }
    }
}
