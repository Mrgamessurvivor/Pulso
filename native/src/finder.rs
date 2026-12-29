//! Keyboard-first catalogue. Index only once, persist only stable lesson IDs.
use crate::{
    app::{App, PAGES},
    data::V,
    draw::*,
    music::Course,
};
use std::collections::BTreeSet;
const LIMIT: usize = 7;
struct Entry {
    page: usize,
    number: usize,
    title: String,
    section: String,
    words: String,
    compact: String,
}
fn normalize(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars().flat_map(char::to_lowercase) {
        match ch {
            'á' | 'ä' => out.push('a'),
            'é' => out.push('e'),
            'í' => out.push('i'),
            'ó' => out.push('o'),
            'ú' | 'ü' => out.push('u'),
            'ñ' => out.push('n'),
            '\u{300}'..='\u{36f}' => (),
            c if c.is_alphanumeric() => out.push(c),
            _ if !out.ends_with(' ') && !out.is_empty() => out.push(' '),
            _ => (),
        }
    }
    out.trim_end().into()
}
impl Entry {
    fn new(page: usize, number: usize, title: String, section: String, extra: &str) -> Self {
        let words = normalize(&format!("{title} {section} {extra}"));
        let compact = words.replace(' ', "");
        Self {
            page,
            number,
            title,
            section,
            words,
            compact,
        }
    }
    fn key(&self) -> Option<V> {
        match self.page {
            1 | 2 if self.number > 0 => Some(format!("{}-{}", self.page, self.number).into()),
            _ => None,
        }
    }
}
pub struct Finder {
    pub open: bool,
    pub query: String,
    index: Vec<Entry>,
    results: Vec<usize>,
    selected: BTreeSet<usize>,
    offset: usize,
    saved: bool,
}
impl Finder {
    pub fn new(c: &Course) -> Self {
        let mut index: Vec<_> = PAGES
            .iter()
            .enumerate()
            .map(|(i, t)| Entry::new(i, 0, t.to_string(), "Sección".into(), ""))
            .collect();
        for (i, l) in c.route.iter().enumerate() {
            index.push(Entry::new(
                1,
                i + 1,
                l[1].into(),
                format!("Lección {:02} · Mi ruta", i + 1),
                &format!("L{:02} {} {}", i + 1, l[0], l[2]),
            ));
        }
        for (i, l) in c.academy.iter().enumerate() {
            index.push(Entry::new(
                2,
                i + 1,
                format!("{} · {}", l[1], l[2]),
                format!("A-{:03} · {}", i + 1, l[0]),
                &format!("Academia práctica {} {}", i + 1, l[3]),
            ));
        }
        Self {
            index,
            open: false,
            results: vec![],
            selected: Default::default(),
            offset: 0,
            saved: false,
            query: String::new(),
        }
    }
    fn filter(&mut self, p: &V) {
        let q = normalize(&self.query);
        let parts: Vec<_> = q.split_whitespace().collect();
        let compact = q.replace(' ', "");
        let saved = p["practiceList"].arr();
        self.results.clear();
        self.selected.clear();
        self.offset = 0;
        for (i, e) in self.index.iter().enumerate() {
            if self.saved && !e.key().is_some_and(|key| saved.contains(&key)) {
                continue;
            }
            if parts.iter().all(|s| e.words.contains(s)) || e.compact.contains(&compact) {
                self.results.push(i)
            }
        }
    }
    pub fn input(&mut self, c: char, p: &V) {
        if c == '\u{8}' {
            self.query.pop();
        } else if !c.is_control() && self.query.chars().count() < 64 {
            self.query.push(c)
        } else {
            return;
        }
        self.filter(p)
    }
    fn paint(&self, d: &mut Canvas, p: &V) {
        d.hits.clear();
        d.labels.clear();
        d.lesson();
        d.rect(0, 0, 1280, SCREEN_H, 0, BG);
        d.card(205, 40, 870, 760);
        d.label(
            236,
            62,
            450,
            46,
            if self.saved {
                "Mi práctica"
            } else {
                "Buscar en Pulso"
            },
            26,
            FG,
            600,
        );
        d.btn(
            762,
            66,
            146,
            36,
            if self.saved {
                "Ver todo"
            } else {
                "Mi práctica"
            },
            ("find_mode", 0),
            SUB,
        );
        d.btn(925, 66, 117, 36, "Cerrar", ("find_exit", 0), SUB);
        d.rect(236, 120, 806, 50, 12, GREEN);
        d.rect(238, 122, 802, 46, 10, BG);
        d.icon(248, 130, '\u{e721}', 17, DIM);
        let q = if self.query.is_empty() {
            "Escribe un tema, una lección o un código…".into()
        } else {
            format!("{}│", self.query)
        };
        d.label(
            288,
            123,
            636,
            44,
            &q,
            18,
            if self.query.is_empty() { DIM } else { FG },
            400,
        );
        if !self.query.is_empty() {
            d.action(941, 128, 88, 34, '\0', "Borrar", ("find_clear", 0), GREEN)
        }
        let count = self.results.len();
        let n = self.selected.len();
        d.label(
            238,
            178,
            328,
            42,
            &format!("{count} resultados   ·   {n} en selección"),
            16,
            DIM,
            500,
        );
        if self.results.iter().any(|i| self.index[*i].number > 0) {
            d.action(
                572,
                182,
                216,
                34,
                '\0',
                if n > 0 {
                    "Deseleccionar"
                } else {
                    "Seleccionar todo"
                },
                ("find_all", 0),
                GREEN,
            );
        }
        if n > 0 {
            d.btn(
                790,
                182,
                252,
                34,
                if self.saved {
                    "Quitar de Mi práctica"
                } else {
                    "Guardar en Mi práctica"
                },
                ("find_save", 0),
                GREEN,
            )
        }
        if count == 0 {
            d.center(
                239,
                389,
                800,
                55,
                if self.saved && self.query.is_empty() {
                    "Selecciona ejercicios en Ver todo para guardarlos aquí."
                } else {
                    "Sin coincidencias. Prueba con otro tema."
                },
                18,
                DIM,
            );
        }
        for (row, &id) in self
            .results
            .iter()
            .skip(self.offset)
            .take(LIMIT)
            .enumerate()
        {
            let e = &self.index[id];
            let y = 230 + row as i32 * 68;
            let hot = d.hit(237, y, 732, 60, ("find_open", id as i32));
            *d.labels.last_mut().unwrap() = format!("Abrir {} · {}", e.title, e.section);
            let marked = self.selected.contains(&id);
            d.rect(
                237,
                y,
                806,
                60,
                11,
                if marked {
                    mix(PANEL, GREEN, 0.12)
                } else if hot {
                    SUB
                } else {
                    BG
                },
            );
            d.label(254, y + 1, 452, 58, &e.title, 17, FG, 600);
            d.label(719, y + 1, 243, 58, &e.section, 15, DIM, 400);
            if let Some(key) = e.key() {
                d.btn(
                    982,
                    y + 11,
                    44,
                    38,
                    if marked {
                        "✓"
                    } else if p["practiceList"].arr().contains(&key) {
                        "★"
                    } else {
                        "+"
                    },
                    ("find_pick", id as i32),
                    if marked { GREEN } else { SUB },
                );
                *d.labels.last_mut().unwrap() = format!(
                    "{} {}",
                    if marked {
                        "Deseleccionar"
                    } else {
                        "Seleccionar"
                    },
                    e.title
                );
            } else {
                d.icon(989, y + 15, '\u{e76c}', 14, DIM)
            }
        }
        d.label(
            238,
            717,
            370,
            42,
            "Enter abre el primero   ·   Esc cierra",
            15,
            DIM,
            400,
        );
        if self.offset > 0 {
            d.btn(638, 721, 110, 36, "Anterior", ("find_page", -1), SUB)
        }
        d.center(
            755,
            719,
            162,
            40,
            format!(
                "{} / {}",
                self.offset / LIMIT + 1,
                count.div_ceil(LIMIT).max(1)
            ),
            16,
            DIM,
        );
        if self.offset + LIMIT < count {
            d.btn(923, 721, 119, 36, "Siguiente", ("find_page", 1), SUB)
        }
        d.finish();
    }
}
impl App {
    pub fn finder_ui(&self, d: &mut Canvas) {
        self.finder.paint(d, &self.p)
    }
    pub fn finder_action(&mut self, (k, z): Act) {
        let f = &mut self.finder;
        let i = z as usize;
        match k {
            "find" => {
                if self.live
                    || self.journal.is_some()
                    || self.quiz.is_some()
                    || self.game.is_some()
                    || self.update.panel
                    || self.menu.is_some()
                {
                    return;
                }
                self.explore = false;
                f.open = true;
                f.saved = false;
                f.query.clear();
                f.filter(&self.p)
            }
            _ if !f.open => (),
            "find_exit" => {
                f.open = false;
                self.focus_return = Some(("find", 0))
            }
            "find_clear" | "find_mode" => {
                if k == "find_mode" {
                    f.saved = !f.saved
                }
                f.query.clear();
                f.filter(&self.p)
            }
            "find_page" => {
                let to = f.offset.saturating_add_signed(z as isize * LIMIT as isize);
                if to < f.results.len() {
                    f.offset = to
                }
            }
            "find_top" | "find_open" => {
                let id = if k == "find_top" {
                    f.results.get(f.offset).copied()
                } else {
                    Some(i)
                };
                let Some(e) = id.and_then(|v| f.index.get(v)) else {
                    return;
                };
                let (page, number) = (e.page, e.number);
                f.open = false;
                self.go(page);
                if number != 0 {
                    self.act((
                        if page == 1 { "lesson" } else { "school" },
                        (number - 1) as i32 - self.idx[page] as i32,
                    ))
                }
            }
            "find_pick" if f.results.contains(&i) && f.index[i].number != 0 => {
                if !f.selected.remove(&i) {
                    f.selected.insert(i);
                }
                self.focus_return = Some(("find_pick", z));
            }
            "find_all" => {
                if f.selected.is_empty() {
                    f.selected.extend(
                        f.results
                            .iter()
                            .copied()
                            .filter(|id| f.index[*id].number > 0),
                    )
                } else {
                    f.selected.clear()
                }
            }
            "find_save" => {
                let mut list = self.p["practiceList"].arr().to_vec();
                for &id in &f.selected {
                    if let Some(key) = f.index[id].key() {
                        if f.saved {
                            list.retain(|v| v != &key)
                        } else if !list.contains(&key) {
                            list.push(key)
                        }
                    }
                }
                self.p["practiceList"] = V::A(list);
                f.saved = true;
                f.query.clear();
                f.filter(&self.p);
                self.persist()
            }
            _ => (),
        }
    }
}
