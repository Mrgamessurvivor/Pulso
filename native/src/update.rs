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
            .find(|a| a["name"].s() == "Pulso-Setup.exe" && a["state"].s() == "uploaded")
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
    available: Option<Release>,
    // A passive announcement never captures a lesson's controls or keyboard.
    pub notice: bool,
    announced: Option<String>,
    pub busy: bool,
    pub panel: bool,
    pub status: String,
    pub restart: bool,
    rx: Option<Receiver<Answer<Message>>>,
    last: Option<Instant>,
    manual: bool,
}
impl Updater {
    pub fn ready(&self) -> Option<&Release> {
        self.available.as_ref().filter(|r| r.newer() && !self.busy)
    }
    pub fn close(&mut self) {
        self.panel = false;
        self.notice = false;
    }
    fn clear_offer(&mut self) {
        self.available = None;
        self.close();
    }
    fn checked(&mut self, r: Release) {
        if r.newer() {
            self.status = format!("Actualización disponible · v{}", r.version);
            self.available = Some(r);
        } else {
            self.clear_offer();
            self.status = format!("Pulso v{CURRENT} está al día.");
        }
    }
    #[cfg(test)]
    pub fn simulate(&mut self, version: &str) {
        self.checked(Release {
            version: version.into(),
            hash: String::new(),
            size: 0,
        })
    }
    pub fn cancel(&mut self) {
        self.clear_offer();
        self.rx = None;
        self.busy = false
    }
}
impl App {
    pub fn auto_check(&mut self) {
        if !self.update.panel
            && !self.update.notice
            && !self.p["manualUpdates"].yes()
            && self
                .update
                .last
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(4 * 3600))
        {
            self.check_updates(false)
        }
    }
    pub fn check_updates(&mut self, manual: bool) {
        if cfg!(feature = "preview") || self.update.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update.clear_offer();
        self.update.last = Some(Instant::now());
        self.update.manual = manual;
        self.update.status = "Consultando GitHub…".into();
        self.update.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(latest().map(Message::Checked));
        });
    }
    pub fn request_update(&mut self) {
        if cfg!(feature = "preview") {
            return;
        }
        let Some(release) = self.update.ready().cloned() else {
            return;
        };
        if self.update.rx.is_some() {
            return;
        }
        if self.update_blocked() {
            self.update.close();
            self.say(if self.pending() {
                "Hay tomas pendientes. Guárdalas en WAV antes de actualizar."
            } else if self.monitor.active() {
                "Apaga la escucha en vivo antes de actualizar."
            } else {
                "Termina la ronda o la captura y guarda tu trabajo antes de actualizar."
            });
            return;
        }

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
        // The in-app prompt already names the version and the restart.
        // Settings, portable installs and takes in memory need extra context.
        let prompted = self.update.panel || self.update.notice;
        self.update.close();
        if !prompted || !is_installed {
            let question=format!(
                "¿Actualizar a Pulso v{} y reiniciar? Se guardará tu progreso y se verificará el instalador de GitHub antes de cerrar.{mode}",
                release.version
            );
            if !files::confirm(self.window, &question) {
                return;
            }
        }
        self.stop();
        self.persist();
        if self.disk_error {
            self.say("No se pudo guardar el progreso. Actualización cancelada.");
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update.rx = Some(rx);
        self.update.clear_offer();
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
        self.receive_update()
    }
    fn receive_update(&mut self) -> bool {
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
            Ok(Message::Checked(r)) => self.update.checked(r),
            Ok(Message::Ready(_, _)) if self.update_blocked() => {
                self.say("Sesión pendiente. Revisa tus tomas antes de actualizar.")
            }
            Ok(Message::Ready(r, path)) => match launch(&path, &r) {
                Ok(()) => self.update.restart = true,
                Err(e) => {
                    self.update.status = e.into();
                    self.say(e)
                }
            },
            Err(e) => {
                self.update.clear_offer();
                self.update.status = e.into();
                if self.update.manual && !self.update.panel {
                    self.say(e)
                }
            }
        }
        true
    }
    pub(crate) fn update_blocked(&self) -> bool {
        self.readonly
            || self.pending()
            || self.disk_error
            || self.mic.is_some()
            || self.monitor.active()
            || self.journal.is_some()
            || self.quiz.is_some()
            || self.game.is_some()
            || self.play.is_some()
            || self.drill.is_some()
            || self.learn.is_some()
    }
    pub fn announce_update(&mut self) -> bool {
        let Some(r) = self.update.ready() else {
            return false;
        };
        if self.update.announced.as_deref() == Some(&r.version)
            || self.update_blocked()
            || self.large.is_some()
            || self.menu.is_some()
            || self.update.panel
            || self.update.notice
        {
            return false;
        }
        self.update.announced = Some(r.version.clone());
        self.update.notice = true;
        true
    }
    pub fn show_updates(&mut self) {
        if self.update.panel || self.update.notice {
            self.update.close();
        } else if let Some(r) = self.update.ready() {
            self.update.announced = Some(r.version.clone());
            self.update.panel = true;
            self.menu = None;
        }
    }
    // Keep pointer feedback under a passive prompt from leaking through it.
    pub fn prompt_bounds(&self, d: &Canvas) -> Option<Hit> {
        if !(self.update.notice || self.update.panel) || self.update.ready().is_none() {
            return None;
        }
        let l = d.layout;
        let corner = |x: f32, y: f32| {
            l.logical(
                l.x(1242) + (x * l.chrome()).round() as i32,
                l.header + (y * l.chrome()).round() as i32,
            )
        };
        let (x, y) = corner(-338., -5.);
        let (right, bottom) = corner(0., 145.);
        Some(Hit {
            x,
            y,
            w: right - x,
            h: bottom - y,
            a: ("shield", 0),
        })
    }
    pub fn update_button(&self, d: &mut Canvas) {
        let Some(r) = self.update.ready() else { return };
        let open = self.update.panel || self.update.notice;
        let yellow = 0xffd54d;
        if let Some(shield) = self.prompt_bounds(d) {
            d.hits.push(shield);
        }
        d.chrome(1242, 40, |d| {
            let hot = d.hit(-36, -19, 36, 38, ("updates", 0));
            let bg = if hot && d.press {
                0xe9ae27
            } else if hot || open {
                0xffe58b
            } else {
                yellow
            };
            d.rect(-33, -15, 30, 30, 8, bg);
            d.line(-18, -8, -18, 2, 1.9, INK);
            d.line(-23, -2, -18, 3, 1.9, INK);
            d.line(-18, 3, -13, -2, 1.9, INK);
            d.line(-25, 7, -11, 7, 1.9, INK);
            d.line(-25, 4, -25, 8, 1.9, INK);
            d.line(-11, 4, -11, 8, 1.9, INK);
            if hot && !open && self.menu.is_none() {
                d.rect(-168, 25, 168, 30, 7, SUB);
                d.center(
                    -165,
                    25,
                    162,
                    30,
                    format!("Actualizar a v{}", r.version),
                    14,
                    FG,
                );
            }
        });
        if !open {
            return;
        }
        let blocked = self.update_blocked();
        d.chrome(1242, 80, |d| {
            d.rect(-338, -5, 338, 150, 13, 0x474a4d);
            d.rect(-337, -4, 336, 148, 12, 0x202326);
            d.label(-319, 6, 266, 28, "Hay una nueva actualización", 18, FG, 600);
            let close = d.hit(-42, 2, 36, 34, ("updates", 1));
            if close {
                d.rect(-38, 5, 28, 28, 8, EDGE);
            }
            d.line(-29, 14, -19, 24, 1.7, FG);
            d.line(-29, 24, -19, 14, 1.7, FG);
            if blocked {
                let reason = if self.readonly {
                    "Revisa tu progreso antes de actualizar."
                } else {
                    "Termina la práctica y guarda tu trabajo antes de actualizar."
                };
                d.para(
                    -319,
                    41,
                    298,
                    54,
                    format!("Pulso v{}. {reason}", r.version),
                    14,
                    DIM,
                );
                d.btn(
                    -191,
                    95,
                    172,
                    34,
                    "Volver a la práctica",
                    ("dismiss", 0),
                    SUB,
                );
            } else {
                d.label(
                    -319,
                    35,
                    306,
                    24,
                    &format!("¿Deseas actualizar Pulso a la versión {}?", r.version),
                    15,
                    FG,
                    400,
                );
                d.label(
                    -319,
                    59,
                    305,
                    22,
                    "Tu progreso se guardará antes de reiniciar.",
                    14,
                    DIM,
                    400,
                );
                d.btn(-319, 95, 111, 34, "Más tarde", ("dismiss", 0), SUB);
                d.btn(
                    -199,
                    95,
                    180,
                    34,
                    "Actualizar y reiniciar",
                    ("update", 0),
                    yellow,
                );
            }
        });
    }
    pub fn update_controls(&self, d: &mut Canvas) {
        d.card(257, 496, 985, 134);
        if cfg!(feature = "preview") {
            d.t(
                281,
                512,
                875,
                format!("{VERSION}   ·   Prueba local"),
                19,
                FG,
                true,
            );
            d.para(281,555,916,66,"Tu progreso de prueba se guarda aparte. Las actualizaciones están desactivadas en esta copia. Para escuchar la HX por los Razer, pulsa Oír bajo junto al metrónomo.",17,DIM);
            return;
        }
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
        if self.update.ready().is_some() {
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
    fn failed_checks_clear_old_offers() {
        let mut app = App::new(data::fresh());
        app.readonly = false;
        for (i, reason) in [FAILED, INVALID, CORRUPT].into_iter().enumerate() {
            app.update.simulate(&format!("5.1.{i}"));
            assert!(app.announce_update());
            let (tx, rx) = mpsc::channel();
            app.update.rx = Some(rx);
            tx.send(Err(reason)).unwrap();
            assert!(app.receive_update());
            assert!(app.update.ready().is_none() && !app.update.panel && !app.update.notice);
            assert!(!app.announce_update() && !app.update.busy);
            assert_eq!(app.update.status, reason);
        }
    }
    #[test]
    fn verified_assets() {
        let mut sample = vec![7; 2048];
        sample[..2].copy_from_slice(b"MZ");
        let hash = digest(&sample).unwrap();
        let sample_json=r#"{"tag_name":"v5.10.1","draft":false,"prerelease":false,"assets":[{"size":2048,"state":"uploaded","name":"Pulso-Setup.exe","digest":"sha256:HASH","browser_download_url":"https://github.com/Mrgamessurvivor/Pulso/releases/download/v5.10.1/Pulso-Setup.exe"}]}"#.replace("HASH",&hash);
        let r = Release::parse(sample_json.as_bytes()).unwrap();
        assert!(r.newer());
        r.verify(&sample).unwrap();
        sample[61] += 1;
        assert!(r.verify(&sample).is_err());
        assert!(r.verify(&sample[..1024]).is_err());
        for change in [
            sample_json.replace("false", "true"),
            sample_json.replace("uploaded", "new"),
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
        assert_eq!(
            d.hits.iter().any(|h| h.a.0 == "update"),
            !cfg!(feature = "preview")
        );
        if cfg!(feature = "preview") {
            assert_ne!(data::home(), data::installed_profile());
            app.check_updates(true);
            app.request_update();
            assert!(app.update.rx.is_none() && !app.update.busy);
        }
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
