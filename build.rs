//! Best-effort Windows exe icon embedding. If a resource compiler
//! (windres for GNU targets, rc.exe for MSVC) is available, compile
//! app.rc and link it; otherwise skip with a warning. Never fail the
//! build for the icon — the .ico also ships in assets/.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/rusty-settings.ico");
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    if target.contains("gnu") {
        let res = out_dir.join("app_res.o");
        let ok = Command::new("x86_64-w64-mingw32-windres")
            .args(["app.rc", "-O", "coff", "-o"])
            .arg(&res)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        } else {
            println!("cargo:warning=windres not found; exe icon not embedded (assets/rusty-settings.ico still shipped)");
        }
    } else if target.contains("msvc") {
        let res = out_dir.join("app.res");
        let ok = Command::new("rc.exe")
            .arg("/nologo")
            .arg(format!("/fo{}", res.display()))
            .arg("app.rc")
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        } else {
            println!("cargo:warning=rc.exe not found; exe icon not embedded (assets/rusty-settings.ico still shipped)");
        }
    }
}
