//! Practice surfaces rendered directly by the Windows canvas.
use crate::{
    app::App,
    draw::*,
    games::{Stage::*, *},
    music::note,
    visual::{clef, step},
};

const TINT: [u32; 5] = [GREEN, ICE, LILAC, SUN, 0xff9eb4];
const PITCH: u32 = 0x16754e;
const DESCRIPTIONS: [&str; 5] = [
    "Lee la nota y toca su cuerda al aire.",
    "Encuentra la posición en la zona.",
    "Escucha, recuerda y repite.",
    "Une cada nota con su nombre.",
    "Sigue el clic durante 12 pulsos.",
];
const HARD: [&str; 5] = [
    "Atrapa cada nota antes de que llegue al borde.",
    "Busca también bemoles a contrarreloj.",
    "Repite hasta siete sonidos.",
    "Empareja con la otra notación.",
    "Mantén el pulso sin algunos clics.",
];

fn badge(d: &mut Canvas, x: i32, y: i32, k: usize, c: u32, bg: u32) {
    d.fit(x, y, |d| {
        let shade = mix(bg, c, 0.37);
        match k {
            FLY => {
                for i in -2..=2 {
                    d.line(x - 55, y + i * 11, x + 55, y + i * 11, 1.5, shade);
                }
                for (dx, dy) in [(-30, 16), (0, 5), (31, -12)] {
                    d.dot(x + dx, y + dy, 16, 13, c);
                    d.line(x + dx + 7, y + dy, x + dx + 7, y + dy - 30, 3., c);
                }
            }
            MAP => {
                for i in -2..=2 {
                    d.line(
                        x + i * 25,
                        y - 31,
                        x + i * 25,
                        y + 31,
                        if i == -2 { 4. } else { 1.8 },
                        shade,
                    )
                }
                for i in 0..4 {
                    d.line(x - 53, y - 24 + i * 16, x + 53, y - 24 + i * 16, 2., shade)
                }
                for (dx, dy) in [(-37, 24), (-12, -8), (13, 8), (38, -24)] {
                    d.dot(x + dx, y + dy, 13, 13, c);
                }
            }
            ECHO => {
                for (i, h) in [8, 20, 45, 26, 14, 42, 69, 38, 18, 32, 10]
                    .into_iter()
                    .enumerate()
                {
                    d.rect(
                        x - 53 + i as i32 * 10,
                        y - h / 2,
                        6,
                        h,
                        3,
                        if i < 4 { shade } else { c },
                    )
                }
            }
            PAIRS => {
                for (a, b) in [(-38, -15), (-7, -29)] {
                    d.rect(x + a - 3, y + b - 3, 50, 63, 11, bg);
                    d.rect(x + a, y + b, 44, 57, 9, if a < -10 { shade } else { c });
                    d.dot(x + a + 19, y + b + 35, 14, 11, bg);
                    d.line(x + a + 25, y + b + 35, x + a + 25, y + b + 13, 3., bg);
                }
            }
            _ => {
                for r in [35, 25, 13] {
                    d.dot(x, y, r * 2, r * 2, if r == 35 { shade } else { c });
                    if r > 13 {
                        d.dot(x, y, r * 2 - 5, r * 2 - 5, bg);
                    }
                }
                for u in [-1, 1] {
                    d.line(x + u * 41, y, x + u * 55, y, 3., c);
                }
            }
        }
    });
}

