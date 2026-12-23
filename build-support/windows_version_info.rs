use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Embeds Windows VERSIONINFO resources (and optionally an icon) into the
/// resulting binary. Proper publisher/product/version metadata is required for
/// Windows to show a meaningful file identity instead of "Unknown publisher".
pub fn embed_windows_resources(
    company: &str,
    product: &str,
    description: &str,
    internal_name: &str,
    original_filename: &str,
    icon: Option<&Path>,
) {
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let mut parts: Vec<u32> = version
        .split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0))
        .collect();
    while parts.len() < 4 {
        parts.push(0);
    }
    let numeric = format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
    let dotted = format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3]);

    let mut rc = String::new();
    if let Some(icon_path) = icon
        && icon_path.exists()
    {
        let escaped = icon_path.to_string_lossy().replace('\\', "/");
        rc.push_str(&format!("1 ICON \"{escaped}\"\r\n\r\n"));
    }
    rc.push_str(&format!(
        "1 VERSIONINFO\r\n\
         FILEVERSION {numeric}\r\n\
         PRODUCTVERSION {numeric}\r\n\
         FILEFLAGSMASK 0x3fL\r\n\
         FILEFLAGS 0x0L\r\n\
         FILEOS 0x40004L\r\n\
         FILETYPE 0x1L\r\n\
         FILESUBTYPE 0x0L\r\n\
         BEGIN\r\n\
             BLOCK \"StringFileInfo\"\r\n\
             BEGIN\r\n\
                 BLOCK \"040904b0\"\r\n\
                 BEGIN\r\n\
                     VALUE \"CompanyName\", \"{company}\"\r\n\
                     VALUE \"FileDescription\", \"{description}\"\r\n\
                     VALUE \"FileVersion\", \"{dotted}\"\r\n\
                     VALUE \"InternalName\", \"{internal_name}\"\r\n\
                     VALUE \"LegalCopyright\", \"Copyright (C) 2026 {company}\"\r\n\
                     VALUE \"OriginalFilename\", \"{original_filename}\"\r\n\
                     VALUE \"ProductName\", \"{product}\"\r\n\
                     VALUE \"ProductVersion\", \"{dotted}\"\r\n\
                 END\r\n\
             END\r\n\
             BLOCK \"VarFileInfo\"\r\n\
             BEGIN\r\n\
                 VALUE \"Translation\", 0x409, 1200\r\n\
             END\r\n\
         END\r\n"
    ));

    let rc_path = out_dir.join("kestrel_version.rc");
    if fs::write(&rc_path, rc).is_err() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        if let Some(rc_exe) = find_sdk_rc() {
            let res_path = out_dir.join("kestrel_version.res");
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
        let obj_path = out_dir.join("kestrel_version_res.o");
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
    if let Ok(status) = Command::new("where").arg("rc.exe").output()
        && status.status.success()
        && let Some(first) = String::from_utf8_lossy(&status.stdout).lines().next()
    {
        let p = PathBuf::from(first.trim());
        if p.exists() {
            return Some(p);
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
