//! Vector bass notation and frame-based export. All musical time is in quarter notes.
use crate::{app::App, draw::*, music::*};
use windows_sys::Win32::{Foundation::GlobalFree, Graphics::Gdi::*, UI::Controls::Dialogs::*};
pub(crate) fn clef(d: &Canvas, x: i32, y: i32) {
    d.dot(x + 8, y + 2, 11, 11, INK);
    d.dot(x + 17, y, 29, 24, INK);
    d.dot(x + 14, y + 2, 22, 22, PAPER);
    d.dot(x + 8, y + 2, 11, 11, INK);
    for i in 0..26 {
        let t = i as f32 / 25.;
        let x1 = x + 27 - (26. * t * t) as i32;
        let y1 = y + (30. * t) as i32;
        d.dot(x1, y1, (8. - t * 6.) as i32, 4, INK)
    }
    d.dot(x + 39, y - 7, 5, 5, INK);
    d.dot(x + 39, y + 7, 5, 5, INK);
    d.line(x + 10, y, x + 25, y, 1., INK)
}
fn accidental(d: &Canvas, x: i32, y: i32, f: i32) {
    if f < 0 {
        d.line(x - 3, y - 17, x - 3, y + 6, 2., INK);
        d.dot(x + 1, y - 1, 10, 11, INK);
        d.dot(x, y - 1, 5, 7, PAPER);
        d.line(x - 3, y + 6, x + 4, y + 1, 1.6, INK)
    } else if f > 0 {
        for k in [-3, 3] {
            d.line(x + k, y - 13, x + k, y + 13, 1.5, INK);
            d.line(x - 7, y + k + 2, x + 7, y + k - 2, 3., INK)
        }
    } else {
        d.line(x - 4, y - 13, x - 4, y + 7, 1.6, INK);
        d.line(x + 4, y - 6, x + 4, y + 13, 1.6, INK);
        for k in [-4, 5] {
            d.line(x - 4, y + k + 2, x + 4, y + k - 2, 2.5, INK)
        }
    }
}
fn paper(d: &mut Canvas, x: i32, y: i32, w: i32, h: i32, base: i32) {
    d.rect(x, y, w, h, 14, PAPER);
    for i in 0..5 {
        d.line(
            x + 14,
            base - i * 14,
            x + w - 14,
            base - i * 14,
            1.15,
            0x4a4a47,
        )
    }
    d.fit(x + 42, base - 28, |d| clef(d, x + 23, base - 42));
    d.line(x + w - 17, base, x + w - 17, base - 56, 2., INK)
}
pub fn signature(d: &mut Canvas, x: i32, y: i32, w: i32, h: i32, f: i32, t: f32) {
    d.notation(x, y, w, h, |d| {
        let base = y + h / 2 + 28;
        paper(d, x, y, w, h, base);
        let order = if f >= 0 {
            [6, 3, 7, 4, 1, 5, 2]
        } else {
            [2, 5, 1, 4, 0, 3, -1]
        };
        for j in 0..f.unsigned_abs() as usize {
            if t < j as f32 * 0.11 {
                continue;
            }
            let u = x + 110 + j as i32 * 46;
            let v = base - 7 * order[j];
            d.fit(u, v, |d| accidental(d, u, v, f))
        }
    });
}
pub(crate) fn step(m: i32) -> (i32, i32) {
    let p = m % 12;
    let j = BASE.iter().position(|&v| v >= p).unwrap();
    ((m / 12 - 2) * 7 + j as i32 - 4, p - BASE[j])
}
pub fn staff(
    d: &mut Canvas,
    l: &Line,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    selected: usize,
    hidden: bool,
    tabs: bool,
    abc: bool,
    n: i32,
    mut start: usize,
) {
    d.notation(x, y, w, h, |d| {
        let (from, end) = l.window(start, selected);
        start = from;
        let mut base = y + (h - if hidden { 0 } else { 41 }) / 2 + 28;
        let span = &l.notes[start..end];
        if !hidden && h < 191 && span.iter().any(|&m| (1..=25).contains(&m)) {
            base -= 13
        }
        if span.iter().any(|&m| m >= 56) && h < 190 {
            base += 10
        }
        paper(d, x, y, w, h, base);
        d.center(
            x + 72,
            base - 59,
            27,
            32,
            if l.compound {
                "6".into()
            } else {
                l.meter.to_string()
            },
            25,
            INK,
        );
        d.center(
            x + 72,
            base - 31,
            27,
            31,
            if l.compound { "8" } else { "4" },
            25,
            INK,
        );
        let space = (w - 124) / ((end - start).max(1) as i32);
        let mut beat = 0f32;
        let mut memory = [0; 40];
        for (i, (&m, &len)) in l.notes.iter().zip(&l.dur).take(end).enumerate() {
            let bar = beat % l.meter as f32 == 0.;
            beat += len;
            if bar {
                memory.fill(0)
            }
            let (p, alter) = l.plan.spelling.get(i).copied().unwrap_or_else(|| step(m));
            let j = (p + 10).clamp(0, 39) as usize;
            let sign = alter != memory[j];
            if m != 0 {
                memory[j] = alter
            }
            if i < start {
                continue;
            }
            let u = x + 107 + space * (i - start) as i32 + space / 2;
            let v = base - 7 * p;
            let c = if i == selected { 0x00704a } else { INK };
            if bar && i != start {
                d.line(u - space / 2, base - 56, u - space / 2, base, 1.5, INK)
            }
            if i == selected {
                d.rect(u - 23, y + 6, 46, 5, 2, 0x00815a)
            }
            let annotation = l.plan.annotations.get(i).filter(|s| !s.is_empty());
            if let Some(msg) = annotation {
                d.center(u - space / 2, y + h - 25, space, 21, msg, 14, 0xa32c27);
            }
            if m == 0 {
                let by = base - 28;
                d.fit(u, by, |d| {
                    if len >= 2. {
                        d.rect(u - 7, by - if len == 2. { 6 } else { 14 }, 14, 6, 0, c)
                    } else if len < 1. {
                        d.dot(u - 4, by - 7, 7, 7, c);
                        d.line(u - 1, by - 6, u + 6, by - 8, 2., c);
                        d.line(u + 6, by - 8, u, by + 11, 2., c)
                    } else {
                        for ((x1, y1), (x2, y2)) in [
                            ((-3, -13), (4, -5)),
                            ((4, -5), (-3, 1)),
                            ((-3, 1), (4, 8)),
                            ((4, 8), (-3, 6)),
                            ((-3, 6), (-1, 13)),
                        ] {
                            d.line(u + x1, by + y1, u + x2, by + y2, 3., c)
                        }
                    }
                });
                continue;
            }
            d.fit(u, v, |d| {
                for k in (-8..=18).step_by(2) {
                    if (k <= -2 && k >= p) || (k >= 10 && k <= p) {
                        d.line(u - 14, base - k * 7, u + 14, base - k * 7, 1.4, INK)
                    }
                }
                if sign {
                    if alter.abs() > 1 {
                        accidental(d, u - 31, v, alter.signum());
                    }
                    accidental(d, u - 20, v, alter.signum())
                }
                d.dot(u, v, 18, 13, c);
                if len >= 2. {
                    d.dot(u, v, 10, 6, PAPER)
                }
                if len < 4. {
                    let dir = if p < 4 { 1 } else { -1 };
                    let tail = u + dir * 8;
                    let high = v - 37 * dir;
                    d.line(tail, v, tail, high, 2., c);
                    if len < 1. {
                        d.line(tail, high, tail + 10, high + 11 * dir, 3., c);
                        d.line(tail + 10, high + 11 * dir, tail + 9, high + 19 * dir, 2., c)
                    }
                }
                if len == 1.5 || len == 3. {
                    d.dot(u + 16, v - if p % 2 == 0 { 6 } else { 0 }, 5, 5, c)
                }
            });
            let hinted = l.plan.hint == Some(i);
            if hinted || (!hidden && l.plan.hint.is_none()) {
                if !l.plan.only_fret || hinted {
                    d.center(
                        u - space / 2,
                        y + h - 49,
                        space,
                        23,
                        l.display(i, abc),
                        17,
                        c,
                    );
                }
                if (tabs || hinted) && annotation.is_none() {
                    d.center(
                        u - space / 2,
                        y + h - 27,
                        space,
                        18,
                        l.finger(i, n, abc),
                        14,
                        c,
                    )
                }
            }
        }
    });
}
// GIF89a, indexed global palette. Clear before the LZW code width grows.
const PAL: [u32; 16] = [
    BG, SIDE, PANEL, SUB, EDGE, FG, DIM, GREEN, LILAC, ICE, SUN, RED, INK, PAPER, 0x00704a,
    0x646665,
];
fn gif_frame(out: &mut Vec<u8>, c: &Canvas, delay: u16) {
    out.extend([33, 249, 4, 4]);
    out.extend(delay.to_le_bytes());
    out.extend([0, 0, 44, 0, 0, 0, 0]);
    out.extend((c.w as u16).to_le_bytes());
    out.extend((c.h as u16).to_le_bytes());
    out.extend([0, 4]);
    let mut v = vec![];
    let (mut r, mut bits) = (0u32, 0);
    let mut put = |x: u32| {
        r |= x << bits;
        bits += 5;
        while bits >= 8 {
            v.push(r as u8);
            r >>= 8;
            bits -= 8
        }
    };
    let mut cache = vec![255u8; 32768];
    for (i, p) in c.pixels().chunks_exact(4).enumerate() {
        if i % 14 == 0 {
            put(16)
        }
        let idx = (p[0] as usize >> 3) | ((p[1] as usize >> 3) << 5) | ((p[2] as usize >> 3) << 10);
        if cache[idx] == 255 {
            cache[idx] = PAL
                .iter()
                .enumerate()
                .min_by_key(|(_, col)| {
                    (0..3)
                        .map(|j| (((**col >> (j * 8)) & 255) as i32 - p[j] as i32).pow(2))
                        .sum::<i32>()
                })
                .unwrap()
                .0 as u8
        }
        put(cache[idx] as u32)
    }
    put(17);
    if bits > 0 {
        v.push(r as u8)
    }
    for chunk in v.chunks(255) {
        out.push(chunk.len() as u8);
        out.extend(chunk)
    }
    out.push(0)
}
pub fn export_gif(a: &App, path: &std::path::Path) -> Result<(), String> {
    let mut c = Canvas::new(640, 400);
    let mut gif = b"GIF89a".to_vec();
    gif.extend(640u16.to_le_bytes());
    gif.extend(400u16.to_le_bytes());
    gif.extend([0xf3, 0, 0]);
    for color in PAL {
        gif.extend(&color.to_be_bytes()[1..]);
    }
    gif.extend(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00");
    let sc = a.scale();
    let names: Vec<_> = sc
        .iter()
        .map(|x| x.label.clone())
        .chain([sc[0].label.clone()])
        .collect();
    for (i, m) in a.line.notes.iter().enumerate() {
        c.clear();
        c.t(
            63,
            50,
            995,
            "PULSO    /    BAJO Y ARMONÍA JAZZ",
            29,
            GREEN,
            true,
        );
        c.t(
            63,
            133,
            1192,
            format!(
                "{}    ·    {}     /     {} BPM",
                names[0],
                a.c.scales[a.idx[3]][0],
                a.bpm()
            ),
            47,
            FG,
            true,
        );
        let w = 1150 / names.len() as i32;
        for (j, s) in names.iter().enumerate() {
            let x = 63 + j as i32 * w;
            c.rect(x, 264, w - 10, 144, 18, if i == j { GREEN } else { SUB });
            c.center(x, 264, w - 10, 144, s, 32, if i == j { INK } else { FG })
        }
        c.center(
            65,
            477,
            1151,
            118,
            format!(
                "{}     ·     {}",
                names[i],
                position(*m, a.strings(), a.abc())
            ),
            60,
            ICE,
        );
        c.bar(63, 697, 1147, (i + 1) as f32 / names.len() as f32, GREEN);
        gif_frame(&mut gif, &c, (6000. / a.bpm() as f32).round() as u16)
    }
    gif.push(59);
    std::fs::write(path, gif).map_err(|_| "No se pudo guardar el GIF.".into())
}
#[repr(C)]
struct Doc {
    size: i32,
    title: *const u16,
    out: *const u16,
    kind: *const u16,
    mode: u32,
}
#[link(name = "gdi32")]
extern "system" {
    fn StartDocW(dc: HDC, d: *const Doc) -> i32;
    fn StartPage(dc: HDC) -> i32;
    fn EndPage(dc: HDC) -> i32;
    fn EndDoc(dc: HDC) -> i32;
    fn AbortDoc(dc: HDC) -> i32;
}
pub fn print(a: &App) -> Result<(), String> {
    unsafe {
        let mut p = PRINTDLGW::default();
        p.lStructSize = std::mem::size_of::<PRINTDLGW>() as u32;
        p.hwndOwner = a.window;
        p.Flags = PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_HIDEPRINTTOFILE;
        let ok = PrintDlgW(&mut p);
        GlobalFree(p.hDevMode);
        GlobalFree(p.hDevNames);
        if ok == 0 {
            return Ok(());
        }
        let dc = p.hDC;
        let title = wide("Pulso");
        let doc = Doc {
            size: std::mem::size_of::<Doc>() as i32,
            title: title.as_ptr(),
            out: std::ptr::null(),
            kind: std::ptr::null(),
            mode: 0,
        };
        let mut ok = StartDocW(dc, &doc) > 0;
        let w = GetDeviceCaps(dc, HORZRES as i32);
        let h = GetDeviceCaps(dc, VERTRES as i32);
        let width = (w * 9 / 10).min((h - 40) * 4 / 5);
        let mut c = Canvas::new(2560, 1600);
        let systems = a.line.pages();
        for page in 0..systems.len().div_ceil(4) {
            if !ok || StartPage(dc) <= 0 {
                ok = false;
                break;
            }
            c.rect(0, 0, 1280, 800, 0, 0xffffff);
            c.t(
                32,
                9,
                1208,
                format!(
                    "Pulso    /    {}     ·     {} BPM     ·     pág. {}",
                    a.line.title,
                    a.bpm(),
                    page + 1
                ),
                26,
                INK,
                true,
            );
            for i in 0..4 {
                if let Some(&start) = systems.get(page * 4 + i) {
                    staff(
                        &mut c,
                        &a.line,
                        32,
                        60 + i as i32 * 183,
                        1216,
                        176,
                        usize::MAX,
                        a.hidden,
                        a.tabs,
                        a.abc(),
                        a.strings(),
                        start,
                    )
                }
            }
            let mut info = BITMAPINFO::default();
            let b = &mut info.bmiHeader;
            b.biSize = 40;
            b.biWidth = c.w;
            b.biHeight = -c.h;
            b.biBitCount = 32;
            b.biPlanes = 1;
            let written = StretchDIBits(
                dc,
                (w - width) / 2,
                40,
                width,
                width * 5 / 8,
                0,
                0,
                c.w,
                c.h,
                c.pixels().as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ok = written > 0 && EndPage(dc) > 0;
        }
        if ok {
            ok = EndDoc(dc) > 0
        } else {
            AbortDoc(dc);
        }
        DeleteDC(dc);
        if ok {
            Ok(())
        } else {
            Err("Impresión cancelada o sin impresora.".into())
        }
    }
}
