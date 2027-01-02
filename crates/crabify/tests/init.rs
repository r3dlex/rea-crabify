//! In-process tests for `crabify init` and the CLI frame.

use std::fs;

mod test_support;

use test_support::FakeEngine;

fn run<I, S>(args: I) -> crabify::Outcome
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    crabify::run_with_engine(args, &FakeEngine::available())
}

fn init_args<'a>(
    root: &'a str,
    kind: &'a str,
    path: &'a str,
    basis: &'a str,
    statement: &'a str,
) -> Vec<&'a str> {
    vec![
        "-C",
        root,
        "init",
        "--kind",
        kind,
        path,
        "--basis",
        basis,
        "--statement",
        statement,
    ]
}

#[test]
fn init_source_writes_golden_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let out = run([
        "-C",
        root,
        "init",
        "--kind",
        "source",
        ".",
        "--language",
        "c",
        "--build",
        "make",
        "--run",
        "make run",
        "--basis",
        "own-code",
        "--statement",
        "Own code, no third-party files.",
    ]);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(
        out.stdout,
        format!("initialized {}/.crabify\n", root.trim_end_matches('/'))
    );

    let project = dir.path().join(".crabify");
    let config = fs::read_to_string(project.join("config.toml")).unwrap();
    insta::assert_snapshot!("init_source_config", config);

    let authorisation = fs::read_to_string(project.join("authorisation.toml")).unwrap();
    insta::assert_snapshot!("init_source_authorisation", authorisation);

    let state = fs::read_to_string(project.join("state.json")).unwrap();
    insta::assert_snapshot!("init_source_state", state);
}

