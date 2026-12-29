//! Offline data. Keep unknown fields when importing earlier study journals.
use std::{
    collections::BTreeMap as Map,
    fs, io,
    path::{Path, PathBuf},
};
use windows_sys::Win32::Foundation::SYSTEMTIME;
#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(time: *mut SYSTEMTIME);
}
pub fn date() -> String {
    unsafe {
        let mut t = std::mem::zeroed::<SYSTEMTIME>();
        GetLocalTime(&mut t);
        format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
    }
}
pub fn installed_profile() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
        .join("Pulso")
        .join("estudio.json")
}
pub fn home() -> PathBuf {
    if cfg!(feature = "preview") {
        installed_profile().with_file_name("prueba-local.json")
    } else {
        installed_profile()
    }
}
pub fn previous(path: &Path) -> PathBuf {
    path.with_extension("anterior.json")
}
pub fn profile(path: &Path) -> Option<V> {
    if fs::metadata(path).ok()?.len() > 12_000_000 {
        return None;
    }
    read(&fs::read_to_string(path).ok()?)
}
pub fn save_profile(path: &Path, p: &V) -> io::Result<()> {
    let s = export(p);
    if read(&s).is_none() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    if path.try_exists()? {
        let old = profile(path).ok_or(io::ErrorKind::InvalidData)?;
        if old == *p {
            return Ok(());
        }
        save(&previous(path), &export(&old))?;
    }
    save(path, &s)
}
pub fn save(path: &Path, data: &str) -> io::Result<()> {
    save_bytes(path, data.as_bytes())
}
pub fn save_bytes(path: &Path, data: &[u8]) -> io::Result<()> {
    let folder = path.parent().unwrap();
    fs::create_dir_all(folder)?;
    let f = folder.join(format!(".pulso-{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&f)?;
    let result = (|| {
        use io::Write;
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&f, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(f);
    }
    result
}
#[derive(Debug, Clone, Default, PartialEq)]
pub enum V {
    #[default]
    Null,
    Bool(bool),
    N(f64),
    S(String),
    A(Vec<V>),
    O(Map<String, V>),
}
impl From<&str> for V {
    fn from(s: &str) -> Self {
        V::S(s.into())
    }
}
impl From<String> for V {
    fn from(s: String) -> Self {
        V::S(s)
    }
}
impl From<i32> for V {
    fn from(i: i32) -> Self {
        V::N(i as f64)
    }
}
impl From<usize> for V {
    fn from(i: usize) -> Self {
        V::N(i as f64)
    }
}
impl From<bool> for V {
    fn from(b: bool) -> Self {
        V::Bool(b)
    }
}
impl std::ops::Index<&str> for V {
    type Output = V;
    fn index(&self, k: &str) -> &V {
        if let V::O(m) = self {
            m.get(k).unwrap_or(&V::Null)
        } else {
            &V::Null
        }
    }
}
impl std::ops::IndexMut<&str> for V {
    fn index_mut(&mut self, k: &str) -> &mut V {
        if !matches!(self, V::O(_)) {
            *self = V::O(Map::new())
        }
        let V::O(m) = self else { unreachable!() };
        m.entry(k.to_owned()).or_default()
    }
}
impl V {
    pub fn n(&self) -> i32 {
        if let V::N(n) = self {
            *n as i32
        } else {
            0
        }
    }
    pub fn yes(&self) -> bool {
        *self == V::Bool(true)
    }
    pub fn s(&self) -> &str {
        if let V::S(s) = self {
            s
        } else {
            ""
        }
    }
    pub fn arr(&self) -> &[V] {
        if let V::A(a) = self {
            a
        } else {
            &[]
        }
    }
    pub fn list(&mut self) -> &mut Vec<V> {
        if !matches!(self, V::A(_)) {
            *self = V::A(vec![])
        }
        let V::A(a) = self else { unreachable!() };
        a
    }
    pub fn count(&self) -> usize {
        if let V::O(m) = self {
            m.len()
        } else {
            self.arr().len()
        }
    }
    pub fn dump(&self) -> String {
        match self {
            V::Null => "null".into(),
            V::N(n) => n.to_string(),
            V::Bool(b) => b.to_string(),
            V::A(a) => format!("[{}]", a.iter().map(V::dump).collect::<Vec<_>>().join(",")),
            V::O(m) => format!(
                "{{{}}}",
                m.iter()
                    .map(|(k, v)| format!("{}:{}", V::from(k.as_str()).dump(), v.dump()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            V::S(s) => {
                let mut r = String::from("\"");
                for c in s.chars() {
                    match c {
                        '"' | '\\' => {
                            r.push('\\');
                            r.push(c)
                        }
                        c if c < ' ' => r += &format!("\\u{:04x}", c as u32),
                        _ => r.push(c),
                    }
                }
                r.push('"');
                r
            }
        }
    }
}
struct Parser<'a> {
    s: &'a str,
    remaining: usize,
}
impl Parser<'_> {
    fn take(&mut self, t: &str) -> bool {
        if let Some(r) = self.s.strip_prefix(t) {
            self.s = r;
            true
        } else {
            false
        }
    }
    fn ws(&mut self) {
        self.s = self.s.trim_start()
    }
    fn hex(&mut self) -> Option<u32> {
        let n = u32::from_str_radix(self.s.get(..4)?, 16).ok()?;
        self.s = &self.s[4..];
        Some(n)
    }
    fn ch(&mut self) -> Option<char> {
        let c = self.s.chars().next()?;
        self.s = &self.s[c.len_utf8()..];
        Some(c)
    }
    fn string(&mut self) -> Option<String> {
        if !self.take("\"") {
            return None;
        }
        let mut s = String::new();
        loop {
            match self.ch()? {
                '"' => return Some(s),
                '\\' => s.push(match self.ch()? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\x08',
                    'f' => '\x0c',
                    a @ ('"' | '\\' | '/') => a,
                    'u' => {
                        let mut a = self.hex()?;
                        if (0xd800..=0xdbff).contains(&a) {
                            if !self.take("\\u") {
                                return None;
                            }
                            let b = self.hex()?;
                            if !(0xdc00..=0xdfff).contains(&b) {
                                return None;
                            }
                            a = 65536 + (a - 0xd800) * 1024 + b - 0xdc00
                        }
                        char::from_u32(a)?
                    }
                    _ => return None,
                }),
                c if c < ' ' => return None,
                c => s.push(c),
            }
        }
    }
    fn value(&mut self, depth: u8) -> Option<V> {
        self.ws();
        if depth > 24 || self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        if self.take("{") {
            let mut m = Map::new();
            self.ws();
            if !self.take("}") {
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if !self.take(":") {
                        return None;
                    }
                    let v = self.value(depth + 1)?;
                    if m.insert(k, v).is_some() {
                        return None;
                    }
                    self.ws();
                    if self.take("}") {
                        break;
                    }
                    if !self.take(",") {
                        return None;
                    }
                }
            }
            Some(V::O(m))
        } else if self.take("[") {
            let mut a = vec![];
            self.ws();
            if !self.take("]") {
                loop {
                    a.push(self.value(depth + 1)?);
                    self.ws();
                    if self.take("]") {
                        break;
                    }
                    if !self.take(",") {
                        return None;
                    }
                }
            }
            Some(V::A(a))
        } else if self.s.starts_with('"') {
            Some(V::S(self.string()?))
        } else if self.take("true") {
            Some(V::Bool(true))
        } else if self.take("false") {
            Some(V::Bool(false))
        } else if self.take("null") {
            Some(V::Null)
        } else {
            let b = self
                .s
                .bytes()
                .take_while(|c| b"0123456789-+.eE".contains(c))
                .count();
            let n: f64 = self.s[..b].parse().ok()?;
            self.s = &self.s[b..];
            n.is_finite().then_some(V::N(n))
        }
    }
}
pub fn fresh() -> V {
    let mut p = V::default();
    p["strings"] = 4.into();
    p["bpm"] = 60.into();
    p["goal"] = 15.into();
    p["volume"] = 58.into();
    p["done"] = V::A(vec![]);
    p
}
pub fn export(p: &V) -> String {
    format!("{{\"pulso\":4,\"data\":{}}}", p.dump())
}
pub fn json(s: &str) -> Option<V> {
    if s.len() > 12_000_000 {
        return None;
    }
    let mut parser = Parser {
        s: s.trim_start_matches('\u{feff}'),
        remaining: 400000,
    };
    let v = parser.value(0)?;
    parser.s.trim().is_empty().then_some(v)
}
pub fn read(s: &str) -> Option<V> {
    let v = json(s)?;
    if !(1..=4).contains(&v["pulso"].n()) {
        return None;
    }
    let mut p = v["data"].clone();
    if !(4..=6).contains(&p["strings"].n())
        || !(25..=260).contains(&p["bpm"].n())
        || !matches!(&p["done"], V::A(_))
    {
        return None;
    }
    let mut seen = [false; 24];
    p["done"].list().retain(|v| {
        if let V::N(i) = v {
            (0.0..24.0).contains(i)
                && i.fract() == 0.0
                && !std::mem::replace(&mut seen[*i as usize], true)
        } else {
            false
        }
    });
    p["goal"] = p["goal"].n().clamp(5, 90).into();
    p["volume"] = p["volume"].n().clamp(0, 100).into();
    p["current"] = p["current"].n().clamp(0, 23).into();
    p["lab"]["last"] = p["lab"]["last"].n().clamp(0, 239).into();
    Some(p)
}
#[test]
fn restore() {
    let mut p = fresh();
    p["memo"] = "🤘\nFa♯ \"A\"".into();
    assert_eq!(read(&export(&p)).unwrap()["memo"], p["memo"]);
    assert!(read("{}").is_none());
    assert!(read(&"[".repeat(1000)).is_none());
    assert!(read(&export(&p).replace("\"pulso\":4", "\"pulso\":3")).is_some());
}
