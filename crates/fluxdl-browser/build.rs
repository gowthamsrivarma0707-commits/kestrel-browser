use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/kestrel.ico");

    let is_windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let has_gui = env::var_os("CARGO_FEATURE_GUI").is_some();
    if !is_windows || !has_gui {
        return;
    }

    embed_windows_icon();
    copy_webview2_loader();
}

fn embed_windows_icon() {
    let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR").map(PathBuf::from) else {
        return;
    };
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let ico_path = manifest_dir.join("assets").join("kestrel.ico");
    if !ico_path.exists() {
        return;
    }

    let escaped = ico_path.to_string_lossy().replace('\\', "\\\\");
    let rc_content = format!("1 ICON \"{escaped}\"\r\n");
    let rc_path = out_dir.join("kestrel.rc");
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        if let Some(rc_exe) = find_sdk_rc() {
            let res_path = out_dir.join("kestrel.res");
            let ok = Command::new(rc_exe)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok && res_path.exists() {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
            }
        }
    } else {
        let obj_path = out_dir.join("kestrel_res.o");
        let ok = Command::new("windres")
            .arg(&rc_path)
            .arg("-o")
            .arg(&obj_path)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok && obj_path.exists() {
            println!("cargo:rustc-link-arg-bins={}", obj_path.display());
        }
    }
}

fn find_sdk_rc() -> Option<PathBuf> {
    if let Ok(status) = Command::new("where").arg("rc.exe").output() {
        if status.status.success() {
            if let Some(first) = String::from_utf8_lossy(&status.stdout).lines().next() {
                let p = PathBuf::from(first.trim());
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }

    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = fs::read_dir(kits).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.exists())
        .collect();
    candidates.sort();
    candidates.pop()
}

fn copy_webview2_loader() {
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => return,
    };

    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };

    // Find the <target>/<profile> directory for both legacy (`build/<pkg>-<hash>/out`)
    // and modern (`build/<pkg>/<hash>/out`) Cargo layouts.
    let Some(profile_dir) = out_dir
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
        .and_then(|build| build.parent())
    else {
        return;
    };
    let build_dir = profile_dir.join("build");
    let Ok(entries) = fs::read_dir(&build_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.starts_with("webview2-com-sys") {
            continue;
        }
        let candidate = find_loader_dll(&entry.path(), arch);
        if let Some(src) = candidate {
            let dst = profile_dir.join("WebView2Loader.dll");
            let needs_copy = match (fs::metadata(&src), fs::metadata(&dst)) {
                (Ok(sm), Ok(dm)) => sm.len() != dm.len(),
                (Ok(_), Err(_)) => true,
                _ => false,
            };
            if needs_copy {
                let _ = fs::copy(&src, &dst);
            }
            break;
        }
    }
}

fn find_loader_dll(dir: &Path, arch: &str) -> Option<PathBuf> {
    let direct = dir.join("out").join(arch).join("WebView2Loader.dll");
    if direct.exists() {
        return Some(direct);
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path().join("out").join(arch).join("WebView2Loader.dll");
        if p.exists() {
            return Some(p);
        }
    }
    None
}
