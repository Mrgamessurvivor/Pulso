//! Pulso 4.4. Recorded, offline ensemble. All musical times are quarter-note beats.
use crate::{
    app::{App, Play},
    audio::Output,
    music::*,
};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc, Arc,
    },
    thread,
    time::Instant,
};
use windows_sys::Win32::Media::Audio::*;
const RATE: usize = 48000;
const BLOCK: usize = 480;
const BUFFERS: usize = 6;
const PARTS: &[&[u8]] = &[
    include_bytes!("../assets/trio/00.pcm"),
    include_bytes!("../assets/trio/01.pcm"),
    include_bytes!("../assets/trio/02.pcm"),
    include_bytes!("../assets/trio/03.pcm"),
    include_bytes!("../assets/trio/04.pcm"),
    include_bytes!("../assets/trio/05.pcm"),
    include_bytes!("../assets/trio/06.pcm"),
    include_bytes!("../assets/trio/07.pcm"),
    include_bytes!("../assets/trio/08.pcm"),
    include_bytes!("../assets/trio/09.pcm"),
    include_bytes!("../assets/trio/10.pcm"),
    include_bytes!("../assets/trio/11.pcm"),
    include_bytes!("../assets/trio/12.pcm"),
    include_bytes!("../assets/trio/13.pcm"),
    include_bytes!("../assets/trio/14.pcm"),
    include_bytes!("../assets/trio/15.pcm"),
    include_bytes!("../assets/trio/16.pcm"),
    include_bytes!("../assets/trio/17.pcm"),
];

