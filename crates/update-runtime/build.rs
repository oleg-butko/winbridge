fn main() {
    // Watch the external implementation and identify the checkout when SDK
    // worktrees share a target directory.
    println!("cargo:rerun-if-env-changed=WINBRIDGE_BUILD_WORKSPACE");
    let source = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../../apps/update/src");
    println!("cargo:rerun-if-changed={}", source.display());
}
