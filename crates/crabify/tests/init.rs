//! In-process tests for `crabify init` and the CLI frame.

use std::fs;

#[test]
fn init_source_writes_golden_files() {
    let dir = tempfile::tempdir().unwrap();
    let out = crabify::run([
        "init",
        "--kind",
        "source",
        dir.path().to_str().unwrap(),
        "--run",
        "make run",
        "--basis",
        "own-code",
        "--statement",
        "Own code, no third-party files.",
    ]);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);

    let root = dir.path().join(".crabify");
    let config = fs::read_to_string(root.join("config.toml")).unwrap();
    insta::assert_snapshot!("init_source_config", config);

    let authorisation = fs::read_to_string(root.join("authorisation.toml")).unwrap();
    insta::assert_snapshot!("init_source_authorisation", authorisation);

    let state = fs::read_to_string(root.join("state.json")).unwrap();
    let state: serde_json::Value = serde_json::from_str(&state).unwrap();
    insta::assert_json_snapshot!("init_source_state", state);
}

#[test]
fn init_without_basis_is_usage_error_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let out = crabify::run([
        "init",
        "--kind",
        "source",
        dir.path().to_str().unwrap(),
        "--statement",
        "Own code.",
    ]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("--basis"), "stderr: {}", out.stderr);
    assert!(!dir.path().join(".crabify").exists());
}

#[test]
fn init_refuses_existing_crabify_unless_forced() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().to_str().unwrap();
    let first = crabify::run([
        "init",
        "--kind",
        "source",
        source,
        "--basis",
        "own-code",
        "--statement",
        "first",
    ]);
    assert_eq!(first.code, 0, "stderr: {}", first.stderr);
    let marker = dir.path().join(".crabify").join("keep.txt");
    fs::write(&marker, "keep").unwrap();

    let refused = crabify::run([
        "init",
        "--kind",
        "source",
        source,
        "--basis",
        "own-code",
        "--statement",
        "second",
    ]);
    assert_eq!(refused.code, 2);
    assert!(
        refused.stderr.contains(".crabify"),
        "stderr: {}",
        refused.stderr
    );
    let before =
        fs::read_to_string(dir.path().join(".crabify").join("authorisation.toml")).unwrap();
    assert!(before.contains("first"));

    let forced = crabify::run([
        "init",
        "--kind",
        "source",
        source,
        "--basis",
        "own-code",
        "--statement",
        "second",
        "--force",
    ]);
    assert_eq!(forced.code, 0, "stderr: {}", forced.stderr);
    assert!(marker.exists());
    let after = fs::read_to_string(dir.path().join(".crabify").join("authorisation.toml")).unwrap();
    assert!(after.contains("second"));
}

#[test]
fn unknown_command_with_json_emits_json_error() {
    let out = crabify::run(["--json", "frobnicate"]);
    assert_eq!(out.code, 2);
    let error: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(error["error"]["code"], "usage");
}

#[test]
fn init_binary_and_spec_record_kind_with_project_root() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("prog.bin"), b"binary").unwrap();
    let root = dir.path().to_str().unwrap();
    let binary = crabify::run([
        "init",
        "--json",
        "-C",
        root,
        "--kind",
        "binary",
        "prog.bin",
        "--basis",
        "licensed",
        "--statement",
        "Licensed copy.",
    ]);
    assert_eq!(binary.code, 0, "stderr: {}", binary.stderr);
    let json: serde_json::Value = serde_json::from_str(&binary.stdout).unwrap();
    assert_eq!(json["command"], "init");
    let config = fs::read_to_string(dir.path().join(".crabify").join("config.toml")).unwrap();
    assert!(config.contains("kind = \"binary\""));
    assert!(config.contains("path = \"prog.bin\""));

    let spec_dir = tempfile::tempdir().unwrap();
    fs::write(spec_dir.path().join("spec.md"), b"# spec").unwrap();
    let spec_root = spec_dir.path().to_str().unwrap();
    let spec = crabify::run([
        "init",
        "-C",
        spec_root,
        "--kind",
        "spec",
        "spec.md",
        "--basis",
        "research",
        "--statement",
        "Research only.",
    ]);
    assert_eq!(spec.code, 0, "stderr: {}", spec.stderr);
    let spec_config =
        fs::read_to_string(spec_dir.path().join(".crabify").join("config.toml")).unwrap();
    assert!(spec_config.contains("kind = \"spec\""));
}

#[test]
fn init_rejects_unknown_source_language() {
    let dir = tempfile::tempdir().unwrap();
    let out = crabify::run([
        "init",
        "--kind",
        "source",
        dir.path().to_str().unwrap(),
        "--language",
        "klingon",
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
    ]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("powershell"), "stderr: {}", out.stderr);
    assert!(!dir.path().join(".crabify").exists());
}
