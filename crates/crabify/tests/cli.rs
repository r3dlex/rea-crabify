//! Process-level tests: the built binary answers `--version`, preflights rea
//! and Node before `init`, and runs `init` from a real working directory.

use std::fs;
use std::path::Path;
use std::process::Command;

fn write_fake_toolchain(directory: &Path) -> std::ffi::OsString {
    use crabify::engine::rea_pin::REA_PIN;
    let rea = directory.join("rea");
    let rea_script = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo {REA_PIN}; exit 0; fi\nexit 1\n"
    );
    fs::write(&rea, rea_script).unwrap();
    let node = directory.join("node");
    fs::write(
        &node,
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo v26.0.0; exit 0; fi\nexit 1\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&rea, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&node, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let existing = std::env::var("PATH").unwrap_or_default();
    let mut path = std::ffi::OsString::from(directory);
    path.push(":");
    path.push(existing);
    path
}

fn fake_path_env() -> (tempfile::TempDir, std::ffi::OsString) {
    let directory = tempfile::tempdir().unwrap();
    let path = write_fake_toolchain(directory.path());
    (directory, path)
}

#[test]
fn binary_doctor_with_fake_toolchain_uses_stdout_without_panicking() {
    let (_fake, fake_path) = fake_path_env();
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(dir.path())
        .env("PATH", &fake_path)
        .arg("doctor")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stderr, b"");
    let stdout = String::from_utf8(out.stdout).expect("utf-8 stdout");
    assert!(stdout.contains("crabify: rea "), "stdout: {stdout}");
    assert!(stdout.contains("tools 0"), "stdout: {stdout}");
}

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
fn binary_init_without_rea_exits_3_with_install_hint() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(dir.path())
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
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("rea not found: install with `npx rea-agents setup`"),
        "stderr: {stderr}"
    );
    assert!(!dir.path().join(".crabify").exists());
}

#[test]
fn binary_init_in_cwd_resolves_parent_project_and_emits_json_error() {
    let (_fake, fake_path) = fake_path_env();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let first = Command::new(env!("CARGO_BIN_EXE_crabify"))
        .current_dir(root)
        .env("PATH", &fake_path)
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
        .env("PATH", &fake_path)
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
        .env("PATH", &fake_path)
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
