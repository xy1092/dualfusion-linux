use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(has_gtk4_layer_shell)");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
        && let Ok(out) = Command::new("pkg-config")
            .args(["--libs", "gtk4-layer-shell-0"])
            .output()
        && out.status.success()
    {
        println!("cargo::rustc-cfg=has_gtk4_layer_shell");
        for token in String::from_utf8_lossy(&out.stdout).split_whitespace() {
            if let Some(dir) = token.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={dir}");
            } else if let Some(lib) = token.strip_prefix("-l") {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
    }
}
