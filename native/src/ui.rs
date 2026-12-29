use crate::{app::*, audio::*, data::*, draw::*, music::*, visual::*};
pub const ICON: [char; 16] = [
    '\u{e80f}', '\u{e82d}', '\u{e7be}', '\u{e189}', '\u{e945}', '\u{e8d2}', '\u{e80a}', '\u{e8d6}',
    '\u{e768}', '\u{e7f6}', '\u{e916}', '\u{e720}', '\u{e9e9}', '\u{e9d2}', '\u{e713}', '\u{e946}',
];
fn on(x: bool) -> u32 {
    if x {
        GREEN
    } else {
        SUB
    }
}
fn legend(d: &mut Canvas, x: i32, y: i32, w: i32, s: impl AsRef<str>) {
    d.t(x, y, w, s, 14, DIM, true)
}
fn key(d: &mut Canvas, a: &App, x: i32, y: i32, w: i32) {
    d.select(
        x,
        y,
        w,
        format!("{} mayor   ·   {}", a.major()[0].label, tag(a.f)),
        "key",
    )
}
// One gesture per shortcut. Only the marks move, never the hit rectangles.
fn practice_mark(d: &Canvas, x: i32, y: i32, kind: usize, c: u32, t: f32) {
    let stroke = |x1, y1, x2, y2| d.line(x + x1, y + y1, x + x2, y + y2, 2., c);
    match kind {
        0 => {
            // Sharp: two rails followed by the two crossbars.
            for j in [-4, 4] {
                let h = (t * 10.).round() as i32;
                stroke(j + 1, -h, j - 1, h);
                let w = (ease((t - 0.25) / 0.75) * 9.).round() as i32;
                stroke(-w, j + 2, w, j - 2);
            }
        }
        1 => {
            let rise = ((1. - t) * 6.).round() as i32;
            for (u, v) in [(-7, 8 + rise), (6, 5 + rise)] {
                d.dot(x + u, y + v, 8, 6, c);
                stroke(u + 3, v, u + 3, v - 16);
            }
            stroke(-4, -8 + rise, 9, -11 + rise);
            stroke(-4, -6 + rise, 9, -9 + rise);
        }
        2 => {
            for (j, h) in [4, 8, 12, 6, 9, 4].into_iter().enumerate() {
                let r = (h as f32 * ease((t - j as f32 * 0.08) / 0.60)).round() as i32;
                d.rect(x - 11 + j as i32 * 4, y - r, 3, 2 * r + 1, 2, c);
            }
        }
        _ => {
            let dots = [
                (2, -11),
                (-8, 1),
                (0, 1),
                (-2, 11),
                (8, -2),
                (1, -2),
                (2, -11),
            ];
            for (i, p) in dots.windows(2).enumerate() {
                let (u, v) = p[0];
                let (a, b) = p[1];
                let f = (t * 6. - i as f32).clamp(0., 1.);
                if f > 0. {
                    stroke(
                        u,
                        v,
                        u + ((a - u) as f32 * f).round() as i32,
                        v + ((b - v) as f32 * f).round() as i32,
                    );
                }
            }
        }
    }
}
impl App {
    // Navigation is the first group of hit targets. Reuse them on hover
    // so a pointer crossing the sidebar never has to decode the cover.
    fn navigation(&self, d: &mut Canvas, cached: bool) {
        d.chrome(0, 0, |d| {
            let height = (d.h as f32 / d.layout.chrome()).ceil() as i32;
            let top = (d.layout.header as f32 / d.layout.chrome()).round() as i32;
            let step = ((height - top - 114) / 16).clamp(27, 46);
            let row = step - 3;
            d.sidebar(height);
            d.logo(21, top / 2 - 10);
            d.label(59, 4, 120, top, "Pulso", 24, FG, 700);
            let enter = if self.p["reduce"].yes() {
                1.
            } else {
                ease(self.page_entered.elapsed().as_secs_f32() / 0.27)
            };
            for (i, s) in PAGES.iter().enumerate() {
                let y = if i >= 13 {
                    height - 17 - (16 - i as i32) * step
                } else {
                    top + 30 + i as i32 * step + if i >= 8 { 32 } else { 0 }
                };
                if let Some(group) = match i {
                    0 => Some("Estudio"),
                    8 => Some("Práctica"),
                    13 => Some("Personal"),
                    _ => None,
                } {
                    d.label(22, y - 27, 146, 21, group, 13, 0x9caac2, 600);
                }
                let hot = if cached {
                    d.hits[i].has(d.cursor)
                } else {
                    d.hit(12, y, 174, row, ("go", i as i32))
                };
                let current = self.page == i;
                let tint = match i {
                    0..=2 => GREEN,
                    3..=7 => LILAC,
                    8..=12 => ICE,
                    _ => SUN,
                };
                if current {
                    let color = mix(SUB, tint, 0.06 + 0.11 * enter);
                    d.control(
                        12,
                        y,
                        174,
                        row,
                        if hot { mix(color, FG, 0.05) } else { color },
                    );
                    let mark = (enter * (row - 15) as f32).round() as i32;
                    d.rect(13, y + (row - mark) / 2, 3, mark, 2, tint);
                } else if hot {
                    d.rect(12, y, 174, row, 10, if d.press { EDGE } else { SUB });
                }
                let color = if current || hot { FG } else { 0xd1d7e4 };
                d.icon(
                    20,
                    y + (row - 28) / 2,
                    ICON[i],
                    16,
                    if current || hot {
                        tint
                    } else {
                        mix(DIM, tint, 0.4)
                    },
                );
                d.label(
                    53,
                    y,
                    130,
                    row,
                    s,
                    15,
                    color,
                    if current { 600 } else { 400 },
                );
            }
        });
    }
    pub fn refresh_navigation(&self, d: &mut Canvas) -> bool {
        if self.menu.is_some()
            || self.update.panel
            || d.focus != usize::MAX
            || d.hits.len() < PAGES.len()
            || !d.hits[..PAGES.len()]
                .iter()
                .enumerate()
                .all(|(i, h)| h.a == ("go", i as i32))
        {
            return false;
        }
        self.navigation(d, true);
        true
    }
    // Placed immediately before the metronome. The button keeps its position
    // when the gain control appears, so the second click always stops audio.
    fn monitor_controls(&self, d: &mut Canvas, x: i32) -> i32 {
        let monitor = &self.monitor;
        let active = monitor.active();
        let hot = d.hit(x, -17, 96, 34, ("monitor", 0));
        let tint = if active && monitor.ready { GREEN } else { SUB };
        let ink = if tint == GREEN { INK } else { FG };
        d.control(
            x,
            -17,
            96,
            34,
            if hot {
                mix(tint, if d.press { BG } else { FG }, 0.14)
            } else {
                tint
            },
        );
        if active {
            d.rect(x + 11, -5, 10, 10, 2, ink);
            d.center(
                x + 24,
                -17,
                66,
                34,
                if monitor.ready {
                    "En vivo"
                } else {
                    "Espera…"
                },
                15,
                ink,
            );
            let v = x - 118;
            d.rect(v, -17, 112, 34, 9, SUB);
            d.btn(v, -17, 27, 34, "−", ("monitor_level", -1), SUB);
            d.center(
                v + 25,
                -17,
                62,
                34,
                monitor.label(),
                14,
                if monitor.volume() > 100 { SUN } else { FG },
            );
            d.btn(v + 85, -17, 27, 34, "+", ("monitor_level", 1), SUB);
            if monitor.limiting {
                d.rect(v + 35, 11, 42, 2, 1, RED);
            } else if monitor.signal {
                d.rect(v + 42, 11, 28, 2, 1, GREEN);
            }
            v
        } else {
            d.icon(x + 4, -14, '\u{e7f6}', 16, ICE);
            d.center(x + 28, -17, 63, 34, "Oír bajo", 15, ink);
            x
        }
    }
    pub fn render(&self, d: &mut Canvas, art: &Art) {
        d.clear();
        d.lesson();
        d.backdrop();
        // An open selector owns pointer feedback, including over the controls below it.
        let cursor = d.cursor;
        let original_focus = d.focus;
        if self.update.panel {
            d.focus = usize::MAX;
        }
        if self.menu.is_some()
            || self.update.panel
            || self.prompt_bounds(d).is_some_and(|b| b.has(cursor))
        {
            d.cursor = (-1, -1);
        }
        let t = self.entry.elapsed().as_secs_f32();
        let still = self.p["reduce"].yes();
        d.reveal = if still { 1. } else { t / 0.43 };
        let active = self.quiz.is_some();
        let page = self.page;
        let k = self.idx[page];
        let a = self.major();
        self.navigation(d, false);
        let header_room = ((d.layout.x(1242) - d.layout.x(257)) as f32 / d.layout.chrome()) as i32;
        let controls = if self.update.ready().is_some() {
            412
        } else {
            370
        };
        let available = header_room - controls - if self.monitor.active() { 221 } else { 103 };
        let title_width = if self.play.is_some() && available < 380 {
            (available - 92).clamp(100, 215)
        } else {
            (available - 8).min(215)
        };
        d.chrome(257, 40, |d| {
            if self.reward_ui(d, available) {
                return;
            }
            d.label(
                0,
                -20,
                title_width,
                40,
                if page == 0 && title_width < 184 {
                    "Estudio"
                } else if page == 0 {
                    "Estudio de bajo"
                } else {
                    PAGES[page]
                },
                23,
                FG,
                700,
            );
        });
        d.rect(257, 80, 985, 1, 0, EDGE);
        if let Some(p) = self.play.as_ref().filter(|_| self.game.is_none()) {
            let b = p.beat;
            let progress = if b < 0. {
                (b + p.lead) / p.lead
            } else {
                b / (p.beats - p.lead).max(0.01)
            };
            let x = (985. * progress.clamp(0., 1.)) as i32;
            let color = if b < 0. { SUN } else { GREEN };
            if !still {
                d.rect(257, 78, x, 3, 1, color);
                d.dot(257 + x, 80, 7, 7, color);
            }
        }
        d.chrome(1242, 40, |d| {
            let held = self.play.is_some();
            let x = -controls;
            if let Some(g) = &self.game {
                self.monitor_controls(d, x - 103);
                self.games_header(d, g, x);
                return;
            }
            d.btn(
                x,
                -17,
                110,
                34,
                if held { "■  Detener" } else { "Metrónomo" },
                if held { ("stop", 0) } else { ("metro", 0) },
                if held { SUN } else { SUB },
            );
            d.control(x + 117, -17, 128, 34, SUB);
            d.btn(x + 117, -17, 30, 34, "‹", ("tempo", -1), SUB);
            d.center(x + 146, -17, 70, 34, format!("{} BPM", self.bpm()), 14, FG);
            d.btn(x + 215, -17, 30, 34, "›", ("tempo", 1), SUB);
            d.btn(
                x + 252,
                -17,
                62,
                34,
                format!("{} %", self.p["volume"].n()),
                ("go", 14),
                SUB,
            );
            d.btn(
                x + 321,
                -17,
                49,
                34,
                "A B",
                ("go", 11),
                if self.mic.is_some() { RED } else { SUB },
            );
            let x = self.monitor_controls(d, x - 103);
            if self.coach.has_award() {
                return;
            }
            if let Some(p) = &self.play {
                let b = p.beat;
                let meter = if matches!(p.action.0, "line" | "guide") {
                    self.line.meter
                } else {
                    4
                };
                let index = (b.floor() as i32).rem_euclid(meter);
                let color = if b < 0. { SUN } else { GREEN };
                let room = available - title_width;
                let dots = room >= 24 + meter * 14 && (b >= 0. || room >= 110 + meter * 14);
                for j in 0..if dots { meter } else { 0 } {
                    let hi = j == index;
                    let size = if hi && !still {
                        7 + (4. * (1. - ease(b.rem_euclid(1.)))) as i32
                    } else {
                        7
                    };
                    d.dot(
                        x - 22 - (meter - 1 - j) * 14,
                        0,
                        size,
                        size,
                        if hi { color } else { EDGE },
                    );
                }
                if b < 0. {
                    d.center(
                        x - if dots { 28 + meter * 14 + 80 } else { 84 },
                        -16,
                        80,
                        32,
                        format!("Entra en {}", (-b).ceil() as i32),
                        14,
                        SUN,
                    );
                }
            }
        });
        if let Some(g) = &self.game {
            self.games_ui(d, g)
        } else if let Some(q) = &self.quiz {
            self.round_ui(d, q)
        } else {
            match page {
                0 => self.home_ui(d, art),
                1 | 2 => self.lesson_ui(d),
                3 => self.keys_ui(d),
                4 if self.study.tutor.is_some() => self.reason_ui(d, self.study.tutor.unwrap()),
                4 => {
                    d.btn(
                        915,
                        105,
                        327,
                        44,
                        "Entender antes de correr",
                        ("reason", 0),
                        LILAC,
                    );
                    d.t(257, 104, 870, "Velocidad de lectura", 34, FG, true);
                    d.t(258,155,975,"Empieza sin límite. Acorta la exposición tras dos días con al menos 90 % en tonos mezclados.",19,DIM,false);
                    d.card(257, 213, 985, 347);
                    for (i, (title, v, id)) in [
                        ("EJERCICIO", KINDS[k].to_string(), "kind"),
                        ("DIFICULTAD", LEVEL[self.idx[18]].to_string(), "level"),
                        ("PREGUNTAS", [10, 20, 30][self.idx[21]].to_string(), "count"),
                        ("LÍMITE PARA RESPONDER", ms(LIMIT[self.idx[19]]), "limit"),
                        ("TIEMPO VISIBLE", ms(FLASH[self.idx[20]]), "flash"),
                        ("ESCALA", self.c.scales[self.idx[3]][0].into(), "mode"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let x = 283 + (i % 3) as i32 * 318;
                        let y = 242 + (i / 3) as i32 * 96;
                        legend(d, x, y, 302, title);
                        d.select(x, y + 27, 295, v, id)
                    }
                    d.btn(
                        282,
                        454,
                        296,
                        62,
                        "Comenzar ronda    →",
                        ("begin", 0),
                        GREEN,
                    );
                    d.btn(
                        602,
                        454,
                        311,
                        62,
                        if self.p["mental"].yes() {
                            "✓ Primero de memoria"
                        } else {
                            "Primero de memoria"
                        },
                        ("mental_first", 0),
                        if self.p["mental"].yes() { ICE } else { SUB },
                    );
                    d.para(
                        930,
                        450,
                        291,
                        89,
                        if self.p["mental"].yes() {
                            "Piensa y revela sin reloj ni puntos."
                        } else {
                            "Teclas 1–4 para responder. Enter para avanzar."
                        },
                        16,
                        DIM,
                    );
                    d.card(257, 585, 985, 175);
                    legend(d, 282, 610, 700, "PARA ENTRENAR UNA TONALIDAD");
                    key(d, self, 283, 656, 264);
                    d.para(578, 640, 620, 106, self.speed_tip(), 17, FG);
                }
                5 => self.read_ui(d),
                6 => self.fret_ui(d),
                7 => {
                    key(d, self, 257, 110, 224);
                    d.btn(
                        496,
                        110,
                        195,
                        42,
                        if self.chord_size == 4 {
                            "Séptimas"
                        } else {
                            "Tríadas"
                        },
                        ("size", 0),
                        LILAC,
                    );
                    d.t(257, 186, 950, "Acordes de la escala mayor", 30, FG, true);
                    for j in 0..7 {
                        let x = 257 + 142 * j as i32;
                        let over = d.hit(x, 249, 131, 143, ("chordnote", j as i32));
                        let hit = j == k;
                        d.rect(
                            x,
                            249,
                            131,
                            143,
                            15,
                            if hit {
                                GREEN
                            } else if over {
                                EDGE
                            } else {
                                PANEL
                            },
                        );
                        let c = if hit { INK } else { FG };
                        let suffix = if self.chord_size == 4 {
                            CHORDS[j]
                        } else {
                            ["", "m", "m", "", "", "m", "°"][j]
                        };
                        d.center(
                            x,
                            265,
                            131,
                            23,
                            ["I", "ii", "iii", "IV", "V", "vi", "vii°"][j],
                            16,
                            c,
                        );
                        d.center(x, 297, 131, 37, format!("{}{suffix}", a[j].label), 22, c);
                        d.center(
                            x,
                            345,
                            131,
                            23,
                            [
                                "Tónica",
                                "Subdom.",
                                "Mediante",
                                "Subdom.",
                                "Dominante",
                                "Relativa",
                                "Sensible",
                            ][j],
                            14,
                            c,
                        );
                    }
                    d.card(257, 417, 985, 342);
                    let tones = (0..self.chord_size)
                        .map(|x| a[(k + 2 * x) % 7].label.clone())
                        .collect::<Vec<_>>();
                    d.t(286, 443, 920, tones.join("   ·   "), 36, GREEN, true);
                    d.para(286,511,895,70,format!("Toma una nota y salta la siguiente. Desde {} obtienes los grados {}. Escucha primero el acorde y luego cada voz.",a[k].label,(0..self.chord_size).map(|x|((k+2*x)%7+1).to_string()).collect::<Vec<_>>().join(", ")),19,FG);
                    d.btn(
                        286,
                        598,
                        207,
                        48,
                        "Oír acorde",
                        ("chordnote", k as i32),
                        GREEN,
                    );
                    d.btn(508, 598, 224, 48, "Arpegio", ("line", 0), SUB);
                    d.btn(747, 598, 231, 48, "Practicar con banda", ("go", 8), SUB);
                    d.t(
                        286,
                        688,
                        924,
                        format!(
                            "ii – V – I     /     {}m7     →     {}7     →     {}maj7",
                            a[1].label, a[4].label, a[0].label
                        ),
                        24,
                        LILAC,
                        true,
                    );
                }
                8 => self.band_ui(d),
                9 => {
                    d.t(
                        257,
                        112,
                        961,
                        "Reconoce el sonido antes de tocar",
                        31,
                        FG,
                        true,
                    );
                    d.t(257,160,970,"Escucha la pista las veces que necesites. Canta tu respuesta y después compruébala.",19,DIM,false);
                    for (j, v) in EARS.iter().enumerate() {
                        let x = 257 + j as i32 % 3 * 334;
                        let y = 229 + j as i32 / 3 * 137;
                        let b = d.hit(x, y, 316, 118, ("ear", j as i32 - k as i32));
                        let c = if k == j { INK } else { FG };
                        d.glass(
                            x,
                            y,
                            316,
                            118,
                            16,
                            if k == j {
                                ICE
                            } else if b {
                                SUB
                            } else {
                                PANEL
                            },
                        );
                        d.t(
                            x + 21,
                            y + 17,
                            265,
                            format!("0{}   /   {v}", j + 1),
                            22,
                            c,
                            true,
                        );
                        d.t(
                            x + 21,
                            y + 66,
                            280,
                            [
                                "Sube, baja o repite",
                                "Distancia entre dos notas",
                                "Cuatro tipos de séptima",
                                "Voces del acorde maj7",
                                "Colores del dominante",
                                "Tres acordes seguidos",
                                "Frases de cuatro notas",
                            ][j],
                            17,
                            c,
                            false,
                        )
                    }
                    d.btn(
                        257,
                        672,
                        319,
                        58,
                        "Empezar   ·   10 preguntas",
                        ("begin", 4),
                        GREEN,
                    );
                    d.para(606,677,612,72,"Los ejercicios suenan en tu PC. Usa Oír bajo para practicar con la HX y tus Razer.",17,DIM);
                }
                10 => self.rhythm_ui(d),
                11 => self.mic_ui(d),
                12 => self.fx_ui(d),
                13 => self.progress_ui(d),
                14 => self.settings_ui(d),
                15 => self.guide_ui(d),
                _ => {}
            }
        }
        if self.study.return_to && matches!(self.page, 3 | 11) && !active {
            d.btn(
                994,
                797,
                248,
                39,
                "← Volver a la lección",
                ("return_course", 0),
                LILAC,
            );
        }
        let notice = !self.msg.is_empty() && (!active || self.audio_notice);
        let announce = notice || self.readonly || self.disk_error;
        let linked = d.hit(
            if announce { 253 } else { 632 },
            800,
            if announce { 163 } else { 237 },
            34,
            ("release", 0),
        );
        if !notice && !self.readonly && !self.disk_error {
            d.btn(
                251,
                795,
                295,
                41,
                "Controles grandes · F7",
                ("expand", 0),
                SUB,
            );
        }
        d.center(
            221,
            799,
            1059,
            35,
            if cfg!(feature = "preview") {
                concat!("Pulso · v", env!("CARGO_PKG_VERSION"), " · Prueba local")
            } else {
                VERSION
            },
            16,
            if linked { GREEN } else { DIM },
        );
        if notice || self.readonly || self.disk_error {
            d.rect(224, 797, 758, 42, 0, BG);
            d.center(
                247,
                798,
                175,
                37,
                VERSION,
                16,
                if linked { GREEN } else { DIM },
            );
            let w = if self.study.return_to && matches!(page, 3 | 11) {
                553
            } else {
                807
            };
            d.rect(428, 799, w, 36, 10, if notice { ICE } else { RED });
            d.center(
                433,
                799,
                w - 10,
                36,
                if notice {
                    &self.msg
                } else {
                    "Progreso en modo lectura · exporta una copia antes de salir"
                },
                15,
                INK,
            );
        }
        if !active && (page == 5 || page == 11 && !self.vault.details) {
            if !self.update.panel {
                d.cursor = cursor;
            }
            self.selector(d)
        }
        d.cursor = cursor;
        d.focus = original_focus;
        if self.update.panel {
            d.hits.clear();
            d.hit(0, 0, 1280, SCREEN_H, ("dismiss", -1));
        }
        self.update_button(d);
        d.finish();
        if self.update.busy {
            d.hits.clear();
            d.rect(295, 335, 920, 140, 18, 0x303838);
            d.center(
                306,
                358,
                890,
                50,
                "Descargando y verificando la actualización…",
                24,
                GREEN,
            );
            d.center(
                306,
                413,
                890,
                34,
                "Pulso volverá a abrirse cuando termine.",
                18,
                FG,
            )
        }
    }
    fn home_ui(&self, d: &mut Canvas, art: &Art) {
        let n = self.p["current"].n() as usize;
        let title = self.c.route[n][1];
        let done = self.p["done"].count();
        let min = self.p["seconds"][&date()].n() / 60;
        let goal = self.p["goal"].n().max(5);
        let entry = if self.p["reduce"].yes() {
            1.
        } else {
            (self.page_entered.elapsed().as_secs_f32() / 0.46).min(1.)
        };
        let step = ((1. - ease(entry)) * 9.).round() as i32;
        d.hero(art);
        d.rect(293, 139, 27, 4, 2, GREEN);
        d.label(
            331,
            125,
            352,
            30,
            &format!("MI RUTA   /   LECCIÓN {:02} DE 24", n + 1),
            14,
            GREEN,
            600,
        );
        let size = match title.chars().count() {
            0..=19 => 41,
            20..=22 => 36,
            _ => 33,
        };
        d.label(290, 165 + step, 465, 59, title, size, FG, 700);
        d.para(293, 239 + step, 438, 68, self.c.route[n][2], 18, 0xd8e9e6);
        d.btn(
            293,
            324,
            189,
            51,
            if done == 0 && n == 0 {
                "Empezar   →"
            } else {
                "Continuar   →"
            },
            ("continue", 0),
            GREEN,
        );
        d.label(
            514,
            320,
            226,
            32,
            &format!("{done} de 24 pruebas superadas"),
            15,
            FG,
            600,
        );
        for j in 0usize..24 {
            let fill = if self.p["done"].arr().contains(&j.into()) {
                GREEN
            } else {
                0x57716c
            };
            d.rect(515 + 8 * j as i32, 359, 5, 7, 2, fill);
        }
        d.label(257, 430, 581, 50, "Práctica rápida", 25, FG, 600);
        for (i, (name, sub, c, act)) in [
            ("Armaduras", "Reconoce el tono", LILAC, ("go", 3)),
            ("Leer notas", "Clave de Fa", ICE, ("go", 5)),
            ("Oído musical", "Canta y compara", SUN, ("go", 9)),
            ("Quiz rápido", "10 preguntas", GREEN, ("begin", 3)),
        ]
        .into_iter()
        .enumerate()
        {
            let narrow = d.portrait();
            let (x, y, w, h) = if narrow {
                (257 + i as i32 % 2 * 500, 484 + i as i32 / 2 * 81, 485, 72)
            } else {
                (257 + i as i32 * 250, 491, 235, 145)
            };
            let hot = d.hit(x, y, w, h, act);
            let t = ease((entry - 0.075 * i as f32) / 0.775);
            let tint = mix(PANEL, c, if hot && !d.press { 0.155 } else { 0.048 });
            d.glass(x, y, w, h, 18, tint);
            let cx = x + 41;
            let cy = y + if narrow { 36 } else { 39 };
            d.fit(cx, cy, |d| {
                d.rect(cx - 22, cy - 22, 44, 44, 14, mix(tint, c, 0.135));
                practice_mark(d, cx, cy, i, c, t);
            });
            let arrow = x + w - 44;
            d.fit(arrow + 13, cy, |d| {
                d.icon(arrow, cy - 13, '\u{e76c}', 14, if hot { c } else { DIM })
            });
            let (tx, ty) = if narrow {
                (x + 82, y + 6)
            } else {
                (x + 19, y + 64)
            };
            let tw = if narrow { 338 } else { 204 };
            d.label(tx, ty, tw, 32, name, 21, FG, 600);
            d.label(tx, ty + 32, tw, 28, sub, 16, DIM, 400);
        }
        d.card(257, 660, 985, 107);
        let fraction = (min as f32 / goal as f32).clamp(0., 1.);
        d.fit(311, 713, |d| {
            d.arc(311, 713, 28, 5., -90., 360., EDGE);
            d.arc(311, 713, 28, 5., -90., 360. * fraction * ease(entry), GREEN);
            d.icon(295, 697, '\u{e916}', 20, GREEN);
        });
        d.label(361, 678, 295, 32, "Meta de hoy", 20, FG, 600);
        d.label(
            361,
            711,
            295,
            32,
            &format!("{min} de {goal} min de estudio"),
            16,
            DIM,
            400,
        );
        d.bar(625, 710, 326, fraction, GREEN);
        let due = self.due().len();
        d.btn(
            1002,
            692,
            214,
            44,
            if due == 0 {
                "Ver progreso".into()
            } else {
                format!("{due} para repasar")
            },
            if due == 0 { ("go", 13) } else { ("begin", 5) },
            SUB,
        );
    }
    fn lesson_ui(&self, d: &mut Canvas) {
        let school = self.page == 2;
        let rows = if school {
            &self.c.academy
        } else {
            &self.c.route
        };
        let i = self.idx[self.page];
        let r = &rows[i];
        if !school {
            self.practice_ui(d, r);
            return;
        }
        let steps = &self.p["lab"]["steps"][&i.to_string()];
        d.select(
            257,
            104,
            435,
            r[0],
            if school { "block" } else { "chapter" },
        );
        d.select(
            706,
            104,
            275,
            format!("{}  /  {}", i + 1, rows.len()),
            if school { "school" } else { "lesson" },
        );
        d.btn(
            995,
            104,
            247,
            42,
            if school {
                "Comprobar"
            } else {
                "Quiz de lección"
            },
            ("begin", if school { 2 } else { 1 }),
            GREEN,
        );
        let first = !school && i < 4;
        if first {
            d.btn(995, 161, 247, 42, "Jugar  ·  5 retos", ("g_hub", 0), LILAC);
        }
        d.t(
            257,
            163,
            if first { 718 } else { 977 },
            if school {
                format!("{}    ·    {}", r[1], r[2])
            } else {
                r[1].into()
            },
            29,
            FG,
            true,
        );
        d.card(257, 218, 985, 184);
        d.para(279, 235, 469, 154, r[3], 18, FG);
        d.rect(753, 241, 1, 135, 0, EDGE);
        d.para(775, 235, 442, 154, r[4], 18, ICE);
        staff(
            d,
            &self.line,
            257,
            419,
            985,
            171,
            self.note_index(),
            self.hidden,
            self.tabs,
            self.abc(),
            self.strings(),
            0,
        );
        self.transport(d, 606);
        if school {
            for (j, t) in TASKS.iter().enumerate() {
                d.btn(
                    257 + j as i32 * 199,
                    683,
                    187,
                    42,
                    t,
                    ("step", j as i32),
                    on(steps[SKILLS[j]].yes()),
                )
            }
            d.t(258,740,975,"Marca lo que has practicado. Comprueba el recuerdo al día siguiente, sin mirar las notas.",16,DIM,false)
        } else {
            self.lesson_coach(d, r[5]);
        }
    }
    fn transport(&self, d: &mut Canvas, y: i32) {
        for (x, w, s, a, c) in [
            (257, 164, "Escuchar", ("line", 0), GREEN),
            (433, 176, "Con entrada", ("line", 1), SUB),
            (622, 119, "Clic", ("click", 0), on(self.click)),
            (753, 131, "Repetir", ("repeat", 0), on(self.repeat)),
            (897, 141, "Pistas", ("mask", 0), on(!self.hidden)),
            (1050, 192, "Con mi bajo", ("go", 11), SUB),
        ] {
            d.btn(x, y, w, 47, s, a, c)
        }
    }
    pub fn note_index(&self) -> usize {
        if let Some(f) = &self.coach.follow {
            return f.index;
        }
        self.drill.unwrap_or_else(|| {
            if self.playing("line") || self.playing("guide") {
                self.line.at(self.beat())
            } else if self.page == 1 {
                self.study.selected.unwrap_or(usize::MAX)
            } else {
                usize::MAX
            }
        })
    }
    fn keys_ui(&self, d: &mut Canvas) {
        let a = self.major();
        let n = self.scale();
        key(d, self, 257, 105, 238);
        d.select(509, 105, 286, self.c.scales[self.idx[3]][0], "mode");
        d.btn(
            810,
            105,
            200,
            42,
            if self.parallel {
                "Misma tónica"
            } else {
                "Por familia"
            },
            ("parallel", 0),
            LILAC,
        );
        d.btn(1024, 105, 218, 42, "Entrenar    →", ("go", 4), GREEN);
        d.card(257, 168, 415, 413);
        let (cx, cy) = (464, 367);
        d.fit(cx, cy, |d| {
            for i in 0..12 {
                let f = if i > 6 {
                    i - 12
                } else if i == 6 && self.f < 0 {
                    -6
                } else {
                    i
                };
                let p = i as f32 * std::f32::consts::TAU / 12.;
                let x = cx + (p.sin() * 154.) as i32;
                let y = cy - (p.cos() * 150.) as i32;
                let sel = (self.f - f) % 12 == 0;
                let f = if sel { self.f } else { f };
                let a = scale(f, &self.c.scales[0], false, self.abc());
                if sel {
                    let size = (12. * spring(d.reveal.min(1.))) as i32;
                    d.dot(x, y, 59 + size, 54 + size, mix(PANEL, GREEN, 0.21))
                }
                let b = d.hit(x - 29, y - 26, 58, 52, ("fifth", f));
                let c = if sel { INK } else { FG };
                d.dot(
                    x,
                    y,
                    59,
                    54,
                    if sel {
                        GREEN
                    } else if b {
                        EDGE
                    } else {
                        SUB
                    },
                );
                d.center(x - 30, y - 23, 60, 25, &a[0].label, 18, c);
                d.center(
                    x - 30,
                    y,
                    60,
                    21,
                    &a[5].label,
                    13,
                    if sel { INK } else { DIM },
                );
            }
            d.center(
                354,
                313,
                220,
                45,
                format!("{} mayor", a[0].label),
                27,
                GREEN,
            );
            d.center(
                354,
                362,
                220,
                28,
                format!("{} menor", a[5].label),
                20,
                LILAC,
            );
            d.center(368, 405, 192, 29, tag(self.f), 18, DIM);
        });
        d.center(
            269,
            546,
            390,
            22,
            "Círculo de quintas    ·    mayor y relativa",
            14,
            DIM,
        );
        d.card(688, 168, 554, 413);
        signature(d, 710, 190, 510, 127, self.f, d.reveal);
        let signs = signs(self.f, self.abc());
        d.t(
            714,
            332,
            509,
            if signs.is_empty() {
                "Sin alteraciones".into()
            } else {
                signs.join("   ")
            },
            23,
            FG,
            true,
        );
        d.para(714, 388, 495, 108, rule(self.f, &a, self.abc()), 19, DIM);
        d.btn(711, 508, 158, 46, "Escuchar", ("line", 0), GREEN);
        d.btn(881, 508, 154, 46, "Pedal", ("drone", 0), on(self.drone));
        d.btn(1048, 508, 169, 46, "Diapasón", ("go", 6), SUB);
        d.t(
            257,
            598,
            950,
            format!(
                "{}    ·    {}     /     {}",
                n[0].label,
                self.c.scales[self.idx[3]][0],
                n.iter()
                    .map(|x| x.deg.clone())
                    .collect::<Vec<_>>()
                    .join("   ")
            ),
            22,
            FG,
            true,
        );
        let w = 997 / n.len() as i32;
        for (j, q) in n.iter().enumerate() {
            let i = self.order.get(j).copied().unwrap_or(j);
            let build = self.hidden;
            let q = if build { &n[i] } else { q };
            let c = if build && self.stepseq.contains(&i)
                || self.note_index() != usize::MAX
                    && self.note_index() % n.len() == if build { i } else { j }
            {
                GREEN
            } else {
                SUB
            };
            d.btn(
                257 + j as i32 * w,
                652,
                w - 12,
                49,
                &q.label,
                if build {
                    ("build", i as i32)
                } else {
                    ("note", q.m)
                },
                c,
            );
        }
        d.btn(
            257,
            718,
            223,
            43,
            if self.hidden {
                "Ver en orden"
            } else {
                "Construir escala"
            },
            ("mask", 0),
            LILAC,
        );
        if self.hidden {
            d.btn(494, 718, 143, 43, "Reiniciar", ("reset", 0), SUB);
            d.t(
                661,
                728,
                573,
                format!(
                    "Ordena desde la tónica    ·    {} / {}",
                    self.stepseq.len(),
                    n.len()
                ),
                17,
                DIM,
                false,
            )
        } else {
            d.t(
                505,
                728,
                725,
                "Pulsa una nota para oírla. Compara las escalas sobre la misma tónica.",
                17,
                DIM,
                false,
            )
        }
    }

    fn read_ui(&self, d: &mut Canvas) {
        let pages = self.line.pages();
        let block = pages.len();
        let pos = self.note_index();
        let page = if pos == usize::MAX {
            self.idx[6] % block
        } else {
            pages.partition_point(|&v| v <= pos).saturating_sub(1)
        };
        d.chrome(257, 132, |d| {
            d.rect(226, -18, 244, 36, 9, SUB);
            d.btn(226, -18, 32, 36, "‹", ("piece", -1), SUB);
            d.center(259, -18, 178, 36, &self.line.title, 15, FG);
            d.btn(438, -18, 32, 36, "›", ("piece", 1), SUB);
        });
        d.chrome(1242, 132, |d| {
            d.btn(-333, -18, 87, 36, "Generar", ("new", 0), SUB);
            d.btn(-238, -18, 140, 36, "MIDI / MusicXML", ("music", 0), SUB);
            d.btn(-90, -18, 90, 36, "Imprimir", ("print", 0), SUB);
        });
        staff(
            d,
            &self.line,
            257,
            176,
            985,
            220,
            pos,
            self.hidden || self.drill.is_some(),
            self.tabs,
            self.abc(),
            self.strings(),
            pages[page],
        );
        self.transport(d, 416);
        d.btn(
            257,
            481,
            224,
            45,
            if self.drill.is_some() {
                "Terminar lectura"
            } else {
                "Nombrar notas"
            },
            ("drill", 0),
            LILAC,
        );
        d.btn(
            493,
            481,
            192,
            45,
            "Cuerda y traste",
            ("tabs", 0),
            on(self.tabs),
        );
        d.select(
            697,
            481,
            257,
            format!("Parte {} de {block}", page + 1),
            "seek",
        );
        d.btn(
            968,
            481,
            274,
            45,
            format!(
                "Quiz · {}",
                ["Todo el bajo", "Trastes 0–4", "Trastes 5–8", "Trastes 9–12"][self.study.reading]
            ),
            ("begin", 6),
            SUB,
        );
        if self.drill.is_none() {
            d.btn(
                968,
                530,
                274,
                35,
                "Cambiar zona del quiz",
                ("reading_range", 0),
                SUB,
            );
        }
        if let Some(i) = self.drill {
            d.t(
                257,
                568,
                952,
                format!(
                    "Nota {}   ·   {} errores   ·   Elige el nombre de la nota marcada",
                    i + 1,
                    self.misses
                ),
                22,
                FG,
                true,
            );
            for j in 0..12 {
                d.btn(
                    257 + j * 83,
                    627,
                    72,
                    60,
                    note(j, self.abc()),
                    ("read", j),
                    SUB,
                )
            }
        } else {
            d.card(257, 569, 985, 190);
            d.t(281, 572, 550, "Clave de Fa", 22, ICE, true);
            d.para(281,615,435,129,"De abajo arriba, las líneas son Sol, Si, Re, Fa, La. Los espacios son La, Do, Mi, Sol. El bajo suena una octava más grave de lo escrito.",18,FG);
            d.t(759, 572, 454, "Cuenta el pulso", 22, SUN, true);
            d.para(759,615,445,129,"Una redonda dura cuatro pulsos, una blanca dos y una negra uno. Dos corcheas comparten un pulso. La/3 significa cuerda La, traste 3.",18,FG);
        }
    }
    fn fret_ui(&self, d: &mut Canvas) {
        key(d, self, 257, 110, 242);
        d.select(515, 110, 283, self.c.scales[self.idx[3]][0], "mode");
        d.select(814, 110, 213, format!("Traste {}", self.idx[17]), "fret");
        d.btn(
            1041,
            110,
            201,
            42,
            "Ver todas",
            ("mask", 0),
            on(self.hidden),
        );
        let n = self.scale();
        d.t(
            257,
            182,
            968,
            format!(
                "{}     /     {}",
                n[0].label,
                n.iter()
                    .map(|p| p.label.clone())
                    .collect::<Vec<_>>()
                    .join("    ")
            ),
            26,
            FG,
            true,
        );
        d.card(257, 248, 985, 365);
        let start = self.idx[17] as i32;
        let count = self.strings();
        let gap = 258 / (count - 1);
        let fret = |j: i32| 303 + (1788. * (1. - 2f32.powf(-(j as f32) / 12.))).round() as i32;
        for j in 0..13 {
            let x = fret(j);
            let f = j + start;
            d.center(x - 28, 261, 56, 25, f.to_string(), 15, DIM);
            if j < 12 {
                d.rect(
                    (x + fret(j + 1)) / 2,
                    302,
                    if f == 0 { 6 } else { 2 },
                    276,
                    0,
                    if f == 0 { FG } else { EDGE },
                )
            }
            if [3, 5, 7, 9, 12, 15, 17, 19, 21, 24].contains(&f) {
                d.dot(x, 594, 7, 7, DIM);
                if f % 12 == 0 {
                    d.dot(x + 11, 594, 7, 7, DIM)
                }
            }
        }
        for (i, m) in open(count).iter().rev().enumerate() {
            let y = 313 + i as i32 * gap;
            d.line(276, y + 3, 1220, y + 3, 2.5 + i as f32 * 0.63, BG);
            d.line(276, y, 1220, y, 1.5 + i as f32 * 0.66, 0x747878);
            d.line(276, y - 1, 1220, y - 1, 0.75, 0xa0a4a4);
            for j in 0..13 {
                let x = fret(j);
                let p = m + j + start;
                let r = n.iter().find(|q| q.m % 12 == p % 12);
                let x0 = if j == 0 { 276 } else { (x + fret(j - 1)) / 2 };
                let x1 = if j == 12 { 1221 } else { (x + fret(j + 1)) / 2 };
                let b = d.hit(
                    x0,
                    y - 21,
                    x1 - x0,
                    42,
                    if self.study.fret_target.is_some() {
                        ("find_pitch", m * 100 + j + start)
                    } else {
                        ("note", p)
                    },
                );
                *d.labels.last_mut().unwrap() =
                    format!("Cuerda {} · traste {}", note(*m, self.abc()), j + start);
                let hi = self.gesture == Some(p) && self.hover.elapsed().as_millis() < 500
                    || self.note_index() != usize::MAX
                        && self.line.notes.get(self.note_index()) == Some(&p);
                if b || hi || r.is_some() || self.hidden {
                    let c = if hi || b {
                        SUN
                    } else if p % 12 == n[0].m % 12 {
                        GREEN
                    } else if r.is_some() {
                        ICE
                    } else {
                        SUB
                    };
                    let pulse = if hi && !self.p["reduce"].yes() {
                        let t = if self.playing("line") {
                            self.beat().fract()
                        } else {
                            self.hover.elapsed().as_secs_f32() * 2.
                        };
                        (5. * (1. - ease(t))) as i32
                    } else {
                        0
                    };
                    d.fit(x, y, |d| {
                        d.dot(x + 1, y + 3, 47 + pulse, 40 + pulse, BG);
                        d.dot(x, y, 47 + pulse, 40 + pulse, c);
                        d.center(
                            x - 24,
                            y - 19,
                            48,
                            38,
                            r.map(|a| a.label.clone())
                                .unwrap_or_else(|| note(p, self.abc())),
                            15,
                            if c == SUB { FG } else { INK },
                        );
                    });
                }
            }
        }
        d.btn(257, 647, 216, 49, "Tocar escala", ("line", 0), GREEN);
        d.btn(487, 647, 211, 49, "Nota pedal", ("tone", 0), SUB);
        d.btn(712, 647, 213, 49, "Cambiar bajo", ("go", 14), SUB);
        d.btn(939, 647, 303, 49, "Guardar guía animada", ("gif", 0), LILAC);
        d.btn(
            257,
            715,
            300,
            54,
            if self.study.fret_target.is_some() {
                "Cambiar nota"
            } else {
                "Reto · otra cuerda"
            },
            ("fret_challenge", 0),
            ICE,
        );
        let text = if let Some((s, m)) = self.study.fret_target {
            format!(
                "Busca la misma altura que {} / {} en otra cuerda. Evita saltar una octava.",
                note(s, self.abc()),
                m - s
            )
        } else if self.f == 6 && self.idx[3] == 0 {
            "Mi♯ suena como Fa. Es el séptimo grado de Fa♯ mayor y resuelve en Fa♯.".into()
        } else {
            "El verde señala la tónica. Pulsa un traste para escuchar la nota.".into()
        };
        d.para(579, 715, 654, 69, text, 17, DIM);
    }
    fn band_ui(&self, d: &mut Canvas) {
        let a = self.major();
        let ix = self.idx[8];
        let feel = &self.c.styles[self.idx[15]];
        let chart = self.chart();
        key(d, self, 257, 104, 221);
        d.select(
            492,
            104,
            271,
            if ix == 4 {
                "Mi progresión"
            } else {
                self.c.band[ix][0]
            },
            "form",
        );
        d.select(777, 104, 220, feel[0], "feel");
        d.select(1011, 104, 231, BASS[self.idx[16]], "bass");
        d.card(257, 167, 985, 304);
        let cols = if chart.len() > 12 {
            8
        } else if chart.len() > 4 {
            6
        } else {
            4
        };
        let w = 942 / cols;
        let h = if chart.len() > 12 {
            73
        } else if chart.len() > 4 {
            109
        } else {
            188
        };
        for (i, &(g, q)) in chart.iter().enumerate() {
            let x = 283 + i as i32 % cols * w;
            let y = 195 + i as i32 / cols * h;
            let hi = self.playing("band") && (self.beat() / 4.) as usize == i;
            let c = if hi { INK } else { FG };
            d.rect(x, y, w - 10, h - 10, 14, if hi { GREEN } else { SUB });
            d.t(x + 10, y + 6, w - 20, format!("{:02}", i + 1), 13, c, true);
            d.center(
                x,
                y + 9,
                w - 10,
                h - 20,
                format!("{}{}", a[g].label, QUAL[q]),
                if cols == 4 { 32 } else { 19 },
                c,
            );
        }
        if chart.is_empty() {
            d.center(
                280,
                254,
                941,
                88,
                "Añade tus acordes por grado, hasta 24 compases.",
                21,
                DIM,
            )
        }
        if ix < 4 {
            d.para(284, 409, 935, 56, self.c.band[ix][2], 17, DIM);
        }
        if ix == 4 {
            d.select(257, 487, 203, format!("Grado {}", self.idx[22] + 1), "deg");
            d.select(477, 487, 186, QUAL[self.idx[23]], "quality");
            d.btn(681, 487, 212, 42, "Añadir", ("plan", 1), GREEN);
            d.btn(907, 487, 312, 42, "Quitar último", ("plan", -1), SUB)
        } else {
            d.t(259, 498, 957, feel[4], 18, ICE, false)
        }
        for (i, n) in ["Bajo guía", "Batería", "Teclas"].iter().enumerate() {
            let x = 257 + i as i32 * 333;
            d.t(x, 558, 311, n, 17, FG, true);
            adjust(d, x, 591, 317, self.mix[i], "mix", i as i32 + 1)
        }
        d.btn(
            257,
            678,
            281,
            55,
            if self.playing("band") {
                "Detener banda"
            } else {
                "Tocar con la banda"
            },
            ("band", 0),
            GREEN,
        );
        if self.study.band_training {
            d.btn(
                552,
                677,
                391,
                55,
                "Marcar cierre · Espacio",
                ("close_band", 0),
                ICE,
            );
            d.btn(955, 677, 279, 55, "Salir del reto", ("end_band", 0), SUB);
            d.label(257,740,980,44,"Marca el 1 al volver. Retira la guía gradualmente. Al cerrar a tiempo se desbloquea el cambio de tono.",16,DIM,500);
        } else {
            for i in 0..2 {
                let g = crate::studio::guides(&a, i);
                d.btn(
                    550 + i as i32 * 221,
                    678,
                    211,
                    55,
                    format!(
                        "{}  ·  {} {} {}",
                        ["3–7–3", "7–3–7"][i],
                        g[0].0,
                        g[1].0,
                        g[2].0
                    ),
                    ("voices", i as i32),
                    if self.study.practice_voice == i {
                        ICE
                    } else {
                        SUB
                    },
                );
            }
            d.btn(
                995,
                678,
                247,
                55,
                "Reto · menos bajo",
                ("fade_band", 0),
                LILAC,
            );
            d.label(258,739,982,47,"Voces guía del ii–V–I mayor en el tono elegido. Escucha ambas líneas antes de retirar el bajo.",17,DIM,500);
        }
        if self.study.band_training {
            d.btn(1004, 545, 232, 39, "Menos guía", ("fade_band", 0), LILAC);
        }
    }
    fn rhythm_ui(&self, d: &mut Canvas) {
        let row = &self.c.rhythms[self.idx[10]];
        let playing = self.playing("rhythm");
        let b = self.beat();
        d.select(257, 115, 296, row[0], "rhythmkind");
        d.para(580, 114, 657, 85, row[2], 18, DIM);
        d.card(257, 207, 985, 333);
        let parts = if self.idx[10] == 4 { 3 } else { 2 };
        let set = nums(row[1]);
        d.center(
            282,
            235,
            934,
            40,
            if !playing {
                "Cuatro clics de entrada".into()
            } else if b < 0. {
                format!("Entra en {}", (-b).ceil())
            } else {
                format!("Compás {} de 4", (b / 4.) as i32 + 1)
            },
            24,
            FG,
        );
        for i in 0..4 * parts {
            let t = i as f32 / parts as f32;
            let on = set.iter().any(|v| (*v - t).abs() < 0.01);
            let x = 308 + 936 * i / (parts * 4);
            let active = playing && (b.rem_euclid(4.) * parts as f32) as i32 == i;
            let color = if active {
                SUN
            } else if on {
                GREEN
            } else {
                EDGE
            };
            d.rect(x, 317, 880 / (4 * parts), 72, 12, color);
            d.center(
                x,
                317,
                880 / (4 * parts),
                72,
                if i % parts == 0 {
                    (i / parts + 1).to_string()
                } else if parts == 2 {
                    "y".into()
                } else {
                    "·".into()
                },
                23,
                if active || on { INK } else { DIM },
            );
        }
        if playing {
            d.bar(307, 436, 903, b.max(0.) / 16., ICE)
        }
        d.center(
            280,
            467,
            940,
            38,
            if playing {
                format!("{} toques", self.taps.len())
            } else {
                self.score.clone()
            },
            19,
            ICE,
        );
        d.btn(
            257,
            577,
            284,
            82,
            if playing { "Cancelar" } else { "Empezar" },
            ("rhythm", 0),
            GREEN,
        );
        d.btn(
            560,
            577,
            682,
            82,
            "Marcar pulso     /     Espacio",
            ("tap", 0),
            LILAC,
        );
        d.para(257,702,964,70,"Marca solo las casillas encendidas. Usa Espacio o el botón. El resultado mide tus toques y puede incluir la latencia de audio.",18,DIM);
    }
    fn mic_ui(&self, d: &mut Canvas) {
        if self.vault.details {
            self.take_details(d);
            return;
        }
        let listening = self.mic.is_some();
        let slot = self.idx[12];
        d.chrome(257, 132, |d| {
            d.label(
                235,
                -19,
                340,
                38,
                if self.line.title.is_empty() {
                    "Frase del curso"
                } else {
                    &self.line.title
                },
                17,
                FG,
                600,
            );
        });
        d.chrome(1242, 132, |d| {
            d.btn(
                -169,
                -18,
                169,
                36,
                if self.playing("line") {
                    "Detener modelo"
                } else {
                    "Escuchar modelo"
                },
                ("line", 0),
                GREEN,
            );
        });
        let (annotated, start) = self.annotated();
        staff(
            d,
            &annotated,
            257,
            175,
            985,
            166,
            self.note_index(),
            self.hidden,
            self.tabs,
            self.abc(),
            self.strings(),
            start,
        );
        d.select(
            257,
            357,
            495,
            self.devices
                .get(self.idx[11])
                .map(String::as_str)
                .unwrap_or("Predeterminado"),
            "device",
        );
        d.btn(
            770,
            357,
            215,
            42,
            if listening {
                "Desconectar"
            } else {
                "Activar afinador"
            },
            ("tune", 0),
            on(listening),
        );
        d.btn(1000, 357, 242, 42, "Con entrada", ("line", 1), SUB);
        d.card(257, 417, 985, 142);
        let (m, cents) = self.pitch.unwrap_or((0, 0.));
        let c = if cents.abs() < 5. { GREEN } else { SUN };
        d.center(
            270,
            427,
            238,
            59,
            if m == 0 {
                "—".into()
            } else {
                format!("{}{}", note(m, self.abc()), m / 12 - 1)
            },
            42,
            c,
        );
        d.center(
            270,
            486,
            238,
            28,
            if m == 0 {
                "Afinador".to_string()
            } else {
                format!("{:+.0} cents", cents)
            },
            18,
            DIM,
        );
        d.bar(300, 528, 178, self.peak, GREEN);
        for i in -10i32..=10 {
            let x = 867 + i * 29;
            d.rect(
                x,
                476,
                2,
                if i % 5 == 0 { 31 } else { 16 },
                1,
                if i == 0 { GREEN } else { EDGE },
            );
        }
        if m > 0 {
            d.rect(864 + (self.needle * 5.8) as i32, 469, 7, 43, 4, c)
        }
        d.t(573, 516, 173, "Grave", 16, DIM, false);
        d.center(780, 514, 174, 24, "Afinado", 16, GREEN);
        d.t(1115, 516, 93, "Agudo", 16, DIM, false);
        d.center(
            540,
            430,
            660,
            32,
            if let Some(m) = &self.mic {
                if self.calibrating {
                    if self.beat() < 0. {
                        "Prepárate para tocar La".into()
                    } else {
                        format!("Toca La     {} / 8", (self.beat() as usize + 1).min(8))
                    }
                } else if self.live {
                    format!(
                        "Grabando   ·   {:.1} / 95 s",
                        m.data.len() as f32 / RATE as f32
                    )
                } else {
                    crate::takes::signal(self.peak).into()
                }
            } else {
                if self.monitor.ready {
                    if self.monitor.limiting {
                        "Picos fuertes   ·   Si el rojo persiste, baja con −".into()
                    } else {
                        crate::takes::signal(self.monitor.input_peak()).into()
                    }
                } else {
                    if crate::takes::short_notes(&self.line, self.bpm()) {
                        "Notas breves · solo se calificará el ritmo".into()
                    } else {
                        "Activa el afinador para comprobar la señal".into()
                    }
                }
            },
            18,
            FG,
        );
        for i in 0..2 {
            d.btn(
                257 + i * 135,
                577,
                124,
                45,
                format!("Toma {}", if i == 0 { "A" } else { "B" }),
                ("slot", i),
                on(slot == i as usize),
            )
        }
        d.btn(
            529,
            577,
            183,
            45,
            if listening { "Detener" } else { "Grabar" },
            ("rec", 0),
            RED,
        );
        d.btn(725, 577, 182, 45, "Reproducir", ("take", 0), SUB);
        d.btn(922, 577, 141, 45, "Bucle", ("repeat", 0), on(self.repeat));
        d.btn(1077, 577, 165, 45, "Guardar WAV", ("wav", 0), SUB);
        let data = &self.takes[slot];
        d.rect(257, 639, 985, 61, 15, PANEL);
        if !data.is_empty() {
            for (i, s) in data.chunks(data.len().div_ceil(300)).enumerate() {
                let a = s.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) as i32 * 23 / 32768;
                d.rect(295 + i as i32 * 3, 668 - a, 2, a * 2 + 2, 1, ICE)
            }
        } else {
            d.center(
                269,
                644,
                957,
                50,
                "Usa auriculares. Pulsa Grabar y entra después de un compás de clics.",
                17,
                DIM,
            )
        }
        d.label(
            257,
            704,
            983,
            34,
            &if self.reported.is_empty() && self.monitor.ready {
                format!(
                    "{}  ·  {}",
                    self.monitor.profile(),
                    self.monitor
                        .gaps_per_min()
                        .map(|v| format!("{v:.1} cortes/min"))
                        .unwrap_or_default()
                )
            } else if !data.is_empty() {
                format!("{} · {}", self.storage_label(slot), self.reported)
            } else {
                self.reported.clone()
            },
            16,
            ICE,
            600,
        );
        d.btn(257, 743, 220, 39, "Calibrar · 8 negras", ("cal", 0), LILAC);
        d.btn(
            489,
            743,
            228,
            39,
            format!("Restablecer · {} ms", self.p["lab"]["cal"].n()),
            ("clearcal", 0),
            SUB,
        );
        d.btn(731, 743, 245, 39, "Detalles A/B", ("details", 0), ICE);
        d.btn(988, 743, 254, 39, "Guardar todo", ("save_all", 0), SUB);
    }
    fn selector(&self, d: &mut Canvas) {
        let open = self.menu.is_some();
        if open {
            d.hit(0, 0, 1280, SCREEN_H, ("choose", -1));
        }
        d.chrome(257, 132, |d| {
            let hot = d.hit(0, -18, 216, 36, ("menu", 0));
            if open || hot {
                d.rect(-4, -22, 224, 44, 12, 0xbbabfc);
                d.rect(-2, -20, 220, 40, 10, BG)
            }
            d.rect(0, -18, 216, 36, 9, 0x46464c);
            d.rect(1, -17, 214, 34, 8, 0x222326);
            d.label(14, -18, 165, 36, EXERCISES[0], 15, FG, 400);
            d.line(186, -2, 191, 3, 1.7, DIM);
            d.line(191, 3, 196, -2, 1.7, DIM);
            if let Some(row) = self.menu {
                d.rect(0, 23, 216, 233, 5, 0x65666a);
                d.rect(1, 24, 214, 231, 4, 0x222326);
                for (i, label) in EXERCISES.iter().enumerate() {
                    let y = 24 + i as i32 * 33;
                    d.hit(0, y, 216, 33, ("choose", i as i32));
                    *d.labels.last_mut().unwrap() = label.to_string();
                    if i == row {
                        d.rect(1, y, 214, 33, 3, 0xc6c6c6);
                    }
                    d.label(
                        14,
                        y,
                        197,
                        33,
                        label,
                        15,
                        if i == row { BG } else { FG },
                        400,
                    );
                }
            }
        });
    }
    fn fx_ui(&self, d: &mut Canvas) {
        d.t(257, 107, 967, "Sonido del bajo virtual", 29, FG, true);
        for (i, s) in FX.iter().enumerate() {
            let x = 257 + i as i32 * 333;
            let c = [LILAC, ICE, SUN][i];
            d.card(x, 175, 317, 248);
            d.t(x + 22, 196, 280, s, 21, c, true);
            d.dot(x + 266, 216, 12, 12, if self.fx[i] > 0 { c } else { EDGE });
            d.fit(x + 156, 289, |d| {
                d.dot(x + 156, 289, 88, 88, SUB);
                let a = (self.fx[i] as f32 / 100. - 0.5) * 4.7;
                d.line(
                    x + 156,
                    289,
                    x + 156 + (a.sin() * 36.) as i32,
                    289 - (a.cos() * 36.) as i32,
                    4.,
                    c,
                );
            });
            adjust(d, x + 23, 350, 269, self.fx[i], "fx", i as i32 + 1)
        }
        d.btn(257, 448, 196, 44, "Probar sonido", ("line", 0), GREEN);
        d.t(
            474,
            457,
            760,
            "Ajusta la intensidad. El valor cero apaga el efecto.",
            17,
            DIM,
            false,
        );
        d.t(257, 525, 468, "Control por pedal MIDI", 24, FG, true);
        d.select(
            721,
            516,
            256,
            if self.midi_count == 0 {
                "Sin entradas".into()
            } else {
                format!("Dispositivo {}", self.idx[14] + 1)
            },
            "mdev",
        );
        d.btn(
            993,
            516,
            249,
            42,
            if self.midi.is_some() {
                "Desconectar"
            } else {
                "Conectar MIDI"
            },
            ("midi", 0),
            on(self.midi.is_some()),
        );
        for (i, n) in ["Reproducir", "Metrónomo", "Detener"].iter().enumerate() {
            let c = &self.p["cc"][&i.to_string()];
            d.btn(
                257 + i as i32 * 333,
                598,
                317,
                56,
                format!(
                    "{}   ·   {}",
                    n,
                    if self.learn == Some(i) {
                        "Pulsa el pedal".into()
                    } else if matches!(c, V::N(_)) {
                        format!("CC {}", c.n())
                    } else {
                        "Asignar".into()
                    }
                ),
                ("learn", i as i32),
                if self.learn == Some(i) { GREEN } else { SUB },
            )
        }
        d.para(257,686,954,85,"Conecta tu pedalera, elige una acción y pisa un interruptor que envíe un mensaje CC de 64 o más. Pulso solo recibe mensajes. Tus presets se conservan.",18,DIM);
    }