#[derive(Clone, Copy)]
struct Sample {
    kind: usize,
    key: i32,
    variant: usize,
    channels: usize,
    scale: f64,
    frames: usize,
    pcm: &'static [u8],
}
fn bank() -> Vec<Sample> {
    let mut samples = Vec::new();
    for &mut_data in PARTS {
        let mut bytes = mut_data;
        while !bytes.is_empty() {
            let (header, data) = bytes.split_at(12);
            let channels = header[3] as usize;
            let rate = u32::from_le_bytes(header[4..8].try_into().unwrap());
            let frames = u32::from_le_bytes(header[8..12].try_into().unwrap()) as usize;
            let (pcm, rest) = data.split_at(frames * channels * 2);
            samples.push(Sample {
                kind: header[0] as usize,
                key: header[1] as i32,
                variant: header[2] as usize,
                channels,
                scale: rate as f64 / RATE as f64,
                frames,
                pcm,
            });
            bytes = rest;
        }
    }
    samples
}
impl Sample {
    fn pair(self, i: usize) -> [f32; 2] {
        let j = i * self.channels * 2;
        let read = |k: usize| i16::from_le_bytes([self.pcm[k], self.pcm[k + 1]]) as f32 / 32768.;
        let l = read(j);
        [l, if self.channels == 1 { l } else { read(j + 2) }]
    }
}
#[derive(Clone, Copy, Default)]
pub struct Choices {
    pub mine: bool,
    pub sax: bool,
    pub colors: bool,
    pub dry: bool,
}
#[derive(Clone, Copy)]
struct Settings {
    levels: [f32; 3],
    fx: [f32; 3],
    volume: f32,
    bpm: i32,
    choices: Choices,
    training: bool,
}
#[derive(Clone)]
struct Bar {
    root: i32,
    iv: [i32; 4],
    walk: [i32; 4],
    piano: [i32; 3],
    guide: [i32; 2],
}
fn near(note: i32, center: i32, lo: i32, hi: i32) -> i32 {
    (lo..=hi)
        .filter(|x| (x - note).rem_euclid(12) == 0)
        .min_by_key(|x| (x - center).abs())
        .unwrap()
}
// Dynamic programming also prices the last transition back to the first chord.
fn cycle<T: Copy>(options: &[Vec<T>], cost: impl Fn(T, T) -> i32) -> Vec<T> {
    if options.is_empty() {
        return vec![];
    }
    let mut best = i32::MAX;
    let mut answer = Vec::new();
    for &first in &options[0] {
        let mut prev = vec![(first, 0)];
        let mut back = Vec::new();
        for set in options.iter().skip(1) {
            let mut links = Vec::new();
            let mut next = Vec::new();
            for &target in set {
                let (value, j) = prev
                    .iter()
                    .enumerate()
                    .map(|(j, &(a, c))| (c + cost(a, target), j))
                    .min()
                    .unwrap();
                links.push(j);
                next.push((target, value));
            }
            prev = next;
            back.push(links);
        }
        let (value, mut j) = prev
            .iter()
            .enumerate()
            .map(|(j, &(a, c))| (c + cost(a, first), j))
            .min()
            .unwrap();
        if value < best {
            best = value;
            answer = vec![first; options.len()];
            for i in (1..options.len()).rev() {
                answer[i] = options[i][j];
                j = back[i - 1][j];
            }
        }
    }
    answer
}
fn guide_pair(r: i32, iv: [i32; 4], prev: [i32; 2], i: usize) -> [i32; 2] {
    let mut guide = [0; 2];
    for v in 0..2 {
        let third = near(r + iv[1], prev[v], 50, 76);
        let seventh = near(r + iv[3], prev[v], 50, 76);
        guide[v] = if (i == 0 && v == 0)
            || (i > 0 && (third - prev[v]).abs() <= (seventh - prev[v]).abs())
        {
            third
        } else {
            seventh
        };
    }
    if (guide[0] - guide[1]).rem_euclid(12) == 0 {
        let other = if (guide[0] - r).rem_euclid(12) == iv[1] {
            iv[3]
        } else {
            iv[1]
        };
        guide[1] = near(r + other, prev[1], 50, 76);
    }
    guide
}
fn arrange(scale: &[Pitch], chart: &[(usize, usize)]) -> Vec<Bar> {
    let mut bars = Vec::new();
    let mut piano = Vec::new();
    let mut bass = Vec::new();
    let mut prev = [60, 66];
    for (i, &(degree, q)) in chart.iter().enumerate() {
        let r = root(scale[degree].m);
        let next = root(scale[chart[(i + 1) % chart.len()].0].m);
        let iv = intervals(QUAL[q]);
        let guide = guide_pair(r, iv, prev, i);
        prev = guide;
        let mut variants = Vec::new();
        for low in 53..=66 {
            let mut chord = [iv[1], iv[2], iv[3]].map(|n| low + (r + n - low).rem_euclid(12));
            chord.sort_unstable();
            if chord[0] == low && chord[2] <= 76 {
                variants.push(chord)
            }
        }
        piano.push(variants);
        for (k, offset) in iv.iter().enumerate() {
            let mut options = Vec::new();
            for x in 28..=50 {
                let change = (x - r - offset).rem_euclid(12) != 0;
                if !change || (k == 3 && matches!((x - next).rem_euclid(12), 1 | 2 | 10 | 11)) {
                    options.push((x, change))
                }
            }
            bass.push(options);
        }
        bars.push(Bar {
            root: r,
            iv,
            walk: [0; 4],
            piano: [0; 3],
            guide,
        });
    }
    let walk = cycle(&bass, |(a, _), (b, sub)| {
        25 * ((a - b).pow(2) + if a == b { 16 } else { 0 } + if sub { 24 } else { 0 })
            + (b - 37).abs()
    });
    let keys = cycle(&piano, |a, b| {
        200 * (0..3).map(|j| (a[j] - b[j]).abs()).sum::<i32>() + (b[1] - 62).abs()
    });
    for (i, bar) in bars.iter_mut().enumerate() {
        bar.piano = keys[i];
        bar.walk = std::array::from_fn(|j| walk[4 * i + j].0);
    }
    bars
}
pub fn guides(
    scale: &[Pitch],
    chart: &[(usize, usize)],
    abc: bool,
    voice: usize,
) -> Vec<(String, i32)> {
    let mut prev = [60, 66];
    chart
        .iter()
        .enumerate()
        .map(|(i, &(d, q))| {
            let r = root(scale[d].m);
            let iv = intervals(QUAL[q]);
            prev = guide_pair(r, iv, prev, i);
            let m = prev[voice];
            let third = (m - r).rem_euclid(12) == iv[1];
            let j = (scale[d].j + if third { 2 } else { 6 }) % 7;
            let delta = (m - BASE[j] + 6).rem_euclid(12) - 6;
            (
                format!("{}{}", if abc { ABC[j] } else { SOL[j] }, acc(delta)),
                m,
            )
        })
        .collect()
}
struct Plan {
    bars: Vec<Bar>,
    style: usize,
    bass: usize,
    kicks: Vec<f32>,
    back: Vec<f32>,
    keys: Vec<f32>,
    solo: Option<usize>,
}
impl App {
    fn combo_settings(&self) -> Settings {
        Settings {
            levels: self.mix.map(|x| x as f32 / 100.),
            fx: self.fx.map(|x| x as f32 / 100.),
            volume: self.p["volume"].n() as f32 / 100.,
            bpm: self.bpm(),
            choices: self.combo,
            training: self.study.band_training,
        }
    }
    fn arrangement(&self, solo: Option<usize>) -> Plan {
        let style = self.idx[15];
        let row = &self.c.styles[style];
        Plan {
            bars: arrange(&self.major(), &self.chart()),
            style,
            bass: self.idx[16],
            kicks: nums(row[1]),
            back: nums(row[2]),
            keys: nums(row[3]),
            solo,
        }
    }
    pub fn apply_combo(&mut self) -> bool {
        let s = self.combo_settings();
        if let Some(Play {
            out: Output::Band(b),
            ..
        }) = &self.play
        {
            let _ = b.tx.send(s);
            true
        } else {
            false
        }
    }
    pub fn start_combo(&mut self, solo: Option<usize>) {
        self.stop();
        let plan = self.arrangement(solo);
        let beats = plan.bars.len() as f32 * 4.;
        if beats == 0. {
            self.say("Añade primero un acorde.");
            return;
        }
        #[cfg(test)]
        if self.window.is_null() {
            return;
        }
        let settings = self.combo_settings();
        let Some(out) = Stream::start(plan, settings) else {
            self.say("No se pudo abrir la salida estéreo de Windows.");
            return;
        };
        self.play = Some(Play {
            out: Output::Band(out),
            start: Instant::now(),
            beat: 0.,
            beats,
            lead: 0.,
            repeat: solo.is_none(),
            action: solo.map_or(("band", 0), |i| ("voices", i as i32)),
            bpm: self.bpm(),
        });
    }
}