impl App {
    pub fn games_header(&self, d: &mut Canvas, g: &Game, x: i32) {
        if g.kind == HUB {
            d.rect(x, -17, 137, 34, 10, SUB);
            d.btn(x, -17, 32, 34, "−", ("tempo", -1), SUB);
            d.center(
                x + 31,
                -17,
                75,
                34,
                format!("{} BPM", self.bpm().clamp(40, 160)),
                14,
                FG,
            );
            d.btn(x + 105, -17, 32, 34, "+", ("tempo", 1), SUB);
            d.center(
                x + 141,
                -17,
                110,
                34,
                format!("{} cuerdas", g.tuning.len()),
                15,
                DIM,
            );
        } else {
            if g.stage != Done {
                if matches!(g.stage, Good | Miss) {
                    d.btn(x, -17, 130, 34, "Siguiente", ("g_next", 0), SUB);
                } else {
                    d.btn(
                        x,
                        -17,
                        130,
                        34,
                        if g.stage == Paused {
                            "Continuar"
                        } else {
                            "Pausa  ·  P"
                        },
                        ("g_pause", 0),
                        SUB,
                    );
                }
            }
            d.btn(x + 137, -17, 110, 34, "5 juegos", ("g_hub", 0), SUB);
        }
        d.btn(x + 254, -17, 116, 34, "Mi lección", ("g_exit", 0), SUB);
    }
    fn game_lobby(&self, d: &mut Canvas, g: &Game) {
        d.t(
            258,
            101,
            655,
            "MI RUTA    /    PRIMER CONTACTO",
            15,
            GREEN,
            true,
        );
        d.t(256, 128, 615, "Juega con tu bajo", 37, FG, true);
        d.rect(916, 118, 326, 52, 15, PANEL);
        for (i, t) in ["Aprender", "Reto rápido"].iter().enumerate() {
            d.btn(
                922 + i as i32 * 159,
                124,
                155,
                40,
                t,
                ("g_mode", i as i32),
                if g.fast == (i == 1) { GREEN } else { PANEL },
            );
        }
        d.t(
            258,
            185,
            978,
            if g.fast {
                "Sube la dificultad. Conserva tu racha y supera tu mejor puntuación."
            } else {
                "Empieza por el juego recomendado. Usa el ratón, el teclado o tu bajo con la HX."
            },
            18,
            DIM,
            false,
        );
        let suggested = SUGGEST[self.idx[1].min(3)];
        for i in 0..5 {
            let top = i < 2;
            let (x, y, w, h) = if top {
                (257 + i as i32 * 500, 237, 485, 223)
            } else {
                (257 + (i - 2) as i32 * 334, 476, 317, 235)
            };
            let hot = d.hit(x, y, w, h, ("g_play", i as i32));
            let tone = TINT[i];
            let hero = i == suggested;
            let bg = if hero { tone } else { mix(PANEL, tone, 0.038) };
            let bg = if hot {
                mix(bg, if d.press { INK } else { FG }, 0.1)
            } else {
                bg
            };
            let fg = if hero { INK } else { FG };
            let sub = if hero { mix(INK, bg, 0.16) } else { DIM };
            let accent = if hero { INK } else { tone };
            d.rect(
                x,
                y,
                w,
                h,
                21,
                if hot { accent } else { mix(bg, accent, 0.17) },
            );
            d.rect(x + 2, y + 2, w - 4, h - 4, 19, bg);
            let num = x + 22;
            d.rect(num, y + 21, 34, 29, 9, accent);
            d.center(
                num,
                y + 21,
                34,
                29,
                format!("0{}", i + 1),
                15,
                if hero { bg } else { INK },
            );
            d.label(
                num + 46,
                y + 21,
                w - 135,
                29,
                if hero {
                    "RECOMENDADO"
                } else {
                    ["LECTURA", "POSICIÓN", "OÍDO", "MEMORIA", "RITMO"][i]
                },
                14,
                accent,
                700,
            );
            badge(
                d,
                x + w - if top { 87 } else { 77 },
                y + if top { 78 } else { 67 },
                i,
                accent,
                bg,
            );
            d.t(
                num,
                y + if top { 69 } else { 104 },
                w - if top { 185 } else { 40 },
                NAMES[i],
                if top { 29 } else { 25 },
                fg,
                true,
            );
            d.t(
                num,
                y + if top { 122 } else { 144 },
                w - 36,
                if g.fast { HARD[i] } else { DESCRIPTIONS[i] },
                if top { 17 } else { 16 },
                sub,
                false,
            );
            let zone = self.p["gameZone"].n().clamp(0, 8) / 4 * 4;
            let saved = &self.p["firstGames"]
                [&game_id(g.tuning.len(), g.fast, i, zone, self.p["blindEcho"].yes())];
            let score = if saved["played"].n() > 0 {
                format!("Récord  ·  {} pts", saved["best"].n())
            } else {
                [
                    "Cuerdas al aire",
                    ["Trastes 0 a 4", "Trastes 5 a 8", "Trastes 9 a 12"][zone as usize / 4],
                    "Secuencia creciente",
                    "Dos filas",
                    "Tres compases",
                ][i]
                    .to_string()
            };
            d.label(num, y + h - 54, w - 149, 34, &score, 15, sub, 600);
            d.rect(
                x + w - 117,
                y + h - 56,
                96,
                36,
                11,
                if hero || hot {
                    accent
                } else {
                    mix(bg, accent, 0.14)
                },
            );
            d.center(
                x + w - 117,
                y + h - 56,
                96,
                36,
                "Jugar  →",
                16,
                if hero {
                    bg
                } else if hot {
                    INK
                } else {
                    accent
                },
            );
        }
        let zone = self.p["gameZone"].n().clamp(0, 8) / 4 * 4;
        d.btn(
            257,
            730,
            295,
            43,
            format!(
                "Trastes   ·   {} a {}",
                zone + i32::from(zone > 0),
                zone + 4
            ),
            ("g_zone", 0),
            SUB,
        );
        d.btn(
            564,
            730,
            294,
            43,
            if self.p["blindEcho"].yes() {
                "Eco   ·   Solo oído"
            } else {
                "Eco   ·   Con luces"
            },
            ("g_blind", 0),
            SUB,
        );
        d.btn(
            870,
            730,
            372,
            43,
            if g.fast {
                if self.p["slowMiss"].yes() {
                    "Errores   ·   3,5 segundos"
                } else {
                    "Errores   ·   Breves"
                }
            } else if self.p["autoMiss"].yes() {
                "Errores   ·   Avance automático"
            } else {
                "Errores   ·   Espero tu respuesta"
            },
            ("g_wait", 0),
            SUB,
        );
    }
    pub fn games_ui(&self, d: &mut Canvas, g: &Game) {
        if g.kind == HUB {
            self.game_lobby(d, g);
            return;
        }
        let tint = TINT[g.kind];
        d.t(
            258,
            101,
            610,
            format!(
                "PRIMER CONTACTO    /    {}",
                if g.fast { "RETO RÁPIDO" } else { "APRENDER" }
            ),
            15,
            tint,
            true,
        );
        d.t(256, 128, 500, NAMES[g.kind], 34, FG, true);
        let n = if g.kind == TIME && g.stage == Ask {
            (g.beat + 1.).floor().clamp(0., 12.) as usize
        } else {
            g.round
        };
        let streak = if g.kind == TIME && g.stage != Done {
            format!("{} BPM", g.bpm)
        } else {
            format!("Racha  ×{}", g.streak)
        };
        for (i, t) in [
            format!("{} / {}", n, g.total),
            streak,
            if g.kind == TIME && g.stage != Done {
                format!(
                    "{} a tiempo",
                    g.taps
                        .iter()
                        .enumerate()
                        .filter(|(idx, ms)| !g.double[*idx]
                            && ms.is_some_and(|v| v.abs() <= g.tolerance()))
                        .count()
                )
            } else {
                format!("{} pts", g.points)
            },
        ]
        .iter()
        .enumerate()
        {
            let x = 777 + i as i32 * 159;
            d.rect(x, 113, 147, 47, 13, PANEL);
            d.center(x, 113, 147, 47, t, 19, if i == 2 { tint } else { FG });
        }
        d.bar(257, 183, 985, n as f32 / g.total as f32, tint);
        match g.stage {
            Paused | Done => self.game_summary(d, g),
            _ => match g.kind {
                FLY | MAP | ECHO => self.pitch_board(d, g),
                TIME => self.time_board(d, g),
                _ => self.pairs_board(d, g),
            },
        }
    }

