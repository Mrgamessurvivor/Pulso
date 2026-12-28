use crate::draw::wide;
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Error},
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::*,
        UI::Shell::{IShellLinkW, ShellLink},
    },
};
use windows_sys::Win32::{
    System::Registry::*,
    UI::{
        Shell::{SHGetFolderPathW, CSIDL_DESKTOPDIRECTORY, CSIDL_LOCAL_APPDATA, CSIDL_PROGRAMS},
        WindowsAndMessaging::*,
    },
};
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Pulso.Bajo";
pub fn confirm(text: &str, flags: u32) -> i32 {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide("Pulso  ·  Bajo y armonía jazz").as_ptr(),
            flags,
        )
    }
}
fn path(folder: u32) -> io::Result<PathBuf> {
    unsafe {
        let mut text = [0u16; 260];
        if SHGetFolderPathW(null_mut(), folder as i32, null_mut(), 0, text.as_mut_ptr()) != 0 {
            return Err(Error::other("No se encontró la carpeta de Windows."));
        }
        Ok(decode(&text))
    }
}
fn decode(t: &[u16]) -> PathBuf {
    OsString::from_wide(&t[..t.iter().position(|c| *c == 0).unwrap_or(t.len())]).into()
}
pub fn location() -> io::Result<PathBuf> {
    Ok(path(CSIDL_LOCAL_APPDATA)?.join("Programs").join("Pulso"))
}
pub fn links() -> impl Iterator<Item = io::Result<PathBuf>> {
    [CSIDL_PROGRAMS, CSIDL_DESKTOPDIRECTORY]
        .into_iter()
        .map(|f| path(f).map(|p| p.join("Pulso - Bajo y jazz.lnk")))
}
pub struct Apartment;
impl Apartment {
    pub fn new() -> io::Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(Error::other)?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
pub fn shortcut(target: &Path, file: &Path, write: bool) -> io::Result<bool> {
    unsafe {
        let l: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(Error::other)?;
        let p: IPersistFile = l.cast().map_err(Error::other)?;
        let name = HSTRING::from(file);
        if write {
            if file.try_exists()? {
                return shortcut(target, file, false);
            }
            l.SetPath(&HSTRING::from(target)).map_err(Error::other)?;
            l.SetDescription(&HSTRING::from("Pulso · Estudio de bajo y armonía jazz"))
                .map_err(Error::other)?;
            p.Save(&name, true).map_err(Error::other)?;
            return shortcut(target, file, false);
        }
        p.Load(&name, STGM_READ).map_err(Error::other)?;
        let mut t = [0u16; 1024];
        l.GetPath(&mut t, null_mut(), 0).map_err(Error::other)?;
        let found = decode(&t);
        if found == target {
            return Ok(true);
        }
        if found.is_file() {
            return Ok(found.canonicalize()? == target.canonicalize()?);
        }
        Err(Error::other(format!(
            "Destino no disponible. {} / {}",
            found.display(),
            target.display()
        )))
    }
}
pub fn uninstall() -> io::Result<()> {
    let dir = location()?;
    let exe = dir.join("Pulso.exe");
    if env::current_exe()?.canonicalize()? != exe.canonicalize()?
        || fs::read_to_string(dir.join(".pulso-app"))? != "Pulso.Bajo"
    {
        return Err(Error::other(
            "Abre Aplicaciones instaladas de Windows para desinstalar Pulso.",
        ));
    }
    if confirm("¿Desinstalar Pulso de esta cuenta? Se conservarán tu progreso, las copias y los archivos exportados.",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)!=IDYES{return Ok(())}
    let _apt = Apartment::new()?;
    let owned: Vec<_> = links()
        .flatten()
        .filter(|l| l.is_file() && shortcut(&exe, l, false).unwrap_or(false))
        .collect();
    // Windows can lock a running image. Move only this application, never a user-supplied path.
    let tmp = env::temp_dir().join(format!(
        "Pulso-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    ));
    if tmp.try_exists()? {
        return Err(Error::other("Vuelve a intentarlo."));
    }
    fs::rename(&exe, &tmp)?;
    for p in owned {
        let _ = fs::remove_file(p);
    }
    let _ = fs::remove_file(dir.join(".pulso-app"));
    let _ = fs::remove_dir(dir);
    let _ = fs::remove_file(tmp);
    let rc = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(KEY).as_ptr()) };
    if rc != 0 && rc != 2 {
        return Err(Error::from_raw_os_error(rc as i32));
    }
    confirm(
        "Se desinstaló Pulso. Tu progreso permanece guardado en este equipo.",
        MB_OK | MB_ICONINFORMATION,
    );
    Ok(())
}
pub fn dispatch() -> bool {
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--uninstall")) {
        if let Err(e) = uninstall() {
            confirm(
                &format!(
                    "No se completó la desinstalación. Cierra Pulso e inténtalo de nuevo.\n\n{e}"
                ),
                MB_ICONERROR,
            );
        }
        true
    } else {
        false
    }
}
#[cfg(feature = "installer")]
pub fn register(dir: &Path, size: usize) -> io::Result<()> {
    fn check(rc: u32) -> io::Result<()> {
        if rc == 0 {
            Ok(())
        } else {
            Err(Error::from_raw_os_error(rc as i32))
        }
    }
    unsafe {
        let mut k = null_mut();
        let mut status = 0;
        check(RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(KEY).as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut k,
            &mut status,
        ))?;
        let exe = dir.join("Pulso.exe");
        let command = format!("\"{}\" --uninstall", exe.display());
        let result = (|| {
            for (name, value) in [
                ("DisplayName", "Pulso · Bajo y armonía jazz"),
                ("DisplayVersion", env!("CARGO_PKG_VERSION")),
                ("Publisher", "Pulso"),
                ("URLInfoAbout", "https://github.com/Mrgamessurvivor/Pulso"),
                ("InstallLocation", &dir.to_string_lossy()),
                ("DisplayIcon", &exe.to_string_lossy()),
                ("UninstallString", &command),
            ] {
                let v = wide(value);
                check(RegSetValueExW(
                    k,
                    wide(name).as_ptr(),
                    0,
                    REG_SZ,
                    v.as_ptr().cast(),
                    v.len() as u32 * 2,
                ))?;
            }
            for (name, value) in [
                ("NoModify", 1u32),
                ("NoRepair", 1),
                ("EstimatedSize", size.div_ceil(1024) as u32),
            ] {
                check(RegSetValueExW(
                    k,
                    wide(name).as_ptr(),
                    0,
                    REG_DWORD,
                    value.to_le_bytes().as_ptr(),
                    4,
                ))?;
            }
            Ok(())
        })();
        RegCloseKey(k);
        if result.is_err() && status == REG_CREATED_NEW_KEY {
            RegDeleteKeyW(HKEY_CURRENT_USER, wide(KEY).as_ptr());
        }
        result
    }
}
