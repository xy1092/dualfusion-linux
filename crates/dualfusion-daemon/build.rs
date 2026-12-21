fn main() {
    println!("cargo:rerun-if-changed=src/pipewire.c");
    pkg_config::Config::new()
        .probe("opus")
        .expect("libopus development files");
    let pw = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("libpipewire-0.3")
        .expect("PipeWire development files");
    let mut build = cc::Build::new();
    build.opt_level(2);
    for inc in &pw.include_paths {
        build.flag("-isystem").flag(inc.to_string_lossy().as_ref());
    }
    build
        .file("src/pipewire.c")
        .flag("-std=gnu11")
        .flag("-fno-strict-aliasing")
        .warnings_into_errors(true)
        .compile("dualfusion_pw");
    // With --as-needed the archive must precede its shared-library imports.
    for path in pw.link_paths {
        println!("cargo:rustc-link-search=native={}", path.display());
    }
    for lib in pw.libs {
        println!("cargo:rustc-link-lib={lib}");
    }
}
