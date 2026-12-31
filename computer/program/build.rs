//! What Windows shows about the program and how it treats it: the manifest (Per-Monitor V2 DPI
//! awareness, so every coordinate is a physical pixel; UTF-8 code page; no elevation), the
//! icon, and the name and version in the file's properties and in Task Manager.

use std::path::Path;

const MANIFEST: &str = "shadows-computer.exe.manifest";
const ICON: &str = "icon.ico";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={MANIFEST}");
    println!("cargo:rerun-if-changed={ICON}");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os != "windows" || env != "msvc" {
        return;
    }
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
        Path::new(&dir).join(MANIFEST).display()
    );
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon(ICON)
        .set("ProductName", "Shadows Computer")
        .set("FileDescription", "Shadows Computer")
        .set("CompanyName", "Shadows")
        .set("LegalCopyright", "MIT or Apache-2.0. Based on Wingmode.")
        .compile()
        .expect("rc.exe from the Windows SDK makes the resources");
}
