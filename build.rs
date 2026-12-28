//! Best-effort Windows exe icon embedding. If a resource compiler
//! (windres for GNU targets, rc.exe for MSVC) is available, compile
//! app.rc and link it; otherwise skip with a warning. Never fail the
//! build for the icon - the .ico also ships in assets/.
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
        // Load the DLLs in the import table from System32 only, never from
        // the folder of the exe (a portable copy may run from Downloads).
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
        let res = out_dir.join("app.res");
        let rc = find_rc_exe();
        let ok = Command::new(&rc)
            .arg("/nologo")
            .arg(format!("/fo{}", res.display()))
            .arg("app.rc")
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        } else {
            println!("cargo:warning=rc.exe not found on PATH or in Windows Kits; exe icon not embedded (assets/rusty-settings.ico still shipped)");
        }
    }
}

/// rc.exe is often not on PATH even when the Windows SDK is installed
/// (Anuj's PC, v1). Look under the standard Windows Kits 10 locations,
/// newest SDK version first, for the host-arch rc.exe.
fn find_rc_exe() -> PathBuf {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return PathBuf::from("rc.exe");
    }
    let host = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "x64"
    };
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = std::env::var(var) {
            roots.push(
                PathBuf::from(pf)
                    .join("Windows Kits")
                    .join("10")
                    .join("bin"),
            );
        }
    }
    if let Ok(sdk) = std::env::var("WindowsSdkDir") {
        roots.push(PathBuf::from(sdk).join("bin"));
    }
    for root in roots {
        // Versioned subdirs like 10.0.26100.0\x64\rc.exe, newest first.
        let mut versions: Vec<PathBuf> = std::fs::read_dir(&root)
            .map(|rd| {
                rd.filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.is_dir())
                    .collect()
            })
            .unwrap_or_default();
        versions.sort();
        versions.reverse();
        for v in versions {
            let cand = v.join(host).join("rc.exe");
            if cand.exists() {
                return cand;
            }
        }
        let cand = root.join(host).join("rc.exe");
        if cand.exists() {
            return cand;
        }
    }
    PathBuf::from("rc.exe")
}
