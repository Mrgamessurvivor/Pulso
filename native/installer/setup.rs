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
        let title = wide("Pulso 4.0.1   ·   Instalación para Windows");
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
    let stage = dir.join("Pulso.installing");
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
fn run(test: bool) -> io::Result<()> {
    let _apt = Apartment::new()?;
    if test {
        return check();
    }
    let dir = location()?;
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
        Command::new(exe).spawn()?;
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
