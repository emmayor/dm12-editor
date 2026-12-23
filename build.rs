//! Puts the icon into the Windows executable, for Explorer and the taskbar.

use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let icon = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/icon/icon.ico");
    let script = out.join("icon.rc");
    let resource = out.join("icon.res");
    fs::write(&script, format!("1 ICON \"{}\"\n", icon.display().to_string().replace('\\', "/"))).unwrap();
    // The resource compiler comes with the Visual Studio environment build.cmd loads.
    match Command::new("rc.exe").arg("/nologo").arg("/fo").arg(&resource).arg(&script).status() {
        Ok(status) if status.success() => println!("cargo:rustc-link-arg-bins={}", resource.display()),
        _ => println!("cargo:warning=rc.exe did not run, so the executable has no icon; build with build.cmd"),
    }
}
