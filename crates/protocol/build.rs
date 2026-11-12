fn main() {
    // This crate is the common dependency of the local runtime crates. Cargo
    // can otherwise reuse another worktree's older/newer DTO artifact when the
    // same package/version shares one target and input timestamps go backwards.
    println!("cargo:rerun-if-env-changed=WINBRIDGE_BUILD_WORKSPACE");
    let source =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src");
    println!("cargo:rerun-if-changed={}", source.display());
}