#[derive(Clone, Copy)]
struct Event {
    at: f32,
    kind: usize,
    key: i32,
    duration: f32,
    gain: f32,
    pan: f32,
    variant: usize,
}
fn swing(bpm: i32) -> f32 {
    (0.69 - (bpm - 80) as f32 * 0.0012).clamp(0.53, 0.70)
}
impl Plan {
    fn schedule(&self, n: usize, s: Settings, events: &mut Vec<Event>) {
        events.clear();
        let bars = self.bars.len();
        let i = n % bars;
        let b = &self.bars[i];
        let style = self.style;
        let turn = n / bars;
        let jazz = matches!(style, 0 | 3 | 9);
        let triplet = if jazz { swing(s.bpm) } else { 0.5 };
        let shuffle = |x: f32| {
            if jazz && (0.49..0.68).contains(&x.fract()) {
                x.floor() + triplet
            } else {
                x
            }
        };
        let mut push = |at, kind, key, duration, gain, pan, variant| {
            events.push(Event {
                at,
                kind,
                key,
                duration,
                gain,
                pan,
                variant,
            })
        };
        if let Some(v) = self.solo {
            if n < bars {
                push(0., 0, b.root, 3.85, 0.38, 0., 0);
                push(0., 2, b.guide[v], 3.92, 0.52, 0., 1);
            }
            return;
        }
        let phrase = n % 4;
        let end = i == bars - 1 || phrase == 3;
        let brush = style == 9;
        let latin = matches!(style, 5 | 8);
        let electric = matches!(style, 2 | 4 | 5 | 6 | 7);
        let random = (n as u32).wrapping_mul(2654435761).rotate_left(7);
        let intensity = 0.94 + ((random >> 16) % 9) as f32 * 0.013;
        for (j, &x) in self.kicks.iter().enumerate() {
            let g = if jazz { 0.22 } else { 0.44 };
            push(
                shuffle(x),
                3,
                60,
                0.,
                g * if j == 0 { 1. } else { 0.78 } * intensity,
                0.,
                (n + j) % 3,
            )
        }
        let back = if style == 5 && n % 2 == 1 {
            &[1., 2.][..]
        } else {
            &self.back[..]
        };
        for (j, &x) in back.iter().enumerate() {
            let k = if brush {
                10
            } else if latin {
                12
            } else {
                4
            };
            push(
                shuffle(x),
                k,
                60,
                0.,
                if jazz { 0.18 } else { 0.33 } * intensity,
                -0.14,
                if latin {
                    (n + j) % 2
                } else if brush {
                    (n + j) % 3
                } else if jazz {
                    (j + n) % 2
                } else {
                    2 + (j + n) % 2
                },
            );
        }
        if brush {
            for j in 0..2 {
                push(j as f32 * 2., 11, 60, 0., 0.19, -0.09, (n + j) % 2)
            }
        }
        if latin {
            for (j, x) in [0.75, 2.5, 3.5].into_iter().enumerate() {
                push(
                    x,
                    13,
                    60,
                    0.,
                    if j == 1 { 0.23 } else { 0.14 },
                    0.24,
                    (j + n) % 2,
                )
            }
        }
        for j in 0..4 {
            let at = j as f32;
            let accent = j % 2 == 1;
            if jazz {
                let bell = style == 0 && phrase == 2 && j == 0;
                push(
                    at,
                    if bell { 6 } else { 5 },
                    60,
                    0.,
                    if brush {
                        0.095
                    } else if accent {
                        0.22
                    } else {
                        0.16
                    },
                    0.25,
                    if bell { turn % 2 } else { (n + j) % 4 },
                );
                if accent {
                    push(
                        at,
                        9,
                        60,
                        0.,
                        if brush { 0.10 } else { 0.22 },
                        -0.27,
                        (j / 2 + n) % 2,
                    );
                    if !brush || j == 3 {
                        push(at + triplet, 5, 60, 0., 0.115, 0.24, (n + j + 1) % 4)
                    }
                }
            } else {
                push(
                    at,
                    7,
                    60,
                    0.,
                    if accent { 0.195 } else { 0.14 },
                    -0.23,
                    (j + n) % 3,
                );
                let open = j == 3 && n % 2 == 1;
                push(
                    at + 0.5,
                    if open { 8 } else { 7 },
                    60,
                    0.,
                    if open { 0.18 } else { 0.095 },
                    -0.25,
                    if open { turn % 2 } else { (n + j + 1) % 3 },
                );
            }
        }
        if end && !brush && (bars > 1 || n % 4 == 3) {
            let k = if latin { 13 } else { 4 };
            push(3.25, k, 60, 0., 0.105, -0.12, 0);
            push(
                if jazz { 3. + triplet } else { 3.75 },
                k,
                60,
                0.,
                0.205,
                -0.08,
                1,
            );
        }
        let sax = s.choices.sax && n % 4 < 2;
        for (j, &x) in self.keys.iter().enumerate() {
            if (sax && j > 0)
                || (style == 0 && phrase == 1 && j == 1)
                || (end && j > 1 && j + 1 == self.keys.len())
            {
                continue;
            }
            let x = shuffle(x);
            let length = match style {
                1 | 2 | 5 | 8 => 0.38,
                4 | 9 => 1.62,
                7 => 0.92,
                _ => {
                    if j == 0 {
                        0.82
                    } else {
                        0.52
                    }
                }
            };
            let mut chord = b.piano;
            if s.choices.colors && b.iv[2] == 7 {
                // Keep third and seventh. Substitute a ninth or a thirteenth for the fifth.
                for p in &mut chord {
                    if (*p - b.root).rem_euclid(12) == 7 {
                        *p = near(
                            b.root + if b.iv[1] == 4 && b.iv[3] == 10 { 9 } else { 2 },
                            *p,
                            54,
                            77,
                        );
                    }
                }
                chord.sort_unstable()
            }
            for (v, &note) in chord.iter().enumerate() {
                let delay = (v as f32 * 0.005) * s.bpm as f32 / 60.;
                let strength = if j == 0 { 1. } else { 0.76 };
                push(
                    x + delay,
                    2,
                    note,
                    length,
                    0.235 * strength * intensity * if sax { 0.7 } else { 1. },
                    -0.08 + (note - 62) as f32 * 0.012,
                    usize::from(!brush && (j + n + v) % 4 == 0),
                );
            }
        }
        if sax {
            for (j, t) in [0., 1. + triplet, 2.].into_iter().enumerate() {
                let note = b.piano[if n % 2 == 0 { j } else { 2 - j }];
                push(
                    t,
                    14,
                    near(note, 67, 58, 77),
                    if j == 0 {
                        1.2
                    } else if j == 1 {
                        0.28
                    } else {
                        1.45
                    },
                    0.27,
                    0.15,
                    0,
                )
            }
        }
        let length = match self.bass {
            0 => 4,
            3 => 1,
            _ => 2,
        };
        for j in (0..4).step_by(length) {
            let key = match self.bass {
                0 => b.root,
                1 => b.root + if j == 0 { 0 } else { b.iv[2] },
                2 => near(b.guide[j / 2], 38, 28, 50),
                _ => b.walk[j],
            };
            let gate = if matches!(style, 2 | 7) {
                0.64
            } else if jazz {
                0.94
            } else {
                0.86
            };
            let g =
                [0.56, 0.45, 0.45, 0.38][self.bass] * if j == 0 { 1. } else { 0.91 } * intensity;
            push(
                j as f32,
                usize::from(electric),
                key,
                length as f32 * gate,
                g,
                0.,
                usize::from(!electric && (j + n) % 3 == 2),
            )
        }
        events.sort_unstable_by(|a, b| a.at.total_cmp(&b.at));
    }
}

