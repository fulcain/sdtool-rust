use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=LSSD.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let ico_path = manifest_dir.join("LSSD.ico");
    if !ico_path.exists() {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("sdtool_icon.rc");
    let rc_content = format!("1 ICON \"{}\"\n", ico_path.display().to_string().replace('\\', "\\\\"));
    if std::fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        let res_path = out_dir.join("sdtool_icon.res");
        let ok = Command::new("rc.exe")
            .arg("/nologo")
            .arg(format!("/fo{}", res_path.display()))
            .arg(&rc_path)
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
    } else {
        let obj_path = out_dir.join("sdtool_icon.o");
        let compiler = if Command::new("windres").arg("--version").output().is_ok() {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        };
        let ok = Command::new(compiler)
            .arg("-i")
            .arg(&rc_path)
            .arg("-o")
            .arg(&obj_path)
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg={}", obj_path.display());
        }
    }
}
