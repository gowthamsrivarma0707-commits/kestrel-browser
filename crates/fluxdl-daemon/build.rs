include!("../../build-support/windows_version_info.rs");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../build-support/windows_version_info.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    embed_windows_resources(
        "Kestrel Browser Project",
        "Kestrel x Aegis Browser",
        "FluxDL Download Daemon",
        "fluxdl",
        "fluxdl.exe",
        None,
    );
}