    fn settings_ui(&self, d: &mut Canvas) {
        d.card(257, 110, 985, 375);
        for (i, l) in [
            "Cuerdas del bajo",
            "Nombres de notas",
            "Volumen de práctica",
            "Meta diaria",
            "Reducir movimiento",
        ]
        .iter()
        .enumerate()
        {
            d.t(285, 141 + i as i32 * 67, 409, l, 19, FG, true)
        }
        for i in 0..3 {
            d.btn(
                766 + i * 151,
                134,
                139,
                42,
                format!("{}", i + 4),
                ("strings", i + 4),
                on(self.strings() == i + 4),
            )
        }
        d.btn(
            766,
            201,
            441,
            42,
            if self.abc() {
                "C   D   E   F   G   A   B"
            } else {
                "Do   Re   Mi   Fa   Sol   La   Si"
            },
            ("language", 0),
            SUB,
        );
        d.select(766, 268, 441, format!("{} %", self.p["volume"].n()), "vol");
        d.select(
            766,
            335,
            441,
            format!("{} minutos", self.p["goal"].n()),
            "goal",
        );
        d.btn(
            766,
            402,
            441,
            42,
            if self.p["reduce"].yes() {
                "Activado"
            } else {
                "Desactivado"
            },
            ("reduce", 0),
            on(self.p["reduce"].yes()),
        );
        self.update_controls(d);
        d.btn(
            257,
            638,
            449,
            46,
            if self.vault.recover {
                "Recuperación de tomas · Activa"
            } else {
                "Recuperación de tomas · Apagada"
            },
            ("recover", 0),
            if self.vault.recover { GREEN } else { SUB },
        );
        d.para(724,635,504,73,"Si la activas, Pulso guarda copias de audio solo en este PC. Desactivarla conserva las copias existentes.",16,DIM);
        d.btn(1065, 725, 177, 50, "Audio", ("go", 11), SUB);
        d.btn(257, 725, 272, 50, "Importar progreso", ("import", 0), LILAC);
        d.btn(544, 725, 265, 50, "Exportar copia", ("export", 0), SUB);
        d.btn(825, 725, 225, 50, "Licencia MIT", ("license", 0), SUB);
    }
    fn progress_ui(&self, d: &mut Canvas) {
        let done = self.p["done"].count();
        let total = self.p["answers"].n();
        let correct = self.p["correct"].n();
        let accuracy = if total > 0 {
            format!("{:.0} %", 100. * correct as f32 / total as f32)
        } else {
            "—".into()
        };
        let mastered = (0..240)
            .filter(|i| self.p["lab"]["steps"][&i.to_string()]["mastered"].yes())
            .count();
        for (i, (s, t)) in [
            ("Pruebas de ruta", format!("{done} / 24")),
            ("Lecciones dominadas", format!("{mastered} / 240")),
            ("Aciertos", accuracy),
            (
                "Hoy",
                format!("{} min", self.p["seconds"][&date()].n() / 60),
            ),
        ]
        .iter()
        .enumerate()
        {
            let x = 257 + 250 * i as i32;
            d.card(x, 108, 235, 114);
            d.t(x + 20, 124, 192, s, 16, DIM, true);
            d.t(x + 20, 157, 200, t, 30, [GREEN, ICE, SUN, LILAC][i], true);
            if i < 3 {
                let ratio = match i {
                    0 => done as f32 / 24.,
                    1 => mastered as f32 / 240.,
                    _ => correct as f32 / total.max(1) as f32,
                };
                d.bar(x + 20, 201, 194, ratio, [GREEN, ICE, SUN][i]);
            } else {
                d.t(
                    x + 13,
                    196,
                    212,
                    format!(
                        "Escucha {} min  ·  Pausa {} min",
                        self.p["listening"][&date()].n() / 60,
                        self.p["idle"][&date()].n() / 60
                    ),
                    13,
                    DIM,
                    false,
                );
            }
        }
        d.card(257, 246, 481, 397);
        d.t(279, 264, 421, "Últimas rondas", 22, FG, true);
        let runs = self.p["sessions"].arr();
        if runs.is_empty() {
            d.fit(497, 382, |d| {
                d.dot(497, 382, 82, 82, mix(PANEL, ICE, 0.09));
                for (i, level) in [12, 22, 16, 34].into_iter().enumerate() {
                    let height = (level as f32 * ease(d.reveal)).round() as i32;
                    d.rect(479 + i as i32 * 10, 397 - height, 6, height, 3, ICE);
                }
            });
            d.center(284, 449, 426, 33, "Aún no hay rondas", 21, FG);
            d.center(
                282,
                490,
                430,
                29,
                "Completa una para ver tus aciertos",
                17,
                DIM,
            );
            d.center(282, 518, 430, 29, "y tu tiempo de respuesta.", 17, DIM);
        }
        for (i, r) in runs.iter().take(6).enumerate() {
            let y = 318 + i as i32 * 50;
            d.t(280, y, 204, r["name"].s(), 17, FG, false);
            d.t(
                490,
                y,
                90,
                if r["name"].s() == "Autoevaluación" {
                    "Sin nota".into()
                } else {
                    format!("{} / {}", r["score"].n(), r["total"].n())
                },
                17,
                GREEN,
                true,
            );
            d.t(
                588,
                y,
                144,
                if r["ms"].n() == 0 && r["timed"].n() == 0 {
                    "Sin medición".into()
                } else {
                    format!(
                        "{} {} ms",
                        if r["metric"].s() == "beat" {
                            "Error"
                        } else {
                            "Resp."
                        },
                        r["ms"].n()
                    )
                },
                14,
                DIM,
                false,
            )
        }
        d.card(758, 246, 484, 397);
        d.t(780, 264, 430, "Bitácora", 22, FG, true);
        if let Some(s) = &self.journal {
            d.rect(780, 311, 435, 231, 12, BG);
            d.para(798, 328, 394, 195, format!("{s}│"), 18, FG);
            d.btn(780, 564, 179, 45, "Guardar", ("commit", 0), GREEN);
            d.btn(973, 564, 175, 45, "Cancelar", ("back", 0), SUB)
        } else {
            let j = self.p["journal"].arr();
            if let Some(entry) = j.get(self.idx[13]) {
                d.select(
                    780,
                    317,
                    425,
                    format!("{}   ·   {} BPM", entry["day"].s(), entry["bpm"].n()),
                    "journalpage",
                );
                d.para(782, 380, 424, 166, entry["text"].s(), 18, FG);
            } else {
                d.fit(1000, 382, |d| {
                    d.dot(1000, 382, 82, 82, mix(PANEL, LILAC, 0.09));
                    for (i, len) in [36, 36, 24].into_iter().enumerate() {
                        let w =
                            (len as f32 * ease((d.reveal - i as f32 * 0.18) / 0.64)).round() as i32;
                        d.rect(982, 368 + i as i32 * 12, w, 4, 2, LILAC);
                    }
                });
                d.center(782, 449, 436, 33, "¿Qué lograste tocar hoy?", 21, FG);
                d.center(
                    782,
                    490,
                    436,
                    29,
                    "Anota un avance y tu próxima meta.",
                    17,
                    DIM,
                );
            }
            d.btn(
                if j.is_empty() { 880 } else { 780 },
                563,
                240,
                46,
                "Escribir una nota",
                ("journal", 0),
                LILAC,
            )
        }
        let due = self.due().len();
        d.btn(
            257,
            681,
            309,
            54,
            if due == 0 {
                "Quiz rápido   ·   10 preguntas".into()
            } else {
                format!("Repasar pendientes   ·   {due}")
            },
            if due == 0 { ("begin", 3) } else { ("begin", 5) },
            GREEN,
        );
        d.btn(580, 681, 319, 54, "Exportar métricas", ("metrics", 0), SUB);
        if let Some(v) = self.p["attemptsV2"].arr().last() {
            let skill = v["skill"].n().to_string();
            let n = &self.p["skillCounts"][&skill];
            d.label(257,746,712,42,&format!("Última habilidad   ·   {} libres    {} asistidos    {} errores    {} fuera de tiempo",n["0"].n(),n["1"].n(),n["2"].n(),n["3"].n()),16,DIM,500);
        }
        d.btn(
            978,
            746,
            264,
            40,
            "Revisar tarjetas antiguas",
            ("revalidate", 0),
            SUB,
        );
        d.btn(914, 681, 328, 54, "Exportar progreso", ("export", 0), SUB)
    }
    fn round_ui(&self, d: &mut Canvas, r: &Round) {
        let q = &r.q;
        let n = self.elapsed_ms();
        let flash = FLASH[self.idx[20]];
        let limit = LIMIT[self.idx[19]];
        let masked = r.kind == 0
            && !r.assisted
            && flash > 0
            && n >= flash
            && r.answer.is_none()
            && q.audio.is_empty();
        d.t(
            257,
            112,
            740,
            format!(
                "{}    /    {}       ·       {} aciertos",
                if r.finished { r.count } else { r.i + 1 },
                r.count,
                r.points
            ),
            21,
            FG,
            true,
        );
        d.btn(1063, 104, 179, 42, "Salir de la ronda", ("back", 0), SUB);
        d.bar(257, 169, 985, r.i as f32 / r.count as f32, GREEN);
        d.card(257, 203, 985, 554);
        if r.finished {
            d.center(
                286,
                246,
                923,
                40,
                if r.kind == 0 && self.p["mental"].yes() {
                    "AUTOEVALUACIÓN · SIN PUNTOS"
                } else {
                    "RONDA COMPLETADA"
                },
                18,
                DIM,
            );
            d.center(
                286,
                300,
                923,
                106,
                if r.kind == 0 && self.p["mental"].yes() {
                    format!("{} repasadas", r.count)
                } else {
                    format!("{} / {}", r.points, r.count)
                },
                74,
                GREEN,
            );
            d.center(
                286,
                425,
                923,
                44,
                if r.times.is_empty() {
                    "Vuelve a intentarlo sin límite de tiempo.".to_string()
                } else {
                    format!("Mediana de aciertos     {} ms", median(&r.times))
                },
                22,
                FG,
            );
            d.center(
                286,
                495,
                923,
                65,
                if r.kind == 1 && r.points == 2 {
                    if self.p["done"].count() == 24 {
                        "¡Terminaste los 24 quizzes! Revisa tu ejecución en Taller."
                    } else {
                        "¡Quiz superado! Puedes continuar o volver a tocar esta lección."
                    }
                } else if r.kind == 1 {
                    "Repasa el ejemplo y vuelve a intentarlo. Para avanzar necesitas dos aciertos."
                } else if r.points == r.count {
                    "Prueba el mismo reto en otra tonalidad y vuelve mañana sin pistas."
                } else {
                    "Vuelve al ejemplo y explica tus errores en voz alta."
                },
                19,
                DIM,
            );
            d.btn(437, 614, 273, 58, "Repetir ronda", ("begin", r.kind), SUB);
            d.btn(
                729,
                614,
                298,
                58,
                if r.kind == 1 && r.points == 2 && self.p["done"].count() < 24 {
                    "Siguiente lección"
                } else {
                    "Volver"
                },
                if r.kind == 1 && r.points == 2 && self.p["done"].count() < 24 {
                    ("continue", 0)
                } else {
                    ("back", 0)
                },
                GREEN,
            );
            return;
        }
        d.center(
            271,
            218,
            951,
            60,
            if masked && q.sig.is_none() {
                "Recuerda la pista"
            } else {
                &q.ask
            },
            if q.ask.chars().count() > 57 { 21 } else { 26 },
            FG,
        );
        if masked {
            d.center(287, 289, 920, 134, "•   •   •", 42, DIM)
        } else if let Some(f) = q.sig {
            signature(d, 509, 284, 480, 130, f, 1.)
        } else if let Some(m) = q.staff {
            staff(
                d,
                &Line::new(vec![m]),
                504,
                284,
                490,
                140,
                0,
                true,
                false,
                self.abc(),
                self.strings(),
                0,
            )
        } else if !q.audio.is_empty() {
            d.btn(628, 327, 245, 54, "Escuchar de nuevo", ("replay", 0), ICE)
        } else {
            d.center(
                288,
                294,
                920,
                110,
                if r.mental {
                    "Piensa en la respuesta"
                } else {
                    "Elige una respuesta"
                },
                21,
                DIM,
            )
        }
        if r.kind == 0 && !r.mental && limit > 0 && r.answer.is_none() {
            d.rect(
                303,
                444,
                (890. * (1. - (n as f32 / limit as f32).min(1.))) as i32,
                5,
                3,
                SUN,
            )
        }
        if r.mental && r.answer.is_none() {
            d.center(
                298,
                490,
                907,
                50,
                "Di la respuesta en voz alta antes de comprobarla.",
                21,
                FG,
            );
            d.btn(
                540,
                555,
                410,
                54,
                "Revelar · sin puntuación",
                ("reveal", 0),
                LILAC,
            );
            return;
        }
        for (j, s) in q.opts.iter().enumerate() {
            let c = if r.answer.is_some() && q.right == j {
                GREEN
            } else if r.answer == Some(j as i32) {
                RED
            } else {
                SUB
            };
            d.btn(
                286 + j as i32 % 2 * 469,
                467 + j as i32 / 2 * 69,
                454,
                57,
                format!("{}     {}", j + 1, s),
                ("ans", j as i32),
                c,
            )
        }
        if let Some(v) = r.answer {
            let ok = v == q.right as i32;
            d.t(
                286,
                610,
                660,
                format!(
                    "{}    ·    {} ms",
                    if v == -2 {
                        "Autoevaluación · sin puntuación"
                    } else if ok && r.assisted {
                        "Acierto con ayuda · vuelve sin pista"
                    } else if ok {
                        "¡Correcto!"
                    } else if v < 0 {
                        "Se acabó el tiempo"
                    } else {
                        "Revisa la respuesta verde"
                    },
                    r.elapsed
                ),
                19,
                if ok { GREEN } else { SUN },
                true,
            );
            d.para(286, 650, 658, 95, &q.why, 17, FG);
            d.btn(
                973,
                644,
                234,
                56,
                if r.i + 1 == r.count {
                    "Ver resultado"
                } else {
                    "Siguiente   →"
                },
                ("next", 0),
                GREEN,
            )
        } else {
            d.btn(
                286,
                629,
                286,
                49,
                "Responder de memoria",
                ("mental", 0),
                SUB,
            );
            d.btn(
                586,
                629,
                267,
                49,
                if r.assisted {
                    "Con ayuda"
                } else {
                    "Pedir pista"
                },
                ("cue", 0),
                if r.assisted { LILAC } else { SUB },
            );
            d.center(
                867,
                625,
                330,
                53,
                if r.kind == 0 && self.idx[18] == 5 {
                    "Ensayo dirigido"
                } else {
                    "1 – 4 para responder"
                },
                17,
                DIM,
            );
            if r.assisted {
                d.label(286, 686, 920, 54, &q.why, 16, ICE, 500);
            }
        }
    }
}
fn adjust(d: &mut Canvas, x: i32, y: i32, w: i32, v: i32, k: &'static str, j: i32) {
    d.btn(x, y, 45, 42, "−", (k, -j), SUB);
    d.center(x + 56, y, w - 112, 26, format!("{v} %"), 16, FG);
    d.bar(x + 58, y + 32, w - 116, v as f32 / 100., GREEN);
    d.btn(x + w - 45, y, 45, 42, "+", (k, j), SUB)
}
