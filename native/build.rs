use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/pulso.ico");
    println!("cargo:rerun-if-changed=pulso.rc");
    println!("cargo:rerun-if-changed=pulso.manifest");
    println!("cargo:rustc-link-arg=/MANIFEST:NO");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("pulso.res");
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
    let rc = std::fs::read_dir(root)
        .unwrap()
        .flatten()
        .map(|d| d.path().join("x64/rc.exe"))
        .filter(|p| p.exists())
        .max()
        .unwrap();
    assert!(Command::new(rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&out)
        .arg("pulso.rc")
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", out.display());
}
