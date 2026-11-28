use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/calculator.ico");
    println!("cargo:rerun-if-changed=assets/calculator.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let sdk_root = PathBuf::from(
            env::var_os("ProgramFiles(x86)").unwrap_or_else(|| "C:\\Program Files (x86)".into()),
        )
        .join("Windows Kits")
        .join("10")
        .join("bin");
        let rc = env::var_os("RC")
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os("WindowsSdkVerBinPath")
                    .map(|p| PathBuf::from(p).join("x64").join("rc.exe"))
                    .filter(|p| p.is_file())
            })
            .or_else(|| {
                let mut candidates: Vec<_> = std::fs::read_dir(sdk_root)
                    .ok()?
                    .filter_map(Result::ok)
                    .map(|e| e.path().join("x64").join("rc.exe"))
                    .filter(|p| p.is_file())
                    .collect();
                candidates.sort();
                candidates.pop()
            })
            .unwrap_or_else(|| PathBuf::from("rc.exe"));
        let resource = out.join("calculator.res");
        let status = Command::new(rc)
            .arg("/nologo")
            .arg("/fo")
            .arg(&resource)
            .arg("assets/calculator.rc")
            .status()
            .expect("Windows SDK resource compiler");
        assert!(
            status.success(),
            "Calculator icon resource compilation failed"
        );
        println!("cargo:rustc-link-arg={}", resource.display());
    } else {
        let resource = out.join("calculator-icon.o");
        let status = Command::new("windres")
            .args(["-i", "assets/calculator.rc", "-o"])
            .arg(&resource)
            .status()
            .expect("Windows resource compiler (windres)");
        assert!(
            status.success(),
            "Calculator icon resource compilation failed"
        );
        println!("cargo:rustc-link-arg={}", resource.display());
    }
}