    fn pitch_board(&self, d: &mut Canvas, g: &Game) {
        let abc = self.abc();
        let t = if g.stage == Good {
            g.chosen.unwrap_or(g.target())
        } else {
            g.target()
        };
        let (s, _) = g.position(t);
        let limit = g.limit();
        let feedback = matches!(g.stage, Good | Miss);
        let color = match g.stage {
            Good => GREEN,
            Miss => RED,
            _ => FG,
        };
        let title = match g.stage {
            Good if g.kind == ECHO => format!("¡Perfecto! {} sonidos seguidos", g.targets.len()),
            Good if g.missed || g.hint => format!("¡Eso es!  ·  {}", g.where_is(t, abc)),
            Good => format!("¡Bien!  ·  {}", g.where_is(t, abc)),
            Miss => format!(
                "{}  ·  {}",
                if g.chosen == Some(-1) {
                    "Se acabó el tiempo"
                } else {
                    "Prueba otra vez"
                },
                g.where_is(t, abc)
            ),
            Demo => "Escucha y mira las cuerdas".into(),
            _ if g.kind == ECHO => "Tu turno. Repite en el mismo orden".into(),
            _ if g.hint => g.where_is(t, abc),
            _ if g.kind == MAP => format!(
                "Busca {} en la cuerda {}",
                note(t, abc),
                note(g.tuning[s], abc)
            ),
            _ => "¿Qué cuerda está escrita?".into(),
        };
        d.center(257, 201, 985, 54, title, 28, color);
        let p = if limit == 0 || feedback {
            0.
        } else {
            (g.elapsed() as f32 / limit as f32).min(1.)
        };
        let still = self.p["reduce"].yes();
        if limit > 0 && !feedback {
            d.rect(1070, 215, 160, 29, 10, SUB);
            d.center(
                1070,
                215,
                160,
                29,
                format!("{:.1} s", limit as f32 * (1. - p) / 1000.),
                17,
                if p > 0.75 { RED } else { FG },
            );
            d.rect(
                259,
                254,
                (981. * (1. - p)) as i32,
                4,
                2,
                if p > 0.75 { RED } else { TINT[g.kind] },
            );
        }
        if g.kind == MAP {
            self.fret_game(d, g, t);
        } else {
            if g.kind == FLY {
                let flow = if still || feedback {
                    1.
                } else if limit > 0 {
                    p
                } else {
                    ease(g.elapsed() as f32 / 480.)
                };
                let u = if limit > 0 && !still && !feedback {
                    1130 - (flow * 668.) as i32
                } else {
                    1120 - (flow * 359.) as i32
                };
                d.rect(257, 271, 985, 201, 17, PAPER);
                d.notation(257, 271, 985, 201, |d| {
                    for i in 0..5 {
                        d.line(284, 395 - 14 * i, 1216, 395 - 14 * i, 1.45, 0x595c55);
                    }
                    d.line(1216, 339, 1216, 395, 2., INK);
                    d.fit(333, 367, |d| clef(d, 312, 353));
                    if limit > 0 && !still && !feedback {
                        d.rect(437, 296, 4, 151, 2, 0xc76548);
                    }
                    if !still && !feedback && (limit > 0 || flow < 0.99) {
                        let y = 395 - step(t).0 * 7;
                        for i in 1..=3 {
                            d.dot(
                                u + i * 20,
                                y,
                                10 - 2 * i,
                                10 - 2 * i,
                                mix(INK, PAPER, 0.4 + i as f32 * 0.15),
                            );
                        }
                    }
                    draw_note(d, u, 395, t, if feedback || g.hint { PITCH } else { INK });
                });
            } else {
                d.card(257, 271, 985, 201);
                let n = g.targets.len() as i32;
                let x = 750 - n * 125 / 2;
                for (i, &m) in g.targets.iter().enumerate() {
                    let cx = x + i as i32 * 125;
                    let lit = g.lit == Some(i);
                    let done = g.stage != Demo && i < g.cursor;
                    let show = lit || done || (g.stage == Miss && i == g.cursor);
                    let col = if done {
                        GREEN
                    } else if lit {
                        LILAC
                    } else if show {
                        SUN
                    } else {
                        SUB
                    };
                    let dy = if lit && !still { -6 } else { 0 };
                    d.rect(cx + 7, 302 + dy, 111, 98, 16, col);
                    d.center(
                        cx + 7,
                        302 + dy,
                        111,
                        98,
                        if show {
                            note(m, abc)
                        } else {
                            format!("{}", i + 1)
                        },
                        if show { 33 } else { 21 },
                        if show { INK } else { DIM },
                    );
                }
                d.center(
                    257,
                    416,
                    985,
                    31,
                    if g.stage == Demo {
                        "Espera a que termine la secuencia"
                    } else if g.stage == Miss {
                        "Volverás a escuchar la misma secuencia"
                    } else {
                        "Cada ronda añade un sonido"
                    },
                    17,
                    DIM,
                );
            }
            let n = g.tuning.len() as i32;
            let stride = 997 / n;
            for (i, &m) in g.tuning.iter().enumerate() {
                let x = 257 + stride * i as i32;
                let w = stride - 12;
                let hot = g.stage == Ask && d.hit(x, 492, w, 112, ("g_note", m));
                let lit = g.lit.is_some_and(|i| g.targets[i] == m)
                    || g.last_pad.is_some_and(|(v, _)| v == m);
                let selected = feedback || g.hint && g.kind == FLY;
                let shade = if selected && t == m {
                    GREEN
                } else if g.stage == Miss && g.chosen == Some(m) {
                    RED
                } else if lit {
                    LILAC
                } else if hot {
                    mix(SUB, TINT[g.kind], if d.press { 0.4 } else { 0.18 })
                } else {
                    PANEL
                };
                let ink = if [RED, GREEN, LILAC].contains(&shade) {
                    INK
                } else {
                    FG
                };
                d.rect(
                    x,
                    492,
                    w,
                    112,
                    15,
                    if hot || ink == INK {
                        TINT[g.kind]
                    } else {
                        EDGE
                    },
                );
                d.rect(x + 2, 494, w - 4, 108, 13, shade);
                d.center(x, 500, w, 51, note(m, abc), 31, ink);
                d.center(
                    x,
                    552,
                    w,
                    35,
                    format!("Cuerda {}", n - i as i32),
                    17,
                    if ink == INK { INK } else { DIM },
                );
            }
        }
        let tip = if g.kind == FLY && (feedback || g.hint || g.missed) {
            match t {
                23 => "Debajo de la segunda línea adicional inferior",
                28 => "Primera línea adicional inferior",
                33 => "Primer espacio desde abajo",
                38 => "Línea central del pentagrama",
                43 => "Último espacio antes de la línea superior",
                _ => "Primera línea adicional superior",
            }
            .into()
        } else if g.kind == MAP {
            if g.stage == Miss || g.hint || g.missed {
                format!(
                    "Desde {} al aire, avanza {} semitonos. El traste 0 es la cuerda al aire.",
                    note(g.tuning[s], abc),
                    t - g.tuning[s]
                )
            } else {
                if g.zone == 0 {
                    "Pulsa el diapasón o usa las teclas 0 a 4.".into()
                } else {
                    "Usa las teclas 1 a 4 de izquierda a derecha.".into()
                }
            }
        } else {
            format!(
                "Pulsa una cuerda o su número del 1 al {}. La cuerda 1 es la más aguda.",
                g.tuning.len()
            )
        };
        d.center(
            257,
            615,
            985,
            43,
            tip,
            18,
            if feedback || g.hint {
                TINT[g.kind]
            } else {
                DIM
            },
        );
        if g.stage == Ask {
            d.btn(
                257,
                674,
                244,
                46,
                if g.kind == ECHO {
                    "Repetir  ·  Espacio"
                } else {
                    "Escuchar  ·  Espacio"
                },
                ("g_listen", 0),
                SUB,
            );
            if g.kind != ECHO {
                d.btn(
                    514,
                    674,
                    180,
                    46,
                    if g.hint {
                        "Pista activa"
                    } else {
                        "Pista  ·  H"
                    },
                    ("g_hint", 0),
                    if g.hint { SUN } else { SUB },
                );
            }
        }
        if !feedback {
            if g.hx {
                d.label(
                    723,
                    674,
                    258,
                    46,
                    &format!(
                        "Detectado   {}",
                        g.latch
                            .heard
                            .map(|m| note(m, abc))
                            .unwrap_or_else(|| "—".into())
                    ),
                    18,
                    ICE,
                    600,
                );
            }
            d.btn(
                992,
                674,
                250,
                46,
                if g.hx {
                    "HX activa  ·  Desactivar"
                } else {
                    "Responder con HX"
                },
                ("g_hx", 0),
                if g.hx { ICE } else { SUB },
            );
        } else {
            d.center(
                257,
                671,
                985,
                49,
                if g.stage == Miss {
                    "Mira la respuesta en verde. Inténtalo de nuevo."
                } else if g.missed || g.hint {
                    "¡Recuperada!   +30 pts"
                } else {
                    "¡Sigue así!"
                },
                20,
                color,
            );
        }
        if g.hx {
            d.center(257,731,985,39,"Toca una nota y silénciala. La HX reconoce la altura del sonido, no la cuerda física.",16,ICE);
        }
    }
    fn fret_game(&self, d: &mut Canvas, g: &Game, t: i32) {
        d.card(257, 271, 985, 334);
        let n = g.tuning.len() as i32;
        let (s, _) = g.position(t);
        let row = 276 / n;
        let left = if g.zone == 0 { 414 } else { 214 };
        let col = if g.zone == 0 { 160 } else { 200 };
        for j in i32::from(g.zone > 0)..=4 {
            let x = left + j * col;
            d.center(
                x,
                276,
                col,
                37,
                if j + g.zone == 0 {
                    "0  ·  Aire".into()
                } else {
                    format!("Traste {}", j + g.zone)
                },
                16,
                DIM,
            );
            d.rect(
                x + col - 2,
                315,
                if j == 0 { 6 } else { 2 },
                276,
                1,
                if j == 0 { DIM } else { EDGE },
            );
        }
        for (i, &base) in g.tuning.iter().enumerate() {
            let num = n - i as i32;
            let y = 315 + (num - 1) * row;
            let cy = y + row / 2;
            let anchor = i == s;
            if anchor {
                d.rect(272, y + 1, 955, row - 2, 9, 0x243940);
            }
            d.center(269, y, 43, row, num.to_string(), 15, DIM);
            d.center(
                310,
                y,
                86,
                row,
                note(base, self.abc()),
                21,
                if anchor { ICE } else { FG },
            );
            d.line(
                399,
                cy,
                left + 5 * col,
                cy,
                1. + num as f32 * 0.42,
                if anchor { ICE } else { 0x757a7c },
            );
            for j in i32::from(g.zone > 0)..=4 {
                let m = base + j + g.zone;
                let x = left + j * col;
                let hot = g.stage == Ask && d.hit(x, y, col, row, ("g_note", m));
                let answer = t == m && (g.hint || matches!(g.stage, Good | Miss));
                let wrong = g.stage == Miss && g.chosen == Some(m);
                let reveal = g.hint && anchor;
                if hot || answer || wrong || reveal {
                    let tint = if answer {
                        GREEN
                    } else if wrong {
                        RED
                    } else if hot {
                        ICE
                    } else {
                        SUB
                    };
                    d.rect(x + 38, cy - 18, 84, 36, 14, tint);
                    d.center(
                        x + 38,
                        cy - 18,
                        84,
                        36,
                        if answer || wrong || reveal {
                            note(m, self.abc())
                        } else {
                            j.to_string()
                        },
                        18,
                        if tint == SUB { FG } else { INK },
                    );
                } else {
                    d.dot(x + 80, cy, 9, 9, if anchor { ICE } else { DIM });
                }
            }
        }
    }

