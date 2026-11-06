fn main() {
    println!("cargo:rerun-if-env-changed=WINBRIDGE_BUILD_WORKSPACE");
    let source = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../../apps/worker/src");
    println!("cargo:rerun-if-changed={}", source.display());
}
