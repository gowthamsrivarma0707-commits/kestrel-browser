include!("../../build-support/windows_version_info.rs");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../build-support/windows_version_info.rs");
    println!("cargo:rerun-if-changed=assets/kestrel.ico");

    let is_windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let has_gui = env::var_os("CARGO_FEATURE_GUI").is_some();
    if !is_windows || !has_gui {
        return;
    }

    let icon = env::var("CARGO_MANIFEST_DIR")
        .map(|d| PathBuf::from(d).join("assets").join("kestrel.ico"))
        .ok();
    embed_windows_resources(
        "Kestrel Browser Project",
        "Kestrel x Aegis Browser",
        "Kestrel x Aegis Privacy Browser",
        "fluxdl-browser",
        "fluxdl-browser.exe",
        icon.as_deref(),
    );
    copy_webview2_loader();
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