struct Voice {
    sample: Sample,
    pos: f64,
    step: f64,
    left: usize,
    fade: usize,
    channel: usize,
    gain: [f32; 2],
}
impl Voice {
    fn new(e: Event, sample: Sample, bpm: i32) -> Self {
        let step = sample.scale * 2f64.powf((e.key - sample.key) as f64 / 12.);
        let channel = match e.kind {
            0 | 1 => 0,
            2 | 14 => 2,
            _ => 1,
        };
        let fade = match e.kind {
            0 | 1 => 1500,
            2 => 6300,
            14 => 2400,
            _ => 800,
        };
        let left = if e.duration > 0. {
            (e.duration * 60. * RATE as f32 / bpm as f32) as usize + fade / 2
        } else {
            usize::MAX
        };
        let gain = [(1. - e.pan).sqrt() * e.gain, (1. + e.pan).sqrt() * e.gain];
        Self {
            sample,
            pos: 0.,
            step,
            left,
            fade,
            channel,
            gain,
        }
    }
    fn tick(&mut self, stems: &mut [[f32; 2]; 3]) -> bool {
        let i = self.pos as usize;
        if i + 1 >= self.sample.frames || self.left == 0 {
            return false;
        }
        let a = self.sample.pair(i);
        let b = self.sample.pair(i + 1);
        let x = (self.pos - i as f64) as f32;
        let release = if self.left < self.fade {
            self.left as f32 / self.fade as f32
        } else {
            1.
        };
        for (j, c) in stems[self.channel].iter_mut().enumerate() {
            *c += (a[j] + (b[j] - a[j]) * x) * self.gain[j] * release;
        }
        self.pos += self.step;
        self.left -= 1;
        true
    }
}
struct Room {
    left: Vec<f32>,
    right: Vec<f32>,
    l: usize,
    r: usize,
    echo: Vec<[f32; 2]>,
    cursor: usize,
    env: f32,
    low: [f32; 2],
    wet: f32,
    fx: [f32; 3],
    volume: f32,
}
impl Room {
    fn new(s: Settings) -> Self {
        Self {
            left: vec![0.; 1867],
            right: vec![0.; 2293],
            l: 0,
            r: 0,
            echo: vec![[0.; 2]; RATE * 2],
            cursor: 0,
            env: 0.,
            low: [0.; 2],
            wet: 0.,
            fx: s.fx,
            volume: s.volume,
        }
    }
    fn process(
        &mut self,
        mut stems: [[f32; 2]; 3],
        s: Settings,
        level: [f32; 3],
        chorus: usize,
        delay: usize,
    ) -> [f32; 2] {
        for j in 0..3 {
            self.fx[j] += (s.fx[j] - self.fx[j]) * 0.002
        }
        self.volume += (s.volume - self.volume) * 0.002;
        self.wet += ((if s.choices.dry { 0. } else { 0.135 }) - self.wet) * 0.002;
        let bass = stems[0][0].abs();
        self.env += (bass - self.env) * if bass > self.env { 0.004 } else { 0.00022 };
        let comp = 1. / (1. + self.fx[0] * (self.env - 0.16).max(0.) * 3.);
        let early = [self.left[self.l], self.right[self.r]];
        let mut out = [0.; 2];
        let len = self.echo.len();
        for j in 0..2 {
            // Clear the low piano register. Pedals never touch live monitoring.
            self.low[j] += (stems[2][j] - self.low[j]) * 0.018;
            stems[2][j] -= self.low[j] * 0.55;
            let key = stems[2][j]
                + self.echo[(len + self.cursor - chorus) % len][1 - j] * self.fx[1] * 0.28
                + self.echo[(len + self.cursor - delay) % len][j] * self.fx[2] * 0.32;
            self.echo[self.cursor][j] = key;
            let dry = stems[0][j] * comp * level[0] + stems[1][j] * level[1] + key * level[2];
            let send = stems[1][j] * level[1] * 0.52 + key * level[2];
            let reverb = send + 0.31 * early[j] + 0.26 * early[1 - j];
            if j == 0 {
                self.left[self.l] = reverb
            } else {
                self.right[self.r] = reverb
            }
            let val = (dry + early[j] * self.wet) * self.volume * 1.48;
            out[j] = if val.abs() < 0.72 {
                val
            } else {
                val.signum() * (0.72 + 0.24 * ((val.abs() - 0.72) / 0.24).tanh())
            };
        }
        self.l = (self.l + 1) % self.left.len();
        self.r = (self.r + 1) % self.right.len();
        self.cursor = (self.cursor + 1) % len;
        out
    }
}