    fn pairs_board(&self, d: &mut Canvas, g: &Game) {
        let n = g.tuning.len();
        let w = 996 / n as i32;
        let abc = self.abc() != g.fast;
        let text = match g.stage {
            Good => format!("¡Pareja!  ·  {}", g.where_is(g.keys[g.first.unwrap()], abc)),
            Miss => "Recuerda dónde están. Vuelve a probar.".into(),
            _ => match g.first {
                Some(i) if i >= n => "Busca su nota en la fila superior".into(),
                Some(_) => "Busca su nombre en la fila inferior".into(),
                _ => "Descubre una tarjeta de cada fila".into(),
            },
        };
        d.center(
            257,
            209,
            985,
            56,
            text,
            26,
            match g.stage {
                Miss => RED,
                Good => GREEN,
                _ => FG,
            },
        );
        for (i, &m) in g.keys.iter().enumerate() {
            let top = i < n;
            let x = 257 + (i % n) as i32 * w;
            let y = if top { 289 } else { 491 };
            let a = w - 11;
            let key = if top {
                (i + 1).to_string()
            } else {
                ((b'A' + (i - n) as u8) as char).to_string()
            };
            let hot = !g.solved[i] && g.stage == Ask && d.hit(x, y, a, 182, ("g_flip", i as i32));
            let on = g.solved[i] || g.first == Some(i) || g.second == Some(i);
            let tint = if g.solved[i] {
                GREEN
            } else if g.stage == Miss && on {
                RED
            } else if top {
                ICE
            } else {
                SUN
            };
            let shade = if hot {
                mix(PANEL, tint, 0.22)
            } else {
                mix(PANEL, tint, 0.052)
            };
            d.rect(
                x,
                y,
                a,
                182,
                17,
                if hot || on {
                    tint
                } else {
                    mix(PANEL, tint, 0.25)
                },
            );
            d.rect(
                x + 3,
                y + 3,
                a - 6,
                176,
                14,
                if on && top { PAPER } else { shade },
            );
            if !on {
                for r in [64, 49, 35] {
                    d.dot(
                        x + a / 2,
                        y + 79,
                        r,
                        r,
                        mix(shade, tint, if r == 35 { 0.17 } else { 0.36 }),
                    );
                    if r > 35 {
                        d.dot(x + a / 2, y + 79, r - 3, r - 3, shade);
                    }
                }
                d.center(x, y + 50, a, 55, "?", 25, tint);
            } else if top {
                let base = y + 99;
                d.notation(x + 4, y + 8, a - 8, 134, |d| {
                    for j in 0..5 {
                        d.line(
                            x + 10,
                            base - j * 14,
                            x + a - 10,
                            base - j * 14,
                            1.1,
                            0x535550,
                        );
                    }
                    d.fit(x + 39, base - 28, |d| clef(d, x + 17, base - 42));
                    draw_note(d, x + a / 2 + 22, base, m, INK);
                });
            } else {
                d.center(x, y + 29, a, 93, note(m, abc), 38, tint);
            }
            d.center(
                x,
                y + 139,
                a,
                30,
                if g.solved[i] {
                    if top {
                        note(m, abc)
                    } else {
                        "¡Hecha!".into()
                    }
                } else {
                    key
                },
                16,
                if on && top { INK } else { tint },
            );
        }
        d.center(257,695,985,42,format!("Teclas 1 a {n} arriba y A a {} abajo. Para cambiar de tarjeta, pulsa la elegida otra vez.",(b'A'+n as u8-1) as char),17,DIM);
        d.center(
            257,
            741,
            985,
            30,
            if abc {
                "Los nombres usan letras. C = Do, D = Re, E = Mi, F = Fa, G = Sol, A = La y B = Si."
            } else {
                "Escucha al voltear cada tarjeta. Si dos sonidos coinciden, forman pareja."
            },
            16,
            SUN,
        );
    }
    fn time_board(&self, d: &mut Canvas, g: &Game) {
        let b = g.beat;
        let step = b.floor() as i32;
        let count = b < 0.;
        let mute = g.fast && step >= 4 && step % 2 != 0;
        let reduced = self.p["reduce"].yes();
        let now = step.rem_euclid(4);
        d.center(
            257,
            207,
            985,
            55,
            if count {
                format!("Prepárate   ·   {}", (-b).ceil() as i32)
            } else if mute {
                "Sigue aunque falte el clic".into()
            } else {
                "¡Marca cada pulso!".into()
            },
            29,
            FG,
        );
        d.card(257, 283, 985, 210);
        for i in 0..4 {
            let x = 419 + i * 220;
            let active = i == now;
            let scale = if reduced || !active {
                0
            } else {
                (18. * (1. - ease(b.rem_euclid(1.)))) as i32
            };
            let tint = if !active {
                SUB
            } else if count {
                SUN
            } else {
                TINT[TIME]
            };
            d.fit(x, 375, |d| {
                d.dot(x, 375, 119 + scale, 119 + scale, mix(PANEL, tint, 0.32));
                d.dot(x, 375, 100, 100, tint);
            });
            d.center(
                x - 80,
                335,
                160,
                80,
                format!("{}", i + 1),
                38,
                if active { INK } else { DIM },
            );
            for j in 0..3 {
                let idx = j * 4 + i;
                let answer = if g.double[idx as usize] {
                    Some(g.tolerance() + 1)
                } else {
                    g.taps[idx as usize]
                };
                let color = match answer {
                    Some(v) if v.abs() <= g.tolerance() => GREEN,
                    Some(_) => RED,
                    None if b > idx as f32 + 0.5 => RED,
                    _ => EDGE,
                };
                d.rect(x - 54 + j * 38, 455, 32, 9, 4, color);
            }
        }
        let hot = d.hit(257, 512, 985, 112, ("g_tap", 0));
        let flash = g
            .last_pad
            .is_some_and(|(_, when)| !reduced && when.elapsed().as_millis() < 115);
        d.rect(
            257,
            512,
            985,
            112,
            21,
            if flash {
                FG
            } else if count {
                SUB
            } else if hot {
                mix(TINT[TIME], FG, 0.2)
            } else {
                TINT[TIME]
            },
        );
        d.center(
            257,
            512,
            985,
            112,
            if count {
                "Cuenta cuatro y entra en el siguiente 1"
            } else {
                "Toca aquí   ·   Espacio"
            },
            26,
            if count && !flash { DIM } else { INK },
        );
        let (caption, c) = if let Some((v, _)) = g.last_pad {
            if v.abs() <= g.tolerance() {
                (format!("¡A tiempo!   ·   {v:+} ms"), GREEN)
            } else {
                (
                    format!("{} ms {}", v.abs(), if v < 0 { "antes" } else { "después" }),
                    SUN,
                )
            }
        } else {
            (format!("Margen de acierto   ±{} ms", g.tolerance()), DIM)
        };
        d.center(257, 645, 985, 52, caption, 22, c);
        d.center(257,710,985,40,if g.fast{"Desde el segundo compás faltan los clics 2 y 4. Mantén los cuatro pulsos."}else{"Marca 12 pulsos con clics o con la barra espaciadora. Ajusta el tempo en «5 juegos»."},17,DIM);
    }
    fn game_summary(&self, d: &mut Canvas, g: &Game) {
        let paused = g.stage == Paused;
        let tint = TINT[g.kind];
        let review = matches!(g.kind, FLY | MAP) && !g.errors.is_empty();
        d.card(257, 220, 985, 490);
        badge(d, 750, 301, g.kind, tint, PANEL);
        if !paused && !self.p["reduce"].yes() && g.elapsed() < 730 {
            let p = ease(g.elapsed() as f32 / 730.);
            for i in 0..20 {
                let u = if i % 2 == 0 { -1 } else { 1 };
                let dx = 83 + (i * 31 % 203) as i32;
                let x = 750 + u * (dx as f32 * (0.4 + p * 0.9)) as i32;
                let y = 300 + (i * 23 % 59) as i32 - 28 - (p * 35.) as i32;
                d.dot(x, y, 8, 8, mix(TINT[i % 5], PANEL, p));
            }
        }
        d.center(
            272,
            357,
            955,
            55,
            if paused {
                "Juego en pausa"
            } else if g.correct == g.total {
                "¡Ronda perfecta!"
            } else if g.record {
                "¡Nuevo récord!"
            } else {
                "Ronda terminada"
            },
            36,
            tint,
        );
        if paused {
            d.center(
                278,
                452,
                943,
                53,
                if g.kind == TIME {
                    "Al volver tendrás otra cuenta de entrada y 12 pulsos nuevos."
                } else {
                    "Tu puntuación se conserva. Continúa cuando quieras."
                },
                20,
                FG,
            );
            if g.hx && !self.monitor.ready {
                d.btn(
                    486,
                    571,
                    255,
                    54,
                    "Seguir con teclado",
                    ("g_pause", 0),
                    tint,
                );
                d.btn(759, 571, 255, 54, "Reconectar HX", ("monitor", 0), SUB);
                return;
            }
            d.btn(486, 571, 255, 54, "Continuar  ·  P", ("g_pause", 0), tint);
            d.btn(759, 571, 255, 54, "Elegir otro juego", ("g_hub", 0), SUB);
            return;
        }
        let stat = match g.kind {
            TIME if !g.times.is_empty() => format!("Error mediano   {} ms", g.median()),
            FLY | MAP if !g.times.is_empty() => {
                format!("Mediana   {:.2} s", g.median() as f32 / 1000.)
            }
            PAIRS => format!("{} intentos", g.tries),
            ECHO => format!("{} sonidos", g.targets.len()),
            _ => format!("{} pts", g.points),
        };
        for (i, t) in [
            format!(
                "{}  {}/{}",
                if g.kind == TIME {
                    "A tiempo"
                } else {
                    "A la primera"
                },
                g.correct,
                g.total
            ),
            format!("Mejor racha   ×{}", g.best),
            stat,
        ]
        .into_iter()
        .enumerate()
        {
            d.center(287 + 308 * i as i32, 425, 306, 47, t, 20, FG);
        }
        let tip = if g.kind == TIME && (g.extra > 0 || g.correct < 9) {
            format!(
                "{} toques dobles. Busca 9 de 12 sin dobles. Prueba a {} BPM.",
                g.extra,
                (g.bpm - 10).max(40)
            )
        } else if review {
            format!(
                "Para repasar    ·    {}",
                g.errors
                    .iter()
                    .take(3)
                    .map(|&m| {
                        let (s, f) = g.position(m);
                        if g.kind == MAP {
                            format!(
                                "{} en {}/{}",
                                note(m, self.abc()),
                                note(g.tuning[s], self.abc()),
                                f
                            )
                        } else {
                            note(m, self.abc())
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("     ·     ")
            )
        } else if g.correct == g.total {
            if g.fast {
                "¡Dominado! Mañana repítelo para fijar lo aprendido."
            } else {
                "Prueba «Reto rápido» en el menú de juegos."
            }
            .into()
        } else {
            match g.kind {
                TIME => "Baja 5 BPM y cuenta en voz alta antes de entrar.",
                ECHO => "Canta los nombres antes de repetir la secuencia.",
                PAIRS => "Recuerda primero una pareja y añade las demás de una en una.",
                _ => "Vuelve a intentarlo sin pistas cuando estés listo.",
            }
            .into()
        };
        d.center(282, 492, 935, 51, tip, 18, DIM);
        let x = if review { 348 } else { 484 };
        d.btn(
            x,
            576,
            255,
            55,
            "Jugar otra vez",
            ("g_play", g.kind as i32),
            tint,
        );
        if review {
            d.btn(
                x + 272,
                576,
                255,
                55,
                "Repasar mis fallos",
                ("g_review", g.kind as i32),
                SUB,
            );
        }
        d.btn(
            1499 - x - 255,
            576,
            255,
            55,
            "Elegir otro juego",
            ("g_hub", 0),
            SUB,
        );
        d.center(
            283,
            651,
            933,
            36,
            format!(
                "Récord personal    ·    {} pts",
                self.p["firstGames"][&g.index()]["best"].n()
            ),
            16,
            DIM,
        );
        if (g.kind == TIME && self.idx[1] == 2)
            || (!self.p["done"].arr().contains(&self.idx[1].into())
                && (g.kind != TIME || (g.correct >= 9 && g.extra == 0)))
        {
            d.label(
                273,
                727,
                660,
                44,
                if g.kind == TIME && self.idx[1] == 2 {
                    "Tres compases de juego. Ahora toca los ocho de la lección."
                } else {
                    "Sigue tu ruta    ·    Comprueba la teoría con dos preguntas."
                },
                17,
                FG,
                600,
            );
            d.btn(
                941,
                727,
                301,
                44,
                if g.kind == TIME && self.idx[1] == 2 {
                    "Tocar 8 compases   →"
                } else {
                    "Hacer el quiz de lección   →"
                },
                if g.kind == TIME && self.idx[1] == 2 {
                    ("g_full", 0)
                } else {
                    ("g_quiz", 0)
                },
                GREEN,
            );
        }
    }
}

fn draw_note(d: &mut Canvas, x: i32, base: i32, m: i32, c: u32) {
    let p = step(m).0;
    let y = base - p * 7;
    d.fit(x, y, |d| {
        for k in (-8..=14).step_by(2) {
            if (k <= -2 && k >= p) || (k >= 10 && k <= p) {
                d.line(x - 19, base - k * 7, x + 19, base - k * 7, 1.7, INK);
            }
        }
        let side = if p >= 4 { -1 } else { 1 };
        d.line(x + 9 * side, y, x + 9 * side, y - 44 * side, 2.4, c);
        d.dot(x, y, 21, 15, c);
    });
}
