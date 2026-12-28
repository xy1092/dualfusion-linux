use std::path::PathBuf;

fn main() {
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
}
