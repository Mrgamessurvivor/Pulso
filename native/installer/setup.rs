#![windows_subsystem = "windows"]
#[allow(dead_code)]
#[path = "../src/install.rs"]
mod install;
mod draw {
    pub fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
}
use draw::wide;
use install::*;
use std::{
    env, fs,
    io::{self, Error, Write},
    path::Path,
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::*, WindowsAndMessaging::*},
};
const PAYLOAD: &[u8] = include_bytes!(env!("PULSO_EXE"));
unsafe extern "system" fn cancel_test(
    h: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    _: usize,
    _: isize,
    _: isize,
) -> i32 {
    if msg == TDN_CREATED as u32 {
        SendMessageW(h, TDM_CLICK_BUTTON as u32, IDCANCEL as usize, 0);
    }
    0
}
fn choose(dir: &Path, test: bool) -> io::Result<Option<bool>> {
    unsafe {
        let title = wide(concat!(
            "Pulso ",
            env!("CARGO_PKG_VERSION"),
            "   ·   Instalación para Windows"
        ));
        let update = dir.join("Pulso.exe").exists();
        let head = wide(if update {
            "Actualizar Pulso"
        } else {
            "Instalar Pulso"
        });
        let text=wide(&format!("Bajo y armonía jazz   ·   24 lecciones y 240 prácticas\n\nSe instalará en tu cuenta y aparecerá en el menú Inicio. Tu progreso se guarda por separado.\n\n{}",dir.display()));
        let label = wide(if update { "Actualizar" } else { "Instalar" });
        let check = wide("Crear un acceso directo en el escritorio");
        let button = TASKDIALOG_BUTTON {
            nButtonID: 101,
            pszButtonText: label.as_ptr(),
        };
        let cfg = TASKDIALOGCONFIG {
            pfCallback: if test { Some(cancel_test) } else { None },
            cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
            hInstance: GetModuleHandleW(null()),
            pszWindowTitle: title.as_ptr(),
            pszMainInstruction: head.as_ptr(),
            pszContent: text.as_ptr(),
            dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | TDF_VERIFICATION_FLAG_CHECKED,
            dwCommonButtons: TDCBF_CANCEL_BUTTON,
            Anonymous1: TASKDIALOGCONFIG_0 {
                pszMainIcon: 1usize as *const u16,
            },
            cButtons: 1,
            pButtons: &button,
            nDefaultButton: 101,
            pszVerificationText: check.as_ptr(),
            cxWidth: 300,
            ..Default::default()
        };
        let mut pressed = 0;
        let mut desktop = 0;
        let rc = TaskDialogIndirect(&cfg, &mut pressed, null_mut(), &mut desktop);
        if rc < 0 {
            return Err(Error::from_raw_os_error(rc));
        }
        Ok((pressed == 101).then_some(desktop != 0))
    }
}
fn deploy(dir: &Path, register_app: bool) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let exe = dir.join("Pulso.exe");
    let flag = dir.join(".pulso-app");
    let old = dir.join("Pulso.previous");
    let stage = dir.join("Pulso.installing.exe");
    let update = exe.try_exists()?;
    let marked = flag.try_exists()?;
    if ((marked || update) && fs::read_to_string(&flag).unwrap_or_default() != "Pulso.Bajo")
        || old.try_exists()?
    {
        return Err(Error::other(
            "Hay otros archivos en el destino. No se han reemplazado.",
        ));
    }
    let mut file = fs::File::create_new(&stage)?;
    let result = (|| {
        file.write_all(PAYLOAD)?;
        file.sync_all()?;
        drop(file);
        if fs::read(&stage)? != PAYLOAD {
            return Err(Error::other("No se pudo verificar la copia."));
        }
        if !Command::new(&stage).arg("--self-test").status()?.success() {
            return Err(Error::other(
                "No arrancó la nueva versión. Se conserva la instalación anterior.",
            ));
        }
        if !marked {
            fs::File::create_new(&flag)?.write_all(b"Pulso.Bajo")?;
        }
        if update {
            fs::rename(&exe, &old)?;
        }
        let publish = (|| {
            fs::rename(&stage, &exe)?;
            if register_app {
                if let Err(e) = register(dir, PAYLOAD.len()) {
                    let _ = fs::remove_file(&exe);
                    return Err(e);
                }
            }
            Ok(())
        })();
        if publish.is_err() {
            if update {
                let _ = fs::rename(&old, &exe);
            } else if !marked {
                let _ = fs::remove_file(&flag);
            }
        } else if update {
            let _ = fs::remove_file(&old);
        }
        publish
    })();
    if result.is_err() {
        let _ = fs::remove_file(&stage);
    }
    result
}
fn check() -> io::Result<()> {
    let dir = env::temp_dir().join(format!(
        "Pulso-qa-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&dir)?;
    let exe = dir.join("Pulso.exe");
    let file = dir.join("Práctica.lnk");
    let res = (|| {
        if choose(&dir, true)?.is_some() {
            return Err(Error::other("No se canceló el asistente."));
        }
        deploy(&dir, false)?;
        deploy(&dir, false)?;
        if fs::read(&exe)? != PAYLOAD || !shortcut(&exe, &file, true)? {
            return Err(Error::other("No se pudo verificar el acceso directo."));
        }
        reopen(&dir, true)?;
        let status = Command::new(&exe).arg("--self-test").status()?;
        if !status.success() {
            return Err(Error::other("No se pudo iniciar la aplicación."));
        }
        Ok(())
    })();
    for f in [exe, file, dir.join(".pulso-app")] {
        let _ = fs::remove_file(f);
    }
    let _ = fs::remove_dir(dir);
    res
}
fn reopen(dir: &Path, check: bool) -> io::Result<()> {
    let mut command = Command::new(dir.join("Pulso.exe"));
    command.current_dir(dir);
    if check {
        if !command
            .arg("--self-test")
            .arg("--updated")
            .arg(env!("CARGO_PKG_VERSION"))
            .status()?
            .success()
        {
            return Err(Error::other("No se pudo reiniciar la aplicación."));
        }
    } else {
        command
            .arg("--updated")
            .arg(env!("CARGO_PKG_VERSION"))
            .spawn()?;
    }
    Ok(())
}
fn apply_update(dir: &Path) -> io::Result<()> {
    if env::args().nth(2).as_deref() != Some(env!("CARGO_PKG_VERSION")) {
        return Err(Error::other("No coincide la versión solicitada."));
    }
    let exe = dir.join("Pulso.exe");
    let temp = env::current_exe()?;
    if temp.parent().and_then(|p| p.file_name()) != Some(std::ffi::OsStr::new("Actualizaciones")) {
        return Err(Error::other("Inicia la actualización desde Pulso."));
    }
    for _ in 0..100 {
        if unsafe { FindWindowW(wide("Pulso.Native.4").as_ptr(), null()) }.is_null() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100))
    }
    if !unsafe { FindWindowW(wide("Pulso.Native.4").as_ptr(), null()) }.is_null() {
        return Err(Error::other("Cierra Pulso para poder continuar."));
    }
    std::thread::sleep(std::time::Duration::from_millis(450));
    if let Err(e) = deploy(dir, true) {
        if fs::read_to_string(dir.join(".pulso-app")).unwrap_or_default() == "Pulso.Bajo"
            && exe.exists()
        {
            let _ = Command::new(exe).spawn();
        }
        return Err(e);
    }
    let _ = shortcut(&exe, &links().next().unwrap()?, true);
    reopen(dir, false)
}
fn run(test: bool) -> io::Result<()> {
    let _apt = Apartment::new()?;
    if test {
        return check();
    }
    let dir = location()?;
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--update")) {
        return apply_update(&dir);
    }
    let updating = dir.join("Pulso.exe").is_file();
    let Some(desktop) = choose(&dir, false)? else {
        return Ok(());
    };
    if !unsafe { FindWindowW(wide("Pulso.Native.4").as_ptr(), null()) }.is_null() {
        return Err(Error::other(
            "Cierra Pulso y vuelve a ejecutar el instalador.",
        ));
    }
    deploy(&dir, true)?;
    let exe = dir.join("Pulso.exe");
    let mut message =
        "Pulso está instalado. Puedes importar tu copia de Pulso 3 en Ajustes.".to_string();
    for file in links().take(if desktop { 2 } else { 1 }) {
        if !file.and_then(|l| shortcut(&exe, &l, true)).unwrap_or(false) {
            message=format!("Instalación completada. No se creó uno de los accesos directos. Puedes abrir Pulso desde\n{}",exe.display());
        }
    }
    if confirm(
        &format!("{message}\n\n¿Abrir Pulso ahora?"),
        MB_YESNO | MB_ICONINFORMATION,
    ) == IDYES
    {
        if updating {
            reopen(&dir, false)?;
        } else {
            Command::new(exe).spawn()?;
        }
    }
    Ok(())
}
fn main() {
    let test = env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check"));
    if let Err(e) = run(test) {
        if !test {
            confirm(
                &format!("No se completó la operación.\n\n{e}"),
                MB_ICONERROR,
            );
        } else {
            eprintln!("{e}");
        }
        std::process::exit(1)
    }
}
