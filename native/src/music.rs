pub type Rows = Vec<Vec<&'static str>>;
pub struct Course {
    pub route: Rows,
    pub academy: Rows,
    pub read: Rows,
    pub scales: Rows,
    pub rhythms: Rows,
    pub styles: Rows,
    pub band: Rows,
}
impl Course {
    pub fn new() -> Self {
        fn rows(s: &'static str) -> Rows {
            s.lines().map(|l| l.split('\t').collect()).collect()
        }
        Self {
            route: rows(include_str!("../assets/ruta.tsv")),
            academy: rows(include_str!("../assets/academia.tsv")),
            read: rows(include_str!("../assets/lectura.tsv")),
            scales: rows(include_str!("../assets/escalas.tsv")),
            rhythms: rows(include_str!("../assets/ritmo.tsv")),
            styles: rows(include_str!("../assets/estilos.tsv")),
            band: rows(include_str!("../assets/banda.tsv")),
        }
    }
}
pub const SOL: [&str; 7] = ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"];
pub const ABC: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
pub const BASE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
pub const ORDER: [usize; 7] = [3, 0, 4, 1, 5, 2, 6];
pub const CHORDS: [&str; 7] = ["maj7", "m7", "m7", "maj7", "7", "m7", "m7♭5"];
pub const QUAL: [&str; 4] = ["m7", "7", "maj7", "m7♭5"];
pub fn intervals(q: &str) -> [i32; 4] {
    match q {
        "maj7" => [0, 4, 7, 11],
        "7" => [0, 4, 7, 10],
        "m7♭5" => [0, 3, 6, 10],
        _ => [0, 3, 7, 10],
    }
}
pub fn acc(i: i32) -> String {
    (if i < 0 { "♭" } else { "♯" }).repeat(i.unsigned_abs() as usize)
}
pub fn tag(f: i32) -> String {
    if f == 0 {
        "0".into()
    } else {
        format!("{} {}", f.abs(), acc(f.signum()))
    }
}
pub fn open(n: i32) -> Vec<i32> {
    [23, 28, 33, 38, 43, 48][if n == 4 { 1 } else { 0 }..if n == 6 { 6 } else { 5 }].to_vec()
}
pub fn position(m: i32, n: i32, abc: bool) -> String {
    open(n)
        .into_iter()
        .rev()
        .find(|x| *x <= m)
        .map(|x| format!("{}/{}", note(x, abc), m - x))
        .unwrap_or_default()
}
pub fn root(m: i32) -> i32 {
    28 + (m - 28).rem_euclid(12)
}
pub fn note(m: i32, abc: bool) -> String {
    let x = m.rem_euclid(12);
    let j = BASE.iter().position(|&v| v >= x).unwrap();
    format!("{}{}", if abc { ABC[j] } else { SOL[j] }, acc(x - BASE[j]))
}
#[derive(Clone, Debug)]
pub struct Pitch {
    pub label: String,
    pub m: i32,
    pub deg: String,
    pub j: usize,
    pub alt: i32,
}
pub fn scale(f: i32, row: &[&str], parallel: bool, abc: bool) -> Vec<Pitch> {
    let ix: usize = if parallel { 0 } else { row[2].parse().unwrap() };
    let start = (4 * f).rem_euclid(7) as usize + ix;
    let tonic = root(7 * f + BASE[ix]);
    row[1]
        .split_whitespace()
        .map(|d| {
            let i = (d.as_bytes()[d.len() - 1] - b'1') as usize;
            let j = (start + i) % 7;
            let m = tonic
                + BASE[i]
                + if d.starts_with('b') {
                    -1
                } else if d.starts_with('#') {
                    1
                } else {
                    0
                };
            let alt = (m - BASE[j] + 6).rem_euclid(12) - 6;
            let mut p = Pitch {
                label: String::new(),
                m,
                deg: d.replace('b', "♭").replace('#', "♯"),
                j,
                alt,
            };
            p.label = spell(&p, abc);
            p
        })
        .collect()
}
pub fn spell(p: &Pitch, abc: bool) -> String {
    format!("{}{}", if abc { ABC[p.j] } else { SOL[p.j] }, acc(p.alt))
}
pub fn signs(f: i32, abc: bool) -> Vec<String> {
    (0..f.unsigned_abs() as usize)
        .map(|i| {
            let j = ORDER[if f < 0 { 6 - i } else { i }];
            format!("{}{}", if abc { ABC[j] } else { SOL[j] }, acc(f.signum()))
        })
        .collect()
}
pub fn rule(f: i32, a: &[Pitch], abc: bool) -> String {
    let s = signs(f, abc);
    let r = match f {
        0 => format!("Sin signos, piensa en {} mayor.", a[0].label),
        -1 => format!("Un solo bemol, {}, indica {} mayor.", s[0], a[0].label),
        x if x > 0 => format!(
            "Sube un semitono desde el último sostenido ({}) hasta {}.",
            s.last().unwrap(),
            a[0].label
        ),
        _ => format!(
            "El penúltimo bemol es {}. Esa es la tónica mayor.",
            s[s.len() - 2]
        ),
    };
    format!(
        "{r} El sexto grado, {}, inicia la relativa menor.",
        a[5].label
    )
}
pub fn nums(s: &str) -> Vec<f32> {
    if s.is_empty() {
        vec![]
    } else {
        s.split(',').map(|x| x.parse().unwrap_or(0.)).collect()
    }
}
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub notes: Vec<i32>,
    pub dur: Vec<f32>,
    pub meter: i32,
    pub compound: bool,
    pub plan: crate::practice::Plan,
    pub title: String,
}
impl Line {
    pub fn from(s: &str, d: &str) -> Self {
        let mut l = Self::new(nums(s).iter().map(|n| *n as i32).collect());
        for (a, k) in l.dur.iter_mut().zip(nums(d)) {
            *a = k.max(0.25)
        }
        l
    }
    pub fn new(notes: Vec<i32>) -> Self {
        Self {
            dur: vec![1.; notes.len()],
            notes,
            meter: 4,
            compound: false,
            plan: Default::default(),
            title: String::new(),
        }
    }
    pub fn len(&self) -> f32 {
        self.dur.iter().sum()
    }
    pub fn at(&self, mut b: f32) -> usize {
        if b < 0. {
            return usize::MAX;
        }
        for (i, d) in self.dur.iter().enumerate() {
            if b < *d {
                return i;
            }
            b -= d
        }
        usize::MAX
    }
}
pub const KINDS: [&str; 12] = [
    "Armadura a mayor",
    "Armadura a menor",
    "Tono a armadura",
    "Mayor a relativa",
    "Orden de signos",
    "Grado a nota",
    "Nota a grado",
    "Nota oculta",
    "Escala a modo",
    "Acorde del grado",
    "Oído · escalas",
    "Mezcla",
];
pub const LIMIT: [u64; 7] = [0, 5000, 3000, 2000, 1000, 750, 500];
pub const FLASH: [u64; 7] = [0, 1500, 1000, 750, 500, 300, 200];
pub const LEVEL: [&str; 6] = [
    "Inicio · 0 a 2",
    "Medio · 0 a 4",
    "Todas",
    "Sostenidos",
    "Bemoles",
    "Tono elegido",
];
pub fn ms(n: u64) -> String {
    if n == 0 {
        "Libre".into()
    } else if n >= 1000 {
        format!("{} s", n as f32 / 1000.)
    } else {
        format!("{n} ms")
    }
}
pub fn pick(n: usize) -> usize {
    use std::cell::Cell;
    thread_local! {static SEED:Cell<u64>=Cell::new(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()as u64|1);}
    SEED.with(|s| {
        let mut x = s.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.set(x);
        x as usize % n
    })
}
#[derive(Default, Clone)]
pub struct Q {
    pub ask: String,
    pub why: String,
    pub opts: Vec<String>,
    pub right: usize,
    pub sig: Option<i32>,
    pub tone: Option<i32>,
    pub audio: Vec<i32>,
    pub chord: bool,
    pub staff: Option<i32>,
    pub source: usize,
}
impl Q {
    pub fn new(ask: &str, answer: &str, pool: Vec<String>, why: &str) -> Self {
        let mut opts = vec![answer.to_string()];
        let mut p = pool;
        while !p.is_empty() && opts.len() < 4 {
            let s = p.swap_remove(pick(p.len()));
            if !opts.contains(&s) {
                opts.push(s)
            }
        }
        let right = pick(opts.len());
        opts.swap(0, right);
        Self {
            ask: ask.into(),
            why: why.into(),
            opts,
            right,
            ..Default::default()
        }
    }
    pub fn lesson(c: &Course, id: usize) -> Self {
        let (q, p, w) = if id < 48 {
            let row = &c.route[id / 2];
            let k = 8 + id % 2 * 3;
            (row[k], row[k + 1], row[k + 2])
        } else {
            let row = &c.academy[id - 48];
            (row[7], row[8], row[3])
        };
        let mut t = Self::new(
            q,
            p.split('|').next().unwrap(),
            p.split('|').map(String::from).collect(),
            w,
        );
        t.source = id;
        t
    }
    pub fn speed(c: &Course, kind: usize, level: usize, f: i32, mode: usize, abc: bool) -> Self {
        let kind = if kind == 11 { pick(11) } else { kind };
        let k = match level {
            0 => pick(5) as i32 - 2,
            1 => pick(9) as i32 - 4,
            3 => pick(8) as i32,
            4 => -(pick(8) as i32),
            5 => f,
            _ => pick(15) as i32 - 7,
        };
        let maj = |j| scale(j, &c.scales[0], false, abc);
        let a = maj(k);
        let why = rule(k, &a, abc);
        let full = |i: usize| {
            (-7..=7)
                .map(|j| maj(j)[i].label.clone())
                .collect::<Vec<_>>()
        };
        let mode = if kind == 8 || kind == 10 {
            pick(c.scales.len())
        } else {
            mode
        };
        let n = scale(k, &c.scales[mode], true, abc);
        let d = if kind == 5 && k == 6 && mode == 0 && pick(3) == 0 {
            6
        } else {
            pick(n.len())
        };
        let names: Vec<_> = n.iter().map(|x| x.label.clone()).collect();
        let topic = format!("{} · {}", n[0].label, c.scales[mode][0]);
        let explain = format!("{}    {}", topic, names.join("  "));
        let mut result = match kind {
            0 | 1 => {
                let j = kind * 5;
                let mut q = Self::new(
                    if j == 0 {
                        "¿Qué tonalidad mayor ves?"
                    } else {
                        "¿Cuál es la relativa menor?"
                    },
                    &a[j].label,
                    full(j),
                    &why,
                );
                q.sig = Some(k);
                q
            }
            2 => Self::new(
                &format!("¿Qué armadura lleva {} mayor?", a[0].label),
                &tag(k),
                (-7..=7).map(tag).collect(),
                &why,
            ),
            3 => Self::new(
                &format!("¿Cuál es la relativa de {} mayor?", a[0].label),
                &a[5].label,
                full(5),
                &why,
            ),
            4 => {
                let j = k;
                let b = signs(j, abc);
                if k == 0 {
                    Self::new(
                        &format!("¿Qué signo se añade en {} mayor?", a[0].label),
                        "Ninguno",
                        vec![
                            signs(1, abc)[0].clone(),
                            signs(-1, abc)[0].clone(),
                            signs(2, abc)[1].clone(),
                        ],
                        &why,
                    )
                } else {
                    Self::new(
                        &format!("¿Qué signo se añade al final de {}?", tag(j)),
                        b.last().unwrap(),
                        signs(j.signum() * 7, abc),
                        &b.join("    "),
                    )
                }
            }
            5 => Self::new(
                &format!("{topic}    ·    ¿Cuál es el grado {}?", n[d].deg),
                &names[d],
                names.clone(),
                &explain,
            ),
            6 => Self::new(
                &format!("{topic}    ·    ¿Qué grado es {}?", names[d]),
                &n[d].deg,
                n.iter().map(|x| x.deg.clone()).collect(),
                &explain,
            ),
            7 => {
                let mut h = names.clone();
                h[d] = "___".into();
                Self::new(
                    &format!("{}    ·    {}", c.scales[mode][0], h.join("  ")),
                    &names[d],
                    names.clone(),
                    &explain,
                )
            }
            9 => {
                let j = pick(7);
                let chords: Vec<_> = a
                    .iter()
                    .enumerate()
                    .map(|(i, x)| format!("{}{}", x.label, CHORDS[i]))
                    .collect();
                Self::new(
                    &format!(
                        "{} mayor    ·    ¿Qué acorde tiene el grado {}?",
                        a[0].label,
                        j + 1
                    ),
                    &chords[j],
                    chords.clone(),
                    &chords.join("  "),
                )
            }
            _ => {
                let joined = names.join("   ");
                let mut q = Self::new(
                    if kind == 8 {
                        &joined
                    } else {
                        "Escucha y reconoce la escala."
                    },
                    c.scales[mode][0],
                    c.scales.iter().map(|x| x[0].into()).collect(),
                    &explain,
                );
                if kind == 10 {
                    q.audio = n.iter().map(|x| x.m).chain([n[0].m + 12]).collect()
                }
                q
            }
        };
        if k == 6 && mode == 0 && matches!(kind, 5..=7) {
            result.why += if abc {
                " · E♯ suena como F. Es el grado 7 y resuelve en F♯."
            } else {
                " · Mi♯ suena como Fa. Es el grado 7 y resuelve en Fa♯."
            };
        }
        result.tone = Some(k);
        result
    }
}
#[test]
fn content() {
    let c = Course::new();
    assert_eq!((c.route.len(), c.academy.len(), c.read.len()), (24, 240, 7));
    for i in 0..288 {
        let q = Q::lesson(&c, i);
        assert_eq!(q.opts.len(), 4, "{i}")
    }
    for f in -7..=7 {
        let a = scale(f, &c.scales[0], false, false);
        assert_eq!(
            a.iter().filter(|x| x.alt != 0).count(),
            f.unsigned_abs() as usize
        );
        assert_eq!((a[5].m - a[0].m) % 12, 9);
        for j in 0..18 {
            for kind in 0..12 {
                let q = Q::speed(&c, kind, 5, f, j, false);
                assert_eq!(q.opts.len(), 4);
                assert!(!q.why.is_empty());
            }
        }
    }
}

pub const EXERCISES: [&str; 7] = [
    "Cambiar ejercicio",
    "La y Re · Primer cambio",
    "Alternar cuerdas",
    "Escala de Do",
    "ii–V–I en Do",
    "ii–V–I en Fa",
    "Cortes y silencios",
];
pub fn starter(i: usize) -> Line {
    let mut l = Line::new(match i {
        1 => vec![33, 33, 33, 33, 38, 38, 38, 38],
        2 => vec![33, 38, 33, 38],
        3 => vec![36, 38, 40, 41, 43, 45, 47, 48],
        4 => vec![38, 43, 36, 36],
        5 => vec![31, 36, 41, 41],
        6 => vec![33, 0, 33, 33, 38, 0, 38, 38],
        _ => unreachable!(),
    });
    if matches!(i, 4 | 5) {
        l.dur.fill(4.)
    }
    l.title = EXERCISES[i].into();
    l
}
