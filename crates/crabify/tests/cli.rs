//! Process-level test: the built binary answers `--version`.

use std::process::Command;

#[test]
fn binary_prints_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .arg("--version")
        .output()
        .expect("crabify binary runs");
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).expect("utf-8 stdout");
    assert_eq!(stdout, format!("crabify {}\n", env!("CARGO_PKG_VERSION")));
}
