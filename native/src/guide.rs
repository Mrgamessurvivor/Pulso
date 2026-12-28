//! Original line icons for the four study notes and thirteen references.
//! All geometry uses a 32 by 32 grid. Coordinates are relative to the icon tile.
use crate::{app::App, draw::*};
use std::ptr::null;
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

pub const SOURCES:[(&str,&str,&str);13]=[
 ("Control del pulso","StudyBass","https://www.studybass.com/lessons/rhythm/playing-a-steady-pulse/"),
 ("Silenciar cuerdas al aire","StudyBass","https://www.studybass.com/lessons/bass-technique/open-string-muting/"),
 ("Contar la entrada y retirar clics","StudyBass","https://www.studybass.com/lessons/meter/counting-off-songs/exercises/"),
 ("Lectura rítmica y subdivisión","Aural Skills Exercises","https://mlpp.pressbooks.pub/auralskills/chapter/rhythm-practice/"),
 ("Armaduras en clave de Fa","musictheory.net","https://www.musictheory.net/lessons/24"),
 ("Escalas mayores, grados y armaduras","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/major-scales/"),
 ("Figuras, claves y líneas adicionales","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/notation-of-notes-clefs-and-ledger-lines/"),
 ("Modos diatónicos","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/diatonic-modes/"),
 ("ii–V–I mayor y menor","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/ii-v-i/"),
 ("Disposición de voces","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/jazz-voicings/"),
 ("Ritmo de swing","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/swing-rhythms/"),
 ("Blues de doce compases","Open Music Theory","https://viva.pressbooks.pub/openmusictheory/chapter/blues-harmony/"),
 ("Recuperación activa y repaso espaciado","Institute of Education Sciences   ·   PDF","https://ies.ed.gov/ncee/wwc/Docs/PracticeGuide/20072004.pdf"),
];
const TIPS:[(&str,&str,&str,i32);4]=[
 ("Una cosa a la vez","Escucha una frase y di las notas en voz alta. Tócala a 60 BPM con una sola cuerda sonando a la vez. Intenta completar tres vueltas sin detenerte.","Abrir mi ruta",1),
 ("Cómo leer las pistas","La/3 indica el tercer traste de La. Sol/0 es la cuerda Sol al aire. Un ♯ sube un traste, un ♭ baja uno y ♮ cancela la alteración. En C/E toca Mi sobre Do mayor.","Practicar lectura",5),
 ("Cómo volver mañana","Después de acertar, repasa al cabo de 1, 3, 7, 14 y 30 días. Revisa antes las preguntas falladas. Elige Exportar progreso para llevarte tus avances a otro equipo.","Ver mi progreso",13),
 ("Sonido, micrófono y teclas","Usa auriculares y una entrada limpia. Guarda las tomas en WAV antes de cerrar. Esc detiene la práctica. En los quizzes responde con 1 a 4 y en Ritmo usa Espacio.","Probar el afinador",11),
];
type Stroke = &'static [(i32, i32)];
const PATHS: [&[Stroke]; 17] = [
    // Pulso, apagado de cuerdas, cuenta previa, subdivisión.
    &[&[
        (2, 17),
        (8, 17),
        (12, 5),
        (18, 27),
        (22, 13),
        (25, 17),
        (30, 17),
    ]],
    &[
        &[(3, 6), (29, 6)],
        &[(3, 13), (12, 13)],
        &[(3, 20), (12, 20)],
        &[(3, 27), (29, 27)],
        &[(19, 12), (27, 21)],
        &[(19, 21), (27, 12)],
    ],
    &[
        &[(5, 27), (11, 5), (19, 5), (25, 27), (5, 27)],
        &[(7, 21), (23, 21)],
        &[(15, 21), (28, 5)],
        &[(22, 9), (25, 12)],
    ],
    &[
        &[(9, 23), (9, 7), (27, 4), (27, 20)],
        &[(9, 12), (27, 9)],
        &[
            (9, 22),
            (5, 22),
            (3, 24),
            (3, 26),
            (6, 27),
            (9, 25),
            (9, 22),
        ],
        &[
            (27, 19),
            (23, 19),
            (21, 21),
            (21, 23),
            (24, 24),
            (27, 22),
            (27, 19),
        ],
    ],
    // Clave de Fa, grados, línea adicional.
    &[
        &[
            (6, 13),
            (4, 12),
            (5, 8),
            (9, 5),
            (15, 5),
            (19, 8),
            (20, 13),
            (18, 18),
            (14, 22),
            (6, 27),
        ],
        &[(6, 13), (8, 12), (8, 10), (5, 10)],
        &[(26, 8), (27, 8)],
        &[(26, 15), (27, 15)],
    ],
    &[
        &[
            (3, 26),
            (10, 26),
            (10, 20),
            (17, 20),
            (17, 14),
            (24, 14),
            (24, 8),
            (29, 8),
        ],
        &[(4, 17), (16, 5)],
        &[(10, 5), (16, 5), (16, 11)],
    ],
    &[
        &[(3, 5), (29, 5)],
        &[(3, 11), (29, 11)],
        &[(3, 17), (14, 17)],
        &[(8, 25), (24, 25)],
        &[(21, 24), (21, 10)],
        &[
            (21, 23),
            (17, 22),
            (13, 24),
            (13, 27),
            (17, 28),
            (21, 26),
            (21, 23),
        ],
    ],
    // Siete modos, camino ii–V–I, disposición de voces.
    &[
        &[
            (16, 3),
            (26, 8),
            (29, 19),
            (22, 28),
            (10, 28),
            (3, 19),
            (6, 8),
            (16, 3),
            (16, 16),
            (26, 8),
        ],
        &[(10, 28), (16, 16), (29, 19)],
    ],
    &[
        &[(3, 22), (8, 22), (8, 27), (3, 27), (3, 22)],
        &[(13, 13), (18, 13), (18, 18), (13, 18), (13, 13)],
        &[(23, 4), (28, 4), (28, 9), (23, 9), (23, 4)],
        &[(8, 22), (13, 17)],
        &[(18, 13), (23, 8)],
    ],
    &[
        &[(4, 8), (11, 8)],
        &[(17, 8), (28, 8)],
        &[(4, 16), (18, 16)],
        &[(24, 16), (28, 16)],
        &[(4, 24), (8, 24)],
        &[(14, 24), (28, 24)],
        &[(14, 5), (14, 11)],
        &[(21, 13), (21, 19)],
        &[(11, 21), (11, 27)],
    ],
    // Swing, doce compases, repaso.
    &[
        &[
            (3, 22),
            (7, 11),
            (10, 7),
            (14, 6),
            (18, 8),
            (22, 15),
            (24, 22),
            (26, 23),
            (29, 16),
        ],
        &[(3, 27), (17, 27)],
        &[(23, 27), (29, 27)],
    ],
    &[
        &[(4, 6), (28, 6), (28, 26), (4, 26), (4, 6)],
        &[(10, 6), (10, 26)],
        &[(16, 6), (16, 26)],
        &[(22, 6), (22, 26)],
        &[(4, 13), (28, 13)],
        &[(4, 19), (28, 19)],
    ],
    &[
        &[
            (5, 11),
            (9, 6),
            (15, 4),
            (21, 5),
            (26, 10),
            (28, 16),
            (26, 22),
            (21, 27),
            (14, 28),
            (8, 25),
            (5, 21),
        ],
        &[(4, 5), (4, 12), (11, 12)],
        &[(16, 10), (16, 17), (21, 20)],
    ],
    // Ruta de estudio, diapasón, calendario, micrófono.
    &[
        &[
            (4, 26),
            (15, 26),
            (19, 24),
            (19, 20),
            (16, 17),
            (10, 17),
            (7, 15),
            (7, 11),
            (10, 8),
            (23, 8),
        ],
        &[(22, 4), (27, 8), (22, 12)],
    ],
    &[
        &[(3, 5), (29, 5)],
        &[(3, 13), (29, 13)],
        &[(3, 21), (29, 21)],
        &[(3, 27), (29, 27)],
        &[(5, 5), (5, 27)],
        &[(16, 5), (16, 27)],
        &[(27, 5), (27, 27)],
        &[(21, 17), (22, 17)],
    ],
    &[
        &[(4, 7), (28, 7), (28, 28), (4, 28), (4, 7)],
        &[(10, 4), (10, 10)],
        &[(22, 4), (22, 10)],
        &[(4, 13), (28, 13)],
        &[(10, 20), (14, 24), (22, 16)],
    ],
    &[
        &[
            (11, 8),
            (12, 5),
            (16, 3),
            (20, 5),
            (21, 8),
            (21, 14),
            (19, 17),
            (16, 18),
            (13, 17),
            (11, 14),
            (11, 8),
        ],
        &[
            (6, 13),
            (7, 18),
            (11, 22),
            (16, 23),
            (21, 22),
            (25, 18),
            (26, 13),
        ],
        &[(16, 23), (16, 28)],
        &[(11, 28), (21, 28)],
    ],
];
fn symbol(d: &Canvas, x: i32, y: i32, index: usize, hover: bool) {
    let ink = [
        GREEN, ICE, SUN, GREEN, ICE, ICE, ICE, LILAC, LILAC, LILAC, SUN, SUN, GREEN, GREEN, ICE,
        LILAC, SUN,
    ][index];
    d.rect(
        x,
        y,
        50,
        50,
        14,
        mix(PANEL, ink, if hover { 0.22 } else { 0.085 }),
    );
    for stroke in PATHS[index] {
        for seg in stroke.windows(2) {
            let [(a, b), (u, v)] = [seg[0], seg[1]];
            d.line(x + 9 + a, y + 9 + b, x + 9 + u, y + 9 + v, 2.25, ink);
        }
        for &(a, b) in *stroke {
            let n = if stroke.len() == 2 && stroke[0].0.abs_diff(stroke[1].0) == 1 {
                4
            } else {
                2
            };
            d.dot(x + 9 + a, y + 9 + b, n, n, ink);
        }
    }
}
impl App {
    pub fn guide_ui(&self, d: &mut Canvas) {
        for (i, name) in ["Para profundizar", "Guía rápida"].iter().enumerate() {
            d.btn(
                257 + i as i32 * 210,
                103,
                197,
                43,
                name,
                ("guide", i as i32),
                if self.guide_tab == i { GREEN } else { SUB },
            );
        }
        if self.guide_tab == 1 {
            d.t(
                257,
                166,
                976,
                "Aprende con una frase breve. Escúchala, cántala y llévala al bajo.",
                19,
                DIM,
                false,
            );
            for (i, &(title, body, label, page)) in TIPS.iter().enumerate() {
                let x = 257 + (i % 2) as i32 * 505;
                let y = 217 + (i / 2) as i32 * 283;
                d.card(x, y, 479, 267);
                d.fit(x + 46, y + 45, |d| symbol(d, x + 20, y + 19, i + 13, false));
                d.t(x + 89, y + 29, 375, title, 22, FG, true);
                d.para(x + 22, y + 84, 434, 119, body, 18, DIM);
                d.btn(x + 22, y + 207, 236, 41, label, ("go", page), SUB);
            }
            return;
        }
        d.t(257,166,980,"Elige un tema para abrir su fuente en inglés. Solo necesitas conexión para visitar los enlaces.",18,DIM,false);
        d.btn(
            1046,
            103,
            196,
            43,
            if self.columns {
                "Ver como lista"
            } else {
                "Dos columnas"
            },
            ("columns", 0),
            SUB,
        );
        let from = if self.columns {
            0
        } else {
            self.source_start as usize
        };
        let len = if self.columns { 13 } else { 7 };
        let width = if self.columns { 479 } else { 952 };
        for (i, &(name, author, _)) in SOURCES.iter().enumerate().skip(from).take(len) {
            let x = 257 + if self.columns && i >= 7 { 506 } else { 0 };
            let y = 212 + 80 * ((i - from) % 7) as i32;
            let over = d.hit(x, y, width, 77, ("source", i as i32));
            if over {
                d.rect(x, y, width, 77, 13, PANEL)
            }
            if (i - from) % 7 != 0 {
                d.rect(x + 5, y - 2, width - 14, 1, 0, EDGE)
            }
            d.fit(x + 34, y + 39, |d| symbol(d, x + 8, y + 13, i, over));
            d.t(
                x + 74,
                y + 12,
                width - 113,
                name,
                if !self.columns {
                    20
                } else if name.chars().count() > 33 {
                    17
                } else {
                    18
                },
                if over { GREEN } else { FG },
                true,
            );
            d.t(x + 74, y + 40, width - 107, author, 16, DIM, false);
            d.icon(
                x + width - 36,
                y + 24,
                '\u{e8a7}',
                16,
                if over { GREEN } else { DIM },
            );
        }
        if !self.columns {
            let hot = d.hit(1218, 212, 31, 560, ("rail", 0));
            let y = self.thumb();
            // Only the handle is drawn. The background of the page remains visible.
            d.rect(
                1230,
                y,
                8,
                302,
                4,
                if hot && d.press {
                    0x959da2
                } else if hot {
                    0x73787f
                } else {
                    0x4b5056
                },
            );
        }
    }
    pub fn is_list(&self) -> bool {
        self.page == 15 && self.guide_tab == 0 && self.quiz.is_none() && !self.columns
    }
    pub fn thumb(&self) -> i32 {
        212 + self.source_start * 43
    }
    pub fn move_thumb(&mut self, top: i32) {
        self.source_start = ((top - 212 + 21) / 43).clamp(0, 6)
    }
    pub fn wheel_guide(&mut self, delta: i32) {
        self.wheel += delta;
        let rows = self.wheel / 120;
        self.wheel %= 120;
        self.source_start = (self.source_start - rows * 2).clamp(0, 6)
    }
    pub fn open_source(&mut self, i: usize) {
        if let Some(url) = SOURCES.get(i).map(|s| s.2) {
            self.open_link(url)
        }
    }
    pub fn open_link(&mut self, url: &'static str) {
        {
            let result = unsafe {
                ShellExecuteW(
                    self.window,
                    wide("open").as_ptr(),
                    wide(url).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                )
            };
            if result as isize <= 32 {
                self.say("Windows no pudo abrir el enlace. Revisa el navegador predeterminado.")
            }
        }
    }
}
#[test]
fn distinct_symbols() {
    assert_eq!(SOURCES.len() + TIPS.len(), PATHS.len());
    for (i, icon) in PATHS.iter().enumerate() {
        assert!(!PATHS[..i].contains(icon));
        assert!(icon
            .iter()
            .flat_map(|p| p.iter())
            .all(|(x, y)| (0..32).contains(x) && (0..32).contains(y)))
    }
    for (_, _, url) in SOURCES {
        assert!(url.starts_with("https://"))
    }
}
