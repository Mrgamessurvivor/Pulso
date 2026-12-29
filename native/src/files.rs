use crate::{draw::wide, music::Line};
use std::{
    ffi::OsString,
    io::Read,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{Controls::Dialogs::*, WindowsAndMessaging::*},
};
pub fn confirm(h: HWND, s: &str) -> bool {
    unsafe {
        MessageBoxW(
            h,
            wide(s).as_ptr(),
            wide("Pulso").as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
    }
}
pub fn dialog(h: HWND, key: &str) -> Option<PathBuf> {
    unsafe {
        let (filter, ext, title) = match key {
            "music" => (
                "MIDI y MusicXML\0*.mid;*.midi;*.xml;*.musicxml\0\0",
                "mid",
                "Abrir partitura",
            ),
            "wav" => ("Audio WAV\0*.wav\0\0", "wav", "Guardar toma"),
            "gif" => ("Animación GIF\0*.gif\0\0", "gif", "Guardar ejercicio"),
            "metrics" => ("Métricas anónimas\0*.json\0\0", "json", "Pulso-metricas"),
            _ => ("Progreso de Pulso\0*.json\0\0", "json", "Progreso"),
        };
        let filter = wide(filter);
        let ext = wide(ext);
        let title = wide(title);
        let open = matches!(key, "import" | "music");
        let mut buf = [0u16; 4096];
        let mut o = OPENFILENAMEW::default();
        o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = h;
        o.lpstrFilter = filter.as_ptr();
        o.lpstrDefExt = ext.as_ptr();
        o.lpstrTitle = title.as_ptr();
        o.lpstrFile = buf.as_mut_ptr();
        o.nMaxFile = 4096;
        o.Flags = OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_EXPLORER
            | if open {
                OFN_FILEMUSTEXIST
            } else {
                OFN_OVERWRITEPROMPT
            };
        let ok = if open {
            GetOpenFileNameW(&mut o)
        } else {
            GetSaveFileNameW(&mut o)
        };
        (ok != 0).then(|| {
            PathBuf::from(OsString::from_wide(
                &buf[..buf.iter().position(|x| *x == 0).unwrap_or(buf.len())],
            ))
        })
    }
}
pub fn bounded(p: &Path, n: u64) -> Result<Vec<u8>, String> {
    let mut a = vec![];
    std::fs::File::open(p)
        .and_then(|f| f.take(n + 1).read_to_end(&mut a))
        .map_err(|_| "No se pudo abrir el archivo.")?;
    if a.len() as u64 > n {
        Err("El archivo excede el límite de tamaño.".into())
    } else {
        Ok(a)
    }
}
fn word(a: &[u8]) -> Option<usize> {
    Some(u16::from_be_bytes(a.get(..2)?.try_into().ok()?) as usize)
}
fn long(a: &[u8]) -> Option<usize> {
    Some(u32::from_be_bytes(a.get(..4)?.try_into().ok()?) as usize)
}
fn var(a: &[u8], i: &mut usize) -> Option<usize> {
    let mut n = 0;
    for _ in 0..4 {
        let b = *a.get(*i)?;
        *i += 1;
        n = n * 128 + (b & 127) as usize;
        if b < 128 {
            return Some(n);
        }
    }
    None
}
fn midi(a: &[u8]) -> Option<Line> {
    if a.len() < 14 || word(&a[8..])? > 1 || long(&a[4..])? != 6 {
        return None;
    }
    let div = word(&a[12..])?;
    if div == 0 || div > 32767 {
        return None;
    }
    let mut i = 14;
    let mut spans = vec![];
    let mut meter = 4;
    let mut sig = None;
    for _ in 0..word(&a[10..])? {
        if a.get(i..i + 4)? != b"MTrk" {
            return None;
        }
        let size = long(a.get(i + 4..)?)?;
        i += 8;
        let tr = a.get(i..i + size)?;
        i += size;
        let (mut j, mut time, mut status) = (0, 0usize, 0u8);
        let mut playing = None;
        while j < tr.len() {
            time += var(tr, &mut j)?;
            if time > 256 * div {
                return None;
            }
            let b = *tr.get(j)?;
            if b >= 128 {
                status = b;
                j += 1
            }
            match status {
                255 => {
                    let ty = *tr.get(j)?;
                    j += 1;
                    let len = var(tr, &mut j)?;
                    let d = tr.get(j..j + len)?;
                    if ty == 88 {
                        let pair = (*d.first()?, *d.get(1)?);
                        if sig.is_some_and(|s| s != pair) {
                            return None;
                        }
                        sig = Some(pair);
                        meter = match pair {
                            (4, 2) => 4,
                            (3, 2) | (6, 3) => 3,
                            _ => return None,
                        }
                    }
                    j += len;
                    status = 0
                }
                240 | 247 => {
                    let n = var(tr, &mut j)?;
                    j += n;
                    status = 0
                }
                128..=239 => {
                    let ty = status >> 4;
                    let m = *tr.get(j)?;
                    j += 1;
                    if ty == 12 || ty == 13 {
                        continue;
                    }
                    let v = *tr.get(j)?;
                    j += 1;
                    if ty == 9 && v != 0 {
                        if playing.is_some() {
                            return None;
                        }
                        playing = Some((time, m))
                    } else if ty == 8 || ty == 9 {
                        if let Some((t, p)) = playing.take() {
                            if m != p || spans.len() >= 256 {
                                return None;
                            }
                            spans.push((t, time, m))
                        }
                    }
                }
                _ => return None,
            }
        }
        if playing.is_some() || j > tr.len() {
            return None;
        }
    }
    spans.sort();
    let mut l = Line::new(vec![]);
    l.meter = meter;
    l.compound = sig == Some((6, 3));
    let mut prev = 0;
    for (start, end, m) in spans {
        let tick = |v: usize| (v * 2 + div / 2) / div;
        let a = tick(start);
        let b = tick(end);
        if a < prev || b <= a {
            return None;
        }
        if a > prev {
            l.notes.push(0);
            l.dur.push((a - prev) as f32 / 2.)
        }
        l.notes.push(m as i32);
        l.dur.push((b - a) as f32 / 2.);
        prev = b
    }
    Some(l)
}
fn tag<'a>(s: &'a str, n: &str) -> Option<&'a str> {
    Some(
        s.split_once(&format!("<{n}>"))?
            .1
            .split_once(&format!("</{n}>"))?
            .0
            .trim(),
    )
}
fn xml(s: &str) -> Option<Line> {
    if !s.contains("<score-partwise")
        || s.matches("<part ").count() != 1
        || [
            "<chord",
            "<backup",
            "<forward",
            "<tie ",
            "<repeat",
            "<grace",
            "<time-modification",
            "<!ENTITY",
        ]
        .iter()
        .any(|t| s.contains(t))
        || s.matches("<divisions>").count() > 1
        || s.matches("<beats>").count() > 1
    {
        return None;
    }
    let div = tag(s, "divisions")?.parse::<f32>().ok()?;
    let mut l = Line::new(vec![]);
    l.compound = tag(s, "beat-type") == Some("8");
    l.meter = match (tag(s, "beats"), tag(s, "beat-type")) {
        (Some("3"), Some("4")) | (Some("6"), Some("8")) => 3,
        (None, None) | (Some("4"), Some("4")) => 4,
        _ => return None,
    };
    let mut shift = if tag(s, "octave-change") == Some("-1") {
        -12
    } else {
        0
    };
    for chunk in s.split("<note").skip(1) {
        if !chunk.starts_with('>') && !chunk.starts_with(' ') {
            continue;
        }
        let n = chunk.split_once("</note>")?.0;
        let m = if n.contains("<rest") {
            0
        } else {
            let oct = tag(n, "octave")?.parse::<i32>().ok()?;
            if !(0..=6).contains(&oct) {
                return None;
            }
            let d = tag(n, "alter").unwrap_or("0").parse::<i32>().ok()?;
            if d.abs_diff(0) > 2 {
                return None;
            }
            let p = crate::music::ABC
                .iter()
                .position(|x| Some(*x) == tag(n, "step"))?;
            12 * (oct + 1) + crate::music::BASE[p] + d
        };
        l.notes.push(m);
        l.dur.push(tag(n, "duration")?.parse::<f32>().ok()? / div);
        if l.notes.len() > 256 {
            return None;
        }
    }
    if l.notes.iter().any(|m| *m > 62) && l.notes.iter().all(|m| *m == 0 || *m >= 35) {
        shift = -12
    }
    for n in &mut l.notes {
        if *n != 0 {
            *n += shift
        }
    }
    Some(l)
}
pub fn parse_music(b: &[u8]) -> Option<Line> {
    let l = if b.starts_with(b"MThd") {
        midi(b)?
    } else {
        xml(std::str::from_utf8(b).ok()?)?
    };
    if !l.notes.iter().any(|&x| x != 0)
        || l.notes.iter().any(|&m| m != 0 && !(23..=62).contains(&m))
        || l.len() > 256.
        || l.dur
            .iter()
            .any(|&d| ![0.5, 1., 1.5, 2., 3., 4.].contains(&d))
    {
        return None;
    }
    Some(l)
}
#[test]
fn formats() {
    let midi =
        b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk\0\0\0\x0c\0\x90\x21\x40\x60\x80\x21\0\0\xff\x2f\0";
    assert_eq!(parse_music(midi).unwrap().notes, [33]);
    for n in 0..midi.len() {
        assert!(parse_music(&midi[..n]).is_none())
    }
    let x="<score-partwise><part id='p'><divisions>1</divisions><note><pitch><step>A</step><octave>1</octave></pitch><duration>1</duration></note></part></score-partwise>";
    assert_eq!(parse_music(x.as_bytes()).unwrap().notes, [33]);
    assert!(parse_music(x.replace("<pitch>", "<chord/><pitch>").as_bytes()).is_none());
}