#[test]
fn init_without_basis_is_usage_error_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let out = run([
        "-C",
        root,
        "init",
        "--kind",
        "source",
        ".",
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
    let root = dir.path().to_str().unwrap();
    let first = run(init_args(root, "source", ".", "own-code", "first"));
    assert_eq!(first.code, 0, "stderr: {}", first.stderr);
    let marker = dir.path().join(".crabify").join("keep.txt");
    fs::write(&marker, "keep").unwrap();

    let refused = run(init_args(root, "source", ".", "own-code", "second"));
    assert_eq!(refused.code, 2);
    assert!(
        refused.stderr.contains(".crabify"),
        "stderr: {}",
        refused.stderr
    );
    let before =
        fs::read_to_string(dir.path().join(".crabify").join("authorisation.toml")).unwrap();
    assert!(before.contains("first"));

    let forced = run([
        "-C",
        root,
        "init",
        "--kind",
        "source",
        ".",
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
fn init_json_overwrite_error_is_single_json_document_on_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    assert_eq!(
        run(init_args(root, "source", ".", "own-code", "first")).code,
        0
    );
    let refused = run([
        "-C",
        root,
        "--json",
        "init",
        "--kind",
        "source",
        ".",
        "--basis",
        "own-code",
        "--statement",
        "second",
    ]);
    assert_eq!(refused.code, 2);
    assert_eq!(refused.stderr, "");
    let error: serde_json::Value = serde_json::from_str(&refused.stdout).unwrap();
    assert_eq!(error["error"]["code"], "usage");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains(".crabify")
    );
}

#[test]
fn unknown_command_with_json_emits_json_error() {
    let out = run(["--json", "frobnicate"]);
    assert_eq!(out.code, 2);
    let error: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(error["error"]["code"], "usage");
    assert_eq!(out.stderr, "");
}

#[test]
fn json_after_double_dash_is_not_json_mode() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let out = run(["-C", root, "init", "--", "--json"]);
    assert_eq!(out.code, 2);
    assert_eq!(out.stdout, "");
    assert_ne!(out.stderr, "");
    assert!(!dir.path().join(".crabify").exists());
}

#[test]
fn init_binary_and_spec_record_kind_with_project_root() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("prog.bin"), b"binary").unwrap();
    let root = dir.path().to_str().unwrap();
    let binary = run([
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
    assert!(!config.contains("language"));

    let spec_dir = tempfile::tempdir().unwrap();
    fs::write(spec_dir.path().join("spec.md"), b"# spec").unwrap();
    let spec_root = spec_dir.path().to_str().unwrap();
    let spec = run([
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
    let root = dir.path().to_str().unwrap();
    let out = run([
        "-C",
        root,
        "init",
        "--kind",
        "source",
        ".",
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

#[test]
fn init_requires_existing_matching_input_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    fs::write(dir.path().join("file.txt"), b"file").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();

    let cases: Vec<Vec<&str>> = vec![
        init_args(root, "source", "missing", "own-code", "Own code."),
        init_args(root, "source", "file.txt", "own-code", "Own code."),
        init_args(root, "binary", "missing", "licensed", "Licensed."),
        init_args(root, "binary", "folder", "licensed", "Licensed."),
        init_args(root, "spec", "missing", "research", "Research."),
        init_args(root, "spec", "folder", "research", "Research."),
        vec![
            "-C",
            root,
            "init",
            "--kind",
            "source",
            "",
            "--basis",
            "own-code",
            "--statement",
            "Own code.",
        ],
    ];
    for args in cases {
        let out = run(&args);
        assert_eq!(out.code, 2, "args {args:?} stderr: {}", out.stderr);
        assert!(
            !dir.path().join(".crabify").exists(),
            "created .crabify for {args:?}"
        );
    }
}

#[test]
fn init_rejects_language_for_binary_and_blank_statement() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("prog.bin"), b"binary").unwrap();
    let root = dir.path().to_str().unwrap();
    let out = run([
        "-C",
        root,
        "init",
        "--kind",
        "binary",
        "prog.bin",
        "--language",
        "c",
        "--basis",
        "licensed",
        "--statement",
        "Licensed.",
    ]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("--language"), "stderr: {}", out.stderr);

    let blank = run(init_args(root, "source", ".", "own-code", "   "));
    assert_eq!(blank.code, 2);
    assert!(
        blank.stderr.contains("--statement"),
        "stderr: {}",
        blank.stderr
    );
    assert!(!dir.path().join(".crabify").exists());
}

#[test]
fn init_quiet_and_verbose_control_human_output() {
    let quiet_dir = tempfile::tempdir().unwrap();
    let quiet_root = quiet_dir.path().to_str().unwrap();
    let quiet = run([
        "-C",
        quiet_root,
        "--quiet",
        "init",
        "--kind",
        "source",
        ".",
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
    ]);
    assert_eq!(quiet.code, 0);
    assert_eq!(quiet.stdout, "");
    assert_eq!(quiet.stderr, "");

    let verbose_dir = tempfile::tempdir().unwrap();
    let verbose_root = verbose_dir.path().to_str().unwrap();
    let verbose = run([
        "-C",
        verbose_root,
        "--verbose",
        "init",
        "--kind",
        "source",
        ".",
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
    ]);
    assert_eq!(verbose.code, 0);
    assert!(verbose.stdout.starts_with("initialized "));
    assert!(verbose.stderr.contains("wrote "));
    assert!(verbose.stderr.contains("config.toml"));
}

#[cfg(unix)]
#[test]
fn init_force_refuses_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_str().unwrap();
    let project = dir.path().join(".crabify");
    fs::create_dir_all(&project).unwrap();
    let outside = dir.path().join("outside.txt");
    fs::write(&outside, "secret").unwrap();
    symlink(&outside, project.join("config.toml")).unwrap();
    let refused = run([
        "-C",
        root,
        "init",
        "--kind",
        "source",
        ".",
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
        "--force",
    ]);
    assert_ne!(refused.code, 0);
    assert!(
        refused.stderr.contains("symlink"),
        "stderr: {}",
        refused.stderr
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), "secret");

    let link_dir = tempfile::tempdir().unwrap();
    let link_root = link_dir.path().to_str().unwrap();
    let real = link_dir.path().join("real");
    fs::create_dir_all(&real).unwrap();
    symlink(&real, link_dir.path().join(".crabify")).unwrap();
    let refused_link = run([
        "-C",
        link_root,
        "init",
        "--kind",
        "source",
        ".",
        "--basis",
        "own-code",
        "--statement",
        "Own code.",
        "--force",
    ]);
    assert_ne!(refused_link.code, 0);
    assert!(!real.join("config.toml").exists());
}