struct Engine {
    plan: Plan,
    bank: Vec<Sample>,
    active: Vec<Voice>,
    events: Vec<Event>,
    ev: usize,
    bar: usize,
    phase: f64,
    bpm: i32,
    level: [f32; 3],
    room: Room,
    frames: usize,
    training_from: Option<usize>,
}
impl Engine {
    fn new(plan: Plan, s: Settings) -> Self {
        Self {
            plan,
            bank: bank(),
            active: Vec::with_capacity(96),
            events: Vec::with_capacity(64),
            ev: 0,
            bar: 0,
            phase: 0.,
            bpm: s.bpm,
            level: [0.; 3],
            room: Room::new(s),
            frames: 0,
            training_from: None,
        }
    }
    fn beat(&self) -> f64 {
        self.bar as f64 * 4. + self.phase
    }
    fn render(&mut self, s: Settings, out: &mut [i16]) {
        if !s.training {
            self.training_from = None
        }
        let mut delay = (RATE as f32 * 45. / self.bpm as f32) as usize;
        let chorus = (670. + 135. * (self.frames as f64 * 0.00009).sin()) as usize;
        for frame in out.chunks_exact_mut(2) {
            if self.frames == 0 || self.phase >= 4. {
                if self.frames > 0 {
                    self.phase -= 4.;
                    self.bar += 1;
                }
                self.ev = 0;
                self.bpm = s.bpm;
                self.plan.schedule(self.bar, s, &mut self.events);
            }
            let turn = self.bar / self.plan.bars.len();
            let mut gains = s.levels;
            if self.plan.solo.is_some() {
                gains = [0.52, 0., 0.74]
            } else if s.training {
                let start = *self.training_from.get_or_insert(turn);
                gains[0] = (gains[0] - 0.16 * turn.saturating_sub(start) as f32).max(0.);
            } else if s.choices.mine {
                gains[0] = 0.
            }
            for (g, &target) in self.level.iter_mut().zip(&gains) {
                *g += (target - *g) * 0.003;
            }
            while self.ev < self.events.len() && self.events[self.ev].at as f64 <= self.phase {
                let e = self.events[self.ev];
                self.ev += 1;
                if e.kind == 7 || e.kind == 9 {
                    for v in self.active.iter_mut().filter(|v| v.sample.kind == 8) {
                        v.left = v.left.min(550)
                    }
                }
                if let Some(&sample) = self
                    .bank
                    .iter()
                    .filter(|a| a.kind == e.kind)
                    .min_by_key(|a| (a.key.abs_diff(e.key), a.variant.abs_diff(e.variant)))
                {
                    if self.active.len() < 96 {
                        self.active.push(Voice::new(e, sample, self.bpm))
                    }
                }
            }
            let mut stems = [[0.; 2]; 3];
            self.active.retain_mut(|v| v.tick(&mut stems));
            let lr = self.room.process(stems, s, self.level, chorus, delay);
            for j in 0..2 {
                frame[j] = (lr[j] * 32767.) as i16
            }
            self.frames += 1;
            let old = self.phase;
            self.phase += self.bpm as f64 / (RATE * 60) as f64;
            if self.bpm != s.bpm && self.phase as usize != old as usize {
                self.bpm = s.bpm;
                delay = (RATE as f32 * 45. / self.bpm as f32) as usize;
            }
        }
    }
}
pub struct Stream {
    tx: mpsc::Sender<Settings>,
    beat: Arc<AtomicU32>,
    alive: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
    initial: i32,
}
impl Stream {
    fn start(plan: Plan, s: Settings) -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        let (ready, wait) = mpsc::sync_channel(1);
        let beat = Arc::new(AtomicU32::new(0));
        let pos = beat.clone();
        let alive = Arc::new(AtomicBool::new(true));
        let run = alive.clone();
        let handle = thread::Builder::new()
            .name("Pulso · Trío".into())
            .spawn(move || {
                let mut engine = Engine::new(plan, s);
                let mut settings = s;
                // The worker alone owns the device and the pinned buffers, including during reset.
                unsafe {
                    use windows_sys::Win32::{
                        Foundation::CloseHandle,
                        System::Threading::{CreateEventW, WaitForSingleObject},
                    };
                    let event = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
                    if event.is_null() {
                        return;
                    }
                    let fmt = WAVEFORMATEX {
                        wFormatTag: 1,
                        nChannels: 2,
                        nSamplesPerSec: RATE as u32,
                        nAvgBytesPerSec: RATE as u32 * 4,
                        nBlockAlign: 4,
                        wBitsPerSample: 16,
                        cbSize: 0,
                    };
                    let mut h = std::ptr::null_mut();
                    if waveOutOpen(&mut h, WAVE_MAPPER, &fmt, event as usize, 0, CALLBACK_EVENT)
                        != 0
                    {
                        CloseHandle(event);
                        return;
                    }
                    let mut blocks = vec![[0i16; BLOCK * 2]; BUFFERS];
                    let mut headers = vec![WAVEHDR::default(); BUFFERS];
                    let len = std::mem::size_of::<WAVEHDR>() as u32;
                    let mut prepared = 0;
                    for (head, data) in headers.iter_mut().zip(&mut blocks) {
                        head.lpData = data.as_mut_ptr().cast();
                        head.dwBufferLength = (BLOCK * 4) as u32;
                        if waveOutPrepareHeader(h, head, len) != 0 {
                            break;
                        }
                        prepared += 1;
                    }
                    let mut queue = 0usize;
                    let mut ends = [0f64; BUFFERS];
                    let mut last = Instant::now();
                    while prepared == BUFFERS && run.load(Ordering::Acquire) {
                        let i = queue % BUFFERS;
                        if queue >= BUFFERS
                            && std::ptr::read_volatile(&raw const headers[i].dwFlags) & WHDR_DONE
                                == 0
                        {
                            if last.elapsed().as_secs_f32() > 1.5 {
                                break;
                            }
                            WaitForSingleObject(event, 20);
                            continue;
                        }
                        last = Instant::now();
                        if queue >= BUFFERS {
                            pos.store((ends[i] as f32).to_bits(), Ordering::Relaxed);
                        }
                        while let Ok(next) = rx.try_recv() {
                            settings = next
                        }

                        engine.render(settings, &mut blocks[i]);
                        ends[i] = engine.beat();
                        if waveOutWrite(h, &mut headers[i], len) != 0 {
                            break;
                        }
                        queue += 1;
                        if queue == BUFFERS {
                            let _ = ready.send(true);
                        }
                    }
                    run.store(false, Ordering::Release);
                    waveOutReset(h);
                    for head in headers.iter_mut().take(prepared) {
                        waveOutUnprepareHeader(h, head, len);
                    }
                    waveOutClose(h);
                    CloseHandle(event);
                }
            })
            .ok()?;
        let stream = Self {
            tx,
            beat,
            alive,
            thread: Some(handle),
            initial: s.bpm,
        };
        wait.recv_timeout(std::time::Duration::from_secs(3))
            .ok()
            .map(|_| stream)
    }
    pub fn beats(&self) -> f32 {
        f32::from_bits(self.beat.load(Ordering::Relaxed))
    }
    pub fn seconds(&self) -> f32 {
        self.beats() * 60. / self.initial as f32
    }
    pub fn failed(&self) -> bool {
        !self.alive.load(Ordering::Acquire)
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        self.alive.store(false, Ordering::Release);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> App {
        let mut a = App::new(crate::data::fresh());
        a.readonly = true;
        a.go(8);
        a
    }
    #[test]
    fn offline_bank_complete() {
        let a = bank();
        assert_eq!(a.len(), 77);
        for id in 0..=14 {
            assert!(a.iter().any(|s| s.kind == id));
        }
        for s in a {
            assert!(s.frames > 3000 && s.channels <= 2 && s.channels > 0);
            assert!(s
                .pcm
                .chunks_exact(2)
                .any(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs() > 10000))
        }
    }
    #[test]
    fn all_charts_voice_leading_and_walking() {
        let mut a = app();
        let (mut wide, mut span, mut total, mut voices) = (0, 0, 0, 0);
        for f in -7..=7 {
            a.f = f;
            for form in 0..4 {
                a.idx[8] = form;
                let p = a.arrangement(None);
                for v in 0..2 {
                    let g = guides(&a.major(), &a.chart(), false, v);
                    assert_eq!(g.len(), p.bars.len());
                    for (b, (_, key)) in p.bars.iter().zip(g) {
                        assert_eq!(key, b.guide[v])
                    }
                }
                for (i, b) in p.bars.iter().enumerate() {
                    let next = &p.bars[(i + 1) % p.bars.len()];
                    assert_eq!(b.walk[0].rem_euclid(12), b.root.rem_euclid(12));
                    for g in b.guide {
                        assert!(b.iv.contains(&(g - b.root).rem_euclid(12)))
                    }
                    for j in 0..3 {
                        assert!(b
                            .piano
                            .iter()
                            .any(|k| (k - b.root).rem_euclid(12) == b.iv[j + 1]));
                        if b.root != next.root {
                            total += (next.piano[j] - b.piano[j]).abs();
                            voices += 1;
                        }
                    }
                    for j in 0..4 {
                        let d =
                            (b.walk[j] - if j < 3 { b.walk[j + 1] } else { next.walk[0] }).abs();
                        if d >= 7 {
                            wide += 1
                        }
                        span = span.max(d)
                    }
                }
            }
        }
        println!(
            "saltos >=7 {wide}, máximo {span}, movimiento voces {:.2}",
            total as f32 / voices as f32
        );
        assert!(wide < 150 && span <= 9 && total < 2 * voices);
        a.f = 0;
        a.idx[8] = 1;
        assert_eq!(guides(&a.major(), &a.chart(), false, 0)[2].0, "Mi♭");
        a.idx[8] = 4;
        a.plan = vec![(0, 2); 24];
        assert_eq!(a.arrangement(None).bars.len(), 24);
        a.plan.clear();
        assert!(a.arrangement(None).bars.is_empty());
    }
    #[test]
    fn ten_styles_variation_and_stereo() {
        let mut a = app();
        a.idx[16] = 3;
        assert_eq!(a.c.styles.len(), 10);
        for i in 0..a.c.styles.len() {
            a.idx[15] = i;
            let mut s = a.combo_settings();
            s.bpm = 220;
            s.levels = [0., 0.7, 0.];
            let mut e = Engine::new(a.arrangement(None), s);
            let size = (RATE * 240 / 220) * 2;
            let mut x = vec![0i16; 2 * size];
            e.render(s, &mut x);
            assert!(x.chunks_exact(2).any(|a| a[0] != a[1]));
            assert_ne!(&x[..size], &x[size..]);
            let peak = x.iter().map(|a| a.unsigned_abs()).max().unwrap();
            assert!((500..31500).contains(&peak));
        }
    }
    #[test]
    fn live_mix_does_not_reset() {
        let mut a = app();
        a.idx[16] = 3;
        let mut s = a.combo_settings();
        s.bpm = 120;
        let mut e = Engine::new(a.arrangement(None), s);
        let mut data = vec![0i16; RATE * 2];
        e.render(s, &mut data);
        assert!((e.beat() - 2.).abs() < 0.001);
        s.choices.mine = true;
        s.choices.sax = true;
        s.fx = [0.7, 0.2, 0.4];
        s.bpm = 180;
        e.render(s, &mut data);
        assert!((4.48..5.01).contains(&e.beat()) && e.level[0] < 0.001);
        assert!(data.iter().any(|x| *x != 0));
        s.choices.mine = false;
        s.levels[1] = 0.;
        e.render(s, &mut data);
        assert!(e.level[0] > 0.6 && e.level[1] < 0.001);
    }
    #[test]
    fn stage_balance_and_clock() {
        // Set PULSO_LONG_AUDIO in optimized builds for a twenty-minute stress pass.
        if std::env::var_os("PULSO_LONG_AUDIO").is_none() {
            return;
        }
        let mut a = app();
        a.idx[16] = 3;
        let mut seconds = 0;
        let mut data = vec![0i16; BLOCK * 2];
        for i in 0..10 {
            a.idx[15] = i;
            let mut s = a.combo_settings();
            s.bpm = 120;
            let mut e = Engine::new(a.arrangement(None), s);
            let mut sum = 0.;
            let mut peak = 0;
            for step in 0..12000 {
                if step == 4000 {
                    s.choices.sax = true;
                    s.choices.colors = true;
                    s.bpm = 180
                }
                if step == 8000 {
                    s.training = true;
                    s.bpm = 60;
                    s.fx = [0.4, 0.22, 0.18]
                }
                e.render(s, &mut data);
                for x in &data {
                    sum += (*x as f64 / 32768.).powi(2);
                    peak = peak.max(x.unsigned_abs());
                }
            }
            seconds += 120;
            println!(
                "{} RMS {:.2} dBFS, pico {}, beats {:.3}",
                a.c.styles[i][0],
                10. * (sum / (120. * 96000.)).log10(),
                peak,
                e.beat()
            );
            assert!(peak < 31500 && (e.beat() - 240.).abs() < 1.0 && e.active.len() < 96);
        }
        assert_eq!(seconds, 1200);
    }
}

#[cfg(test)]
#[test]
#[ignore = "Requires a local Windows output device. Sends silence only."]
fn silent_output_clock() {
    let mut a = App::new(crate::data::fresh());
    a.readonly = true;
    a.go(8);
    let mut s = a.combo_settings();
    s.volume = 0.;
    s.bpm = 120;
    let stream = Stream::start(a.arrangement(None), s).expect("stereo output");
    thread::sleep(std::time::Duration::from_millis(1250));
    let before = stream.beats();
    assert!(before > 1.);
    s.bpm = 180;
    s.choices.mine = true;
    stream.tx.send(s).unwrap();
    thread::sleep(std::time::Duration::from_millis(1600));
    let after = stream.beats();
    println!("reloj de Windows {before:.2} -> {after:.2}");
    assert!(after - before > 3.45 && after - before < 5.40 && !stream.failed())
}
