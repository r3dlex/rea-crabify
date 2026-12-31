//! Process-level tests: the built binary answers `--version` and runs `init`
//! from a real working directory.

use std::fs;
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

#[test]
fn binary_init_in_cwd_resolves_parent_project_and_emits_json_error() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let first = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(root)
        .args([
            "init",
            "--kind",
            "source",
            ".",
            "--basis",
            "own-code",
            "--statement",
            "Own code.",
        ])
        .output()
        .unwrap();
    assert!(
        first.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_eq!(first.stderr, b"");
    assert!(String::from_utf8_lossy(&first.stdout).starts_with("initialized "));
    let config = fs::read_to_string(root.join(".crabify/config.toml")).unwrap();
    assert!(config.contains("path = \".\""));
    assert!(root.join(".crabify/authorisation.toml").exists());
    assert!(root.join(".crabify/state.json").exists());

    let child = root.join("child");
    fs::create_dir_all(&child).unwrap();
    let refused = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(&child)
        .args([
            "init",
            "--kind",
            "source",
            ".",
            "--basis",
            "own-code",
            "--statement",
            "Own code.",
        ])
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains(".crabify"));
    assert!(!child.join(".crabify").exists());

    let json_refused = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(&child)
        .args([
            "--json",
            "init",
            "--kind",
            "source",
            ".",
            "--basis",
            "own-code",
            "--statement",
            "Own code.",
        ])
        .output()
        .unwrap();
    assert_eq!(json_refused.status.code(), Some(2));
    assert_eq!(json_refused.stderr, b"");
    let error: serde_json::Value =
        serde_json::from_slice(&json_refused.stdout).expect("one JSON document on stdout");
    assert_eq!(error["error"]["code"], "usage");
}
