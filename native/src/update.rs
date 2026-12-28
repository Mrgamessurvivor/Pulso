//! Public stable GitHub releases. No user data is included in the requests.
use crate::{
    app::App,
    data::{self, V},
    draw::*,
    files, install,
};
use std::{
    ffi::c_void,
    fs,
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::PathBuf,
    process::Command,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Networking::WinHttp::*, Security::Cryptography::*, UI::WindowsAndMessaging::*,
};
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX: usize = 64 * 1024 * 1024;
type Answer<T> = Result<T, &'static str>;
const FAILED: &str = "No se pudo consultar GitHub. Puedes seguir practicando sin conexión.";
const INVALID: &str = "No se pudo verificar la publicación. Se conserva tu versión.";
const DISK: &str = "No se pudo preparar la actualización. Revisa el espacio disponible.";
const CORRUPT: &str = "La descarga no pasó la verificación SHA-256. Se canceló la actualización.";
const LATEST: &str = "/repos/Mrgamessurvivor/Pulso/releases/latest";
fn parse_version(s: &str) -> Option<[u32; 3]> {
    let mut p = [0; 3];
    let mut parts = s.split('.');
    for n in &mut p {
        let t = parts.next()?;
        if t.is_empty()
            || t.len() > 6
            || !t.bytes().all(|c| c.is_ascii_digit())
            || t.len() > 1 && t.starts_with('0')
        {
            return None;
        }
        *n = t.parse().ok()?
    }
    parts.next().is_none().then_some(p)
}
#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    hash: String,
    size: usize,
}
impl Release {
    fn asset(&self) -> String {
        format!(
            "/Mrgamessurvivor/Pulso/releases/download/v{}/Pulso-Setup.exe",
            self.version
        )
    }
    fn parse(bytes: &[u8]) -> Answer<Self> {
        let v = data::json(std::str::from_utf8(bytes).map_err(|_| INVALID)?).ok_or(INVALID)?;
        if v["draft"] != V::Bool(false) || v["prerelease"] != V::Bool(false) {
            return Err(INVALID);
        }
        let version = v["tag_name"]
            .s()
            .strip_prefix('v')
            .filter(|t| parse_version(t).is_some())
            .ok_or(INVALID)?
            .to_owned();
        let a = v["assets"]
            .arr()
            .iter()
            .find(|a| a["name"].s() == "Pulso-Setup.exe")
            .ok_or(INVALID)?;
        let hash = a["digest"]
            .s()
            .strip_prefix("sha256:")
            .ok_or(INVALID)?
            .to_ascii_lowercase();
        let size = a["size"].n() as usize;
        let r = Self {
            version,
            hash,
            size,
        };
        if r.hash.len() != 64
            || !r.hash.bytes().all(|c| c.is_ascii_hexdigit())
            || !(1024..=MAX).contains(&size)
            || a["browser_download_url"].s() != format!("https://github.com{}", r.asset())
        {
            return Err(INVALID);
        }
        Ok(r)
    }
    fn verify(&self, file: &[u8]) -> Answer<()> {
        if file.len() != self.size || !file.starts_with(b"MZ") || digest(file)? != self.hash {
            Err(CORRUPT)
        } else {
            Ok(())
        }
    }
    fn newer(&self) -> bool {
        parse_version(&self.version) > parse_version(CURRENT)
    }
}
fn digest(data: &[u8]) -> Answer<String> {
    let mut out = [0u8; 32];
    let rc = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            data.as_ptr(),
            data.len() as u32,
            out.as_mut_ptr(),
            32,
        )
    };
    if rc != 0 {
        return Err(INVALID);
    }
    Ok(out.iter().map(|x| format!("{x:02x}")).collect())
}
struct Http(*mut c_void);
impl Http {
    fn new(v: *mut c_void) -> Answer<Self> {
        if v.is_null() {
            Err(FAILED)
        } else {
            Ok(Self(v))
        }
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn get(host: &str, path: &str, limit: usize) -> Answer<Vec<u8>> {
    unsafe {
        let session = Http::new(WinHttpOpen(
            wide("Pulso-Windows").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 6000, 7000, 10000, 15000);
        let c = Http::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = Http::new(WinHttpOpenRequest(
            c.0,
            wide("GET").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE | WINHTTP_FLAG_REFRESH,
        ))?;
        let policy = if host == "api.github.com" {
            WINHTTP_OPTION_REDIRECT_POLICY_NEVER
        } else {
            WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP
        };
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32).cast(),
            4,
        ) == 0
        {
            return Err(FAILED);
        }
        if WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err(FAILED);
        }
        let mut code = 0u32;
        let mut len = 4;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut code as *mut u32).cast(),
            &mut len,
            null_mut(),
        ) == 0
            || code != 200
        {
            return Err(FAILED);
        }
        let mut bytes = Vec::new();
        let mut tmp = [0u8; 32768];
        let start = Instant::now();
        loop {
            let mut n = 0;
            if start.elapsed().as_secs() > 120
                || WinHttpReadData(request.0, tmp.as_mut_ptr().cast(), tmp.len() as u32, &mut n)
                    == 0
            {
                return Err(FAILED);
            }
            if n == 0 {
                break;
            }
            if bytes.len() + n as usize > limit {
                return Err(INVALID);
            }
            bytes.extend_from_slice(&tmp[..n as usize]);
        }
        Ok(bytes)
    }
}
fn latest() -> Answer<Release> {
    Release::parse(&get("api.github.com", LATEST, 2_000_000)?)
}
fn location() -> PathBuf {
    data::home().parent().unwrap().join("Actualizaciones")
}
fn stage(r: &Release) -> Answer<PathBuf> {
    if !r.newer() {
        return Err(INVALID);
    }
    let bytes = get("github.com", &r.asset(), r.size)?;
    r.verify(&bytes)?;
    let dir = location();
    fs::create_dir_all(&dir).map_err(|_| DISK)?;
    let path = dir.join(format!(
        "Pulso-Setup-{}-{}.exe",
        r.version,
        std::process::id()
    ));
    let mut f = fs::File::create_new(&path).map_err(|_| DISK)?;
    f.write_all(&bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| DISK)?;
    drop(f);
    Ok(path)
}
fn launch(path: &PathBuf, r: &Release) -> Answer<()> {
    let mut file = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .map_err(|_| DISK)?;
    let mut data = vec![];
    (&mut file)
        .take((MAX + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|_| DISK)?;
    r.verify(&data)?;
    Command::new(path)
        .arg("--update")
        .arg(&r.version)
        .current_dir(location())
        .spawn()
        .map_err(|_| "Windows no pudo iniciar el instalador. Puedes descargarlo en GitHub.")?;
    Ok(())
}
enum Message {
    Checked(Release),
    Ready(Release, PathBuf),
}
#[derive(Default)]
pub struct Updater {
    pub available: Option<Release>,
    pub busy: bool,
    pub panel: bool,
    pub status: String,
    pub restart: bool,
    rx: Option<Receiver<Answer<Message>>>,
    last: Option<Instant>,
    manual: bool,
}
impl Updater {
    pub fn cancel(&mut self) {
        self.rx = None;
        self.busy = false
    }
}
impl App {
    pub fn auto_check(&mut self) {
        if !self.p["manualUpdates"].yes()
            && self
                .update
                .last
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(4 * 3600))
        {
            self.check_updates(false)
        }
    }
    pub fn check_updates(&mut self, manual: bool) {
        if self.update.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update.last = Some(Instant::now());
        self.update.manual = manual;
        self.update.status = "Consultando GitHub…".into();
        self.update.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(latest().map(Message::Checked));
        });
    }
    pub fn request_update(&mut self) {
        let Some(release) = self.update.available.clone() else {
            self.check_updates(true);
            return;
        };
        if self.update.rx.is_some() {
            return;
        }
        if self.readonly || self.mic.is_some() || self.journal.is_some() || self.quiz.is_some() {
            self.say("Termina la ronda o la captura y guarda tu trabajo antes de actualizar.");
            return;
        }
        let takes = if self.takes.iter().any(|t| !t.is_empty()) {
            "\n\nTienes tomas en memoria. Se perderán al reiniciar. Pulsa No y guárdalas en WAV antes de continuar."
        } else {
            ""
        };
        let is_installed = install::location()
            .ok()
            .map(|p| p.join("Pulso.exe"))
            .and_then(|p| p.canonicalize().ok())
            == std::env::current_exe()
                .ok()
                .and_then(|p| p.canonicalize().ok());
        let mode = if is_installed {
            ""
        } else {
            "\nLa copia portátil se conservará. Se abrirá la edición instalada para tu cuenta."
        };
        if !files::confirm(self.window,&format!("¿Actualizar a Pulso v{} y reiniciar? Se guardará tu progreso y se verificará el instalador de GitHub antes de cerrar.{mode}{takes}",release.version)){return}
        self.stop();
        self.persist();
        if data::save(&data::home(), &data::export(&self.p)).is_err() {
            self.say("No se pudo guardar el progreso. Actualización cancelada.");
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update.rx = Some(rx);
        self.update.panel = false;
        self.update.busy = true;
        self.update.manual = true;
        self.update.status = "Descargando y comprobando el instalador…".into();
        std::thread::spawn(move || {
            let result = stage(&release).map(|p| Message::Ready(release, p));
            let _ = tx.send(result);
        });
    }
    pub fn poll_update(&mut self) -> bool {
        if self.window.is_null() {
            return false;
        }
        self.auto_check();
        let Some(rx) = &self.update.rx else {
            return false;
        };
        let message = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err(FAILED),
        };
        self.update.rx = None;
        self.update.busy = false;
        match message {
            Ok(Message::Checked(r)) if r.newer() => {
                self.update.status = format!("Actualización disponible · v{}", r.version);
                self.update.available = Some(r);
                if !self.update.panel && self.quiz.is_none() && self.mic.is_none() {
                    self.say(self.update.status.clone())
                }
            }
            Ok(Message::Checked(_)) => {
                self.update.available = None;
                self.update.status = format!("Pulso v{CURRENT} está al día.")
            }
            Ok(Message::Ready(r, path)) => match launch(&path, &r) {
                Ok(()) => self.update.restart = true,
                Err(e) => {
                    self.update.status = e.into();
                    self.say(e)
                }
            },
            Err(e) => {
                self.update.status = e.into();
                if self.update.manual && !self.update.panel {
                    self.say(e)
                }
            }
        }
        true
    }
    pub fn show_updates(&mut self) {
        self.update.panel = !self.update.panel;
        self.menu = None;
        if self.update.panel && self.update.available.is_none() && !self.window.is_null() {
            self.check_updates(true);
        }
    }
    /// This overlay never navigates away from a lesson, recording or quiz.
    pub fn update_button(&self, d: &mut Canvas) {
        let open = self.update.panel;
        let yellow = 0xffd54d;
        let ready = self.update.available.as_ref();
        let checking = self.update.rx.is_some() && !self.update.busy;
        let hot = d.hit(1195, 18, 48, 46, ("updates", 0));
        let bg = if hot && d.press {
            0xe9ae27
        } else if hot || open {
            0xffe58b
        } else {
            yellow
        };
        d.rect(1180, 26, 1, 30, 0, EDGE);
        d.fit(1219, 41, |d| {
            d.rect(1197, 20, 44, 42, 12, bg);
            // Down arrow and tray in the same coordinate system as the button.
            let shift = if hot && d.press { 1 } else { 0 };
            let y = 31 + shift;
            d.rect(1218, y, 3, 14, 1, INK);
            d.line(1212, y + 8, 1219, y + 15, 2.6, INK);
            d.line(1219, y + 15, 1226, y + 8, 2.6, INK);
            d.rect(1208, 48, 22, 3, 1, INK);
            d.rect(1208, 44, 3, 6, 1, INK);
            d.rect(1227, 44, 3, 6, 1, INK);
            if ready.is_some() {
                d.dot(1238, 23, 15, 15, BG);
                d.dot(1238, 23, 10, 10, GREEN);
            }
        });
        if !open {
            if hot && self.menu.is_none() {
                let label = if let Some(r) = ready {
                    format!("Actualizar a v{}", r.version)
                } else {
                    "Actualizaciones".into()
                };
                d.rect(1041, 71, 201, 36, 10, EDGE);
                d.rect(1042, 72, 199, 34, 9, 0x242729);
                d.center(1046, 72, 191, 34, label, 15, FG);
            }
            return;
        }
        let blocked =
            self.readonly || self.mic.is_some() || self.journal.is_some() || self.quiz.is_some();
        let disabled = ready.is_some() && blocked;
        let body = if disabled {
            if self.readonly {
                "Revisa tu progreso antes de instalar la actualización.".to_owned()
            } else {
                "Termina la ronda o la captura y guarda tu trabajo antes de actualizar.".to_owned()
            }
        } else if self.update.status == format!("Pulso v{CURRENT} está al día.") {
            "Estás al día. Ya tienes la última versión.".to_owned()
        } else if self.update.status.is_empty() {
            "Comprueba si hay una versión nueva en GitHub.".to_owned()
        } else {
            self.update.status.clone()
        };
        d.rect(865, 78, 381, 221, 18, 0x090b0d);
        d.rect(861, 72, 381, 221, 18, 0x44484b);
        d.rect(862, 73, 379, 219, 17, 0x202326);
        d.t(884, 91, 288, "Actualizaciones", 22, FG, true);
        let close = d.hit(1184, 84, 42, 40, ("updates", 1));
        d.rect(1188, 88, 34, 32, 10, if close { EDGE } else { SUB });
        d.fit(1205, 104, |d| {
            d.line(1200, 99, 1210, 109, 2., FG);
            d.line(1200, 109, 1210, 99, 2., FG);
        });
        d.t(
            885,
            128,
            335,
            format!("Versión instalada   ·   {CURRENT}"),
            15,
            DIM,
            false,
        );
        d.para(
            885,
            163,
            331,
            62,
            body,
            16,
            if ready.is_some() && !disabled {
                GREEN
            } else {
                FG
            },
        );
        let (label, action, color) = if checking {
            ("Consultando…", ("shield", 0), SUB)
        } else if disabled {
            ("Volver a la práctica", ("updates", 1), SUB)
        } else if ready.is_some() {
            ("Actualizar y reiniciar", ("update", 0), yellow)
        } else {
            ("Buscar actualizaciones", ("check", 0), yellow)
        };
        if checking {
            d.rect(884, 229, 335, 43, 11, SUB);
            d.center(884, 229, 335, 43, label, 16, DIM);
        } else {
            d.btn(884, 229, 335, 43, label, action, color);
        }
    }
    pub fn update_controls(&self, d: &mut Canvas) {
        d.card(257, 496, 985, 134);
        d.t(
            281,
            512,
            875,
            if self.update.status.is_empty() {
                format!("Actualizaciones de GitHub    ·    {VERSION}")
            } else {
                self.update.status.clone()
            },
            19,
            FG,
            true,
        );
        d.btn(
            281,
            562,
            265,
            44,
            "Buscar actualizaciones",
            ("check", 0),
            SUB,
        );
        d.btn(
            560,
            562,
            305,
            44,
            if self.p["manualUpdates"].yes() {
                "Avisos automáticos · No"
            } else {
                "Avisos automáticos · Sí"
            },
            ("auto", 0),
            SUB,
        );
        if self.update.available.is_some() {
            d.btn(
                879,
                562,
                339,
                44,
                "Actualizar y reiniciar",
                ("update", 0),
                GREEN,
            )
        } else {
            d.btn(
                879,
                562,
                339,
                44,
                "Ver versión en GitHub",
                ("release", 0),
                SUB,
            )
        }
    }
}
pub fn notify_success() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--updated"))
        && args.next().as_deref() == Some(std::ffi::OsStr::new(CURRENT))
    {
        install::confirm(
            &format!("Actualización completada.\n\n{VERSION} ya está en funcionamiento."),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
pub fn verify_online() -> bool {
    let Ok(r) = latest() else { return false };
    let Ok(bytes) = get("github.com", &r.asset(), r.size) else {
        return false;
    };
    r.verify(&bytes).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(parse_version("4.10.0") > parse_version("4.9.9"));
        for bad in [
            "4.1",
            "4.1.2-beta",
            "04.0.2",
            "4.3.0.exe",
            "4.3.2/../",
            "4...",
        ] {
            assert!(parse_version(bad).is_none())
        }
        assert!(parse_version(CURRENT).is_some());
        assert_eq!(
            digest(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
    #[test]
    fn verified_assets() {
        let mut sample = vec![7; 2048];
        sample[..2].copy_from_slice(b"MZ");
        let hash = digest(&sample).unwrap();
        let sample_json=r#"{"tag_name":"v5.10.1","draft":false,"prerelease":false,"assets":[{"size":2048,"name":"Pulso-Setup.exe","digest":"sha256:HASH","browser_download_url":"https://github.com/Mrgamessurvivor/Pulso/releases/download/v5.10.1/Pulso-Setup.exe"}]}"#.replace("HASH",&hash);
        let r = Release::parse(sample_json.as_bytes()).unwrap();
        assert!(r.newer());
        r.verify(&sample).unwrap();
        sample[61] += 1;
        assert!(r.verify(&sample).is_err());
        assert!(r.verify(&sample[..1024]).is_err());
        for change in [
            sample_json.replace("false", "true"),
            sample_json.replace("github.com", "localhost"),
            sample_json.replace("v5.10.1", "v5.10.1-beta"),
            sample_json.replace("sha256:", ""),
        ] {
            assert!(Release::parse(change.as_bytes()).is_err())
        }
        let mut app = App::new(data::fresh());
        app.readonly = true;
        app.go(14);
        app.update.available = Some(r);
        let art = Art::new();
        let mut d = Canvas::screen(1280, 840);
        app.render(&mut d, &art);
        assert!(d.hits.iter().any(|h| h.a.0 == "update"));
        app.act(("updates", 0));
        app.render(&mut d, &art);
        assert!(!d.hits.iter().any(|h| h.a.0 == "update"));
        app.readonly = false;
        app.render(&mut d, &art);
        assert!(d.hits.iter().any(|h| h.a.0 == "update"));
        assert!(!app.update.busy);
        app.act(("updates", 1));
        app.readonly = true;
        app.act(("auto", 0));
        assert!(app.p["manualUpdates"].yes());
        app.auto_check();
        assert!(app.update.rx.is_none());
    }
}
