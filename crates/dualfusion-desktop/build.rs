use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(has_gtk_layer_shell)");
    println!("cargo:rerun-if-env-changed=DUALFUSION_DESKTOP_HTML");
    let path = if let Ok(explicit) = std::env::var("DUALFUSION_DESKTOP_HTML") {
        PathBuf::from(explicit)
    } else {
        let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        manifest_dir
            .join("../../ui/desktop/dist/index.html")
            .canonicalize()
            .unwrap_or_else(|_| manifest_dir.join("../../ui/desktop/dist/index.html"))
    };
    println!("cargo:rerun-if-changed={}", path.display());
    println!(
        "cargo:rustc-env=DUALFUSION_DESKTOP_HTML_PATH={}",
        path.display()
    );

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
        && let Ok(out) = Command::new("pkg-config")
            .args(["--libs", "gtk-layer-shell-0"])
            .output()
        && out.status.success()
    {
        println!("cargo::rustc-cfg=has_gtk_layer_shell");
        for token in String::from_utf8_lossy(&out.stdout).split_whitespace() {
            if let Some(dir) = token.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={dir}");
            } else if let Some(lib) = token.strip_prefix("-l") {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
    }
}
