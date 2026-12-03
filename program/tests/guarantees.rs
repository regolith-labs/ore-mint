//! Runs the compiled-program suite in `svm-tests` after `cargo test-sbf` has
//! produced `ore_mint.so` and set `SBF_OUT_DIR`.

use std::{path::PathBuf, process::Command};

#[test]
fn compiled_program_guarantees() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest = manifest_dir.join("svm-tests/Cargo.toml");
    let status = Command::new("cargo")
        .current_dir(manifest_dir.join("svm-tests"))
        .env("RUSTUP_TOOLCHAIN", "1.89.0")
        .env("CARGO_TARGET_DIR", manifest_dir.join("../target/svm-tests"))
        .arg("test")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--")
        .arg("--test-threads=8")
        .status()
        .expect("failed to start the SVM test crate");
    assert!(status.success(), "SVM guarantee tests failed with {status}");
}
