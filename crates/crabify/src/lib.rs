//! `crabify`: Rust helpers and checks behind the crabify agent skills.

use clap::{Args, Parser, Subcommand, ValueEnum, error::ErrorKind};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub mod engine;

use engine::{Engine, EngineError, NodeInfo, Probe, probe_process_version};

/// The crate version, as printed by `crabify --version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Output of one CLI invocation, kept in memory so tests can call [`run`]
/// without spawning a process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Process exit code.
    pub code: i32,
    /// Text for standard output.
    pub stdout: String,
    /// Text for standard error.
    pub stderr: String,
}

const MANUAL_PATH: &str = "docs/spec/cli.md";

const LANGUAGES: [&str; 11] = [
    "c",
    "cpp",
    "typescript",
    "javascript",
    "python",
    "go",
    "java",
    "csharp",
    "ruby",
    "shell",
    "powershell",
];

const INIT_FILES: [&str; 3] = ["config.toml", "authorisation.toml", "state.json"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Kind {
    Source,
    Binary,
    Spec,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Binary => "binary",
            Self::Spec => "spec",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Basis {
    OwnCode,
    Licensed,
    OpenSource,
    Interoperability,
    Research,
    Other,
}

impl Basis {
    fn as_str(self) -> &'static str {
        match self {
            Self::OwnCode => "own-code",
            Self::Licensed => "licensed",
            Self::OpenSource => "open-source",
            Self::Interoperability => "interoperability",
            Self::Research => "research",
            Self::Other => "other",
        }
    }
}

#[derive(Parser)]
#[command(
    name = "crabify",
    version = VERSION,
    about = "Rust helpers and checks behind the crabify agent skills"
)]
struct Cli {
    #[arg(global = true, short = 'C', value_name = "DIR")]
    project: Option<PathBuf>,
    #[arg(global = true, long)]
    json: bool,
    #[arg(global = true, long)]
    quiet: bool,
    #[arg(global = true, long)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init(InitArgs),
    Doctor,
    Engine(EngineArgs),
    Capture(CaptureArgs),
    Receipt(ReceiptArgs),
}

#[derive(Args)]
struct EngineArgs {
    #[command(subcommand)]
    action: EngineAction,
}

#[derive(Subcommand)]
enum EngineAction {
    Status,
    Probe,
}

#[derive(Args)]
struct CaptureArgs {
    #[command(subcommand)]
    action: CaptureAction,
}

#[derive(Subcommand)]
enum CaptureAction {
    Run {
        #[arg(value_name = "SCENARIO_TOML")]
        scenario: PathBuf,
    },
}

#[derive(Args)]
struct ReceiptArgs {
    #[command(subcommand)]
    action: ReceiptAction,
}

#[derive(Subcommand)]
enum ReceiptAction {
    Build {
        #[arg(value_name = "UNIT")]
        unit: String,
    },
    Verify {
        #[arg(value_name = "UNIT")]
        unit: String,
    },
}

#[derive(Args)]
struct InitArgs {
    #[arg(long, value_enum, default_value_t = Kind::Source)]
    kind: Kind,
    #[arg(value_name = "PATH")]
    path: PathBuf,
    #[arg(long)]
    language: Option<String>,
    #[arg(long = "run", value_name = "CMD")]
    run_cmd: Option<String>,
    #[arg(long = "build", value_name = "CMD")]
    build_cmd: Option<String>,
    #[arg(long, value_enum)]
    basis: Basis,
    #[arg(long)]
    statement: String,
    #[arg(long)]
    force: bool,
}

#[derive(Serialize)]
struct ConfigToml<'a> {
    schema: &'static str,
    kind: &'static str,
    path: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    build_cmd: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    run_cmd: Option<&'a str>,
}

#[derive(Serialize)]
struct AuthorisationToml<'a> {
    schema: &'static str,
    basis: &'static str,
    statement: &'a str,
    recorded_by: &'static str,
    licence: &'static str,
}

#[derive(Serialize)]
struct StateJson {
    schema: &'static str,
    phase: &'static str,
    units: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug)]
enum InitError {
    Usage(String),
    Io(String),
    Engine(Outcome),
}

impl InitError {
    fn into_outcome(self, json: bool) -> Outcome {
        match self {
            Self::Usage(message) => emit_error(2, "usage", &message, json),
            Self::Io(message) => emit_error(3, "io", &message, json),
            Self::Engine(outcome) => outcome,
        }
    }
}

/// Run the CLI with `args` (without the program name).
#[must_use]
pub fn run<I, S>(args: I) -> Outcome
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    run_with_engine(args, &engine::RealEngine)
}

/// Run the CLI with `args` (without the program name) against an injected
/// engine, so tests can drive every command deterministically.
pub fn run_with_engine<I, S, E>(args: I, engine: &E) -> Outcome
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    E: engine::Engine + ?Sized,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
    let json_on_error = wants_json(&args);
    let mut command_line = vec!["crabify".to_owned()];
    command_line.extend(args.iter().cloned());
    if args.is_empty() {
        command_line.push("--help".to_owned());
    }
    match Cli::try_parse_from(command_line) {
        Ok(cli) => match &cli.command {
            Command::Init(init) => run_init(&cli, init, engine),
            Command::Doctor => run_doctor(&cli, engine),
            Command::Engine(args) => run_engine(&cli, args, engine),
            Command::Capture(args) => run_capture(&cli, args, engine),
            Command::Receipt(args) => run_receipt(&cli, args, engine),
        },
        Err(error) => clap_error(&error, json_on_error),
    }
}

/// Whether `--json` appears as a flag before a `--` separator. Value-taking
/// options skip their argument so `--statement --json` is not treated as the
/// flag, matching clap's parsing.
fn wants_json(args: &[String]) -> bool {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--" {
            break;
        }
        if arg == "--json" {
            return true;
        }
        if takes_value(arg) {
            let _ = iter.next();
        }
    }
    false
}

fn takes_value(arg: &str) -> bool {
    matches!(
        arg,
        "-C" | "--kind" | "--language" | "--run" | "--build" | "--basis" | "--statement"
    )
}

fn clap_error(error: &clap::Error, json: bool) -> Outcome {
    if matches!(
        error.kind(),
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
    ) {
        return Outcome {
            code: error.exit_code(),
            stdout: error.to_string(),
            stderr: String::new(),
        };
    }
    let message = if error.kind() == ErrorKind::UnknownArgument {
        "unknown argument (try --help)".to_owned()
    } else {
        error.to_string()
    };
    emit_error(error.exit_code(), "usage", &message, json)
}

fn emit_error(code: i32, kind: &str, message: &str, json: bool) -> Outcome {
    if json {
        let payload = serde_json::json!({"error": {"code": kind, "message": message}});
        let stdout = format!(
            "{}\n",
            serde_json::to_string(&payload)
                .unwrap_or_else(|_| "{\"error\":{\"code\":\"error\"}}".to_owned())
        );
        Outcome {
            code,
            stdout,
            stderr: String::new(),
        }
    } else {
        Outcome {
            code,
            stdout: String::new(),
            stderr: format!("crabify: {message}\n"),
        }
    }
}

fn canonical_language(requested: &str) -> Option<&'static str> {
    let lowered = requested.to_ascii_lowercase();
    match lowered.as_str() {
        "c" => Some("c"),
        "cpp" | "c++" => Some("cpp"),
        "typescript" | "ts" => Some("typescript"),
        "javascript" | "js" | "mjs" => Some("javascript"),
        "python" | "py" => Some("python"),
        "go" => Some("go"),
        "java" => Some("java"),
        "csharp" | "c#" => Some("csharp"),
        "ruby" | "rb" => Some("ruby"),
        "shell" | "sh" | "bash" => Some("shell"),
        "powershell" | "pwsh" => Some("powershell"),
        _ => None,
    }
}

fn resolve_language(args: &InitArgs) -> Result<Option<&'static str>, InitError> {
    if args.kind == Kind::Source {
        let requested = args.language.as_deref().unwrap_or("c");
        let Some(canonical) = canonical_language(requested) else {
            let message = format!(
                "unknown language `{requested}`; v0 languages: {}",
                LANGUAGES.join(", ")
            );
            return Err(InitError::Usage(message));
        };
        return Ok(Some(canonical));
    }
    if args.language.is_some() {
        return Err(InitError::Usage(
            "--language is only valid with --kind source".to_owned(),
        ));
    }
    Ok(None)
}

/// Project root: `-C <dir>` when given, else the nearest ancestor containing
/// `.crabify/`, else the current directory (docs/spec/cli.md).
fn resolve_project_root_from(project: Option<&Path>, cwd: &Path) -> Result<PathBuf, InitError> {
    if let Some(dir) = project {
        if dir.as_os_str().is_empty() {
            return Err(InitError::Usage("-C requires a directory".to_owned()));
        }
        let meta = fs::metadata(dir).map_err(|error| {
            InitError::Usage(format!("project root {}: {error}", dir.display()))
        })?;
        if !meta.is_dir() {
            return Err(InitError::Usage(format!(
                "project root {} is not a directory",
                dir.display()
            )));
        }
        return Ok(dir.to_path_buf());
    }
    let mut current = cwd.to_path_buf();
    loop {
        if fs::symlink_metadata(current.join(".crabify")).is_ok() {
            return Ok(current);
        }
        let Some(parent) = current.parent() else {
            break;
        };
        current = parent.to_path_buf();
    }
    Ok(cwd.to_path_buf())
}

fn resolve_project_root(project: Option<&Path>) -> Result<PathBuf, InitError> {
    let cwd = std::env::current_dir()
        .map_err(|error| InitError::Io(format!("cannot determine current directory: {error}")))?;
    resolve_project_root_from(project, &cwd)
}

/// Resolve the positional input path against the project root, check its type
/// and return the recorded path relative to the root where possible.
fn resolve_input(root: &Path, kind: Kind, raw: &Path) -> Result<(PathBuf, String), InitError> {
    if raw.as_os_str().is_empty() {
        return Err(InitError::Usage("input path must not be empty".to_owned()));
    }
    let input = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        root.join(raw)
    };
    let meta = fs::metadata(&input)
        .map_err(|error| InitError::Usage(format!("input path {}: {error}", input.display())))?;
    let expected = match kind {
        Kind::Source => meta.is_dir(),
        Kind::Binary | Kind::Spec => meta.is_file(),
    };
    if !expected {
        let wanted = match kind {
            Kind::Source => "a directory",
            Kind::Binary | Kind::Spec => "a file",
        };
        return Err(InitError::Usage(format!(
            "{} input {} must be {wanted}",
            kind.as_str(),
            input.display()
        )));
    }
    let display = display_input_path(root, &input);
    Ok((input, display))
}

fn display_input_path(root: &Path, input: &Path) -> String {
    let root_abs = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let input_abs = fs::canonicalize(input).unwrap_or_else(|_| input.to_path_buf());
    if input_abs == root_abs {
        return ".".to_owned();
    }
    if let Ok(relative) = input_abs.strip_prefix(&root_abs) {
        if relative.as_os_str().is_empty() {
            return ".".to_owned();
        }
        return relative.to_string_lossy().replace('\\', "/");
    }
    input_abs.to_string_lossy().replace('\\', "/")
}

fn guess_licence(root: &Path) -> &'static str {
    for name in [
        "LICENSE",
        "LICENSE.md",
        "LICENSE.txt",
        "COPYING",
        "COPYING.md",
    ] {
        let Ok(text) = fs::read_to_string(root.join(name)) else {
            continue;
        };
        let upper = text.to_ascii_uppercase();
        if upper.contains("MIT LICENSE") || upper.contains("PERMISSION IS HEREBY GRANTED") {
            return "MIT";
        }
        if upper.contains("APACHE LICENSE") {
            return "Apache-2.0";
        }
        if upper.contains("GNU GENERAL PUBLIC LICENSE") {
            if upper.contains("VERSION 3") {
                return "GPL-3.0-only";
            }
            if upper.contains("VERSION 2") {
                return "GPL-2.0-only";
            }
        }
        if upper.contains("BSD 3-CLAUSE")
            || upper.contains("NEITHER THE NAME OF THE COPYRIGHT HOLDER")
        {
            return "BSD-3-Clause";
        }
        return "unknown";
    }
    "unknown"
}

fn prepare_project_dir(project_dir: &Path, force: bool) -> Result<(), InitError> {
    match fs::symlink_metadata(project_dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(InitError::Io(format!(
                    "refusing to use {}: it is a symlink",
                    project_dir.display()
                )));
            }
            if !meta.is_dir() {
                return Err(InitError::Io(format!(
                    "{} exists and is not a directory",
                    project_dir.display()
                )));
            }
            if !force {
                return Err(InitError::Usage(format!(
                    "{} already exists; pass --force to overwrite",
                    project_dir.display()
                )));
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(project_dir).map_err(|error| {
                InitError::Io(format!("cannot create {}: {error}", project_dir.display()))
            })?;
            let meta = fs::symlink_metadata(project_dir).map_err(|error| {
                InitError::Io(format!("cannot inspect {}: {error}", project_dir.display()))
            })?;
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(InitError::Io(format!(
                    "{} is not a real directory",
                    project_dir.display()
                )));
            }
            Ok(())
        }
        Err(error) => Err(InitError::Io(format!(
            "cannot inspect {}: {error}",
            project_dir.display()
        ))),
    }
}

fn check_target_files(project_dir: &Path) -> Result<(), InitError> {
    for name in INIT_FILES {
        let path = project_dir.join(name);
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(InitError::Io(format!(
                        "refusing to overwrite symlink {}",
                        path.display()
                    )));
                }
                if meta.is_dir() {
                    return Err(InitError::Io(format!(
                        "refusing to overwrite directory {}",
                        path.display()
                    )));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(InitError::Io(format!(
                    "cannot inspect {}: {error}",
                    path.display()
                )));
            }
        }
    }
    Ok(())
}

fn create_temp_file(
    project_dir: &Path,
    name: &str,
    index: usize,
) -> Result<(PathBuf, File), InitError> {
    let pid = std::process::id();
    for attempt in 0..100u32 {
        let candidate = project_dir.join(format!(".{name}.tmp-{pid}-{index}-{attempt}"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(InitError::Io(format!(
                    "cannot create temporary file in {}: {error}",
                    project_dir.display()
                )));
            }
        }
    }
    Err(InitError::Io(format!(
        "cannot create a unique temporary file in {}",
        project_dir.display()
    )))
}

fn cleanup_temps(temps: &[(PathBuf, PathBuf)]) {
    for (temp, _) in temps {
        let _ = fs::remove_file(temp);
    }
}

/// Write all files through fresh temporary files and rename them into place.
/// Target files are never followed through symlinks.
fn write_init_files(project_dir: &Path, files: &[(&str, String)]) -> Result<(), InitError> {
    check_target_files(project_dir)?;
    let mut temps: Vec<(PathBuf, PathBuf)> = Vec::with_capacity(files.len());
    for (index, (name, content)) in files.iter().enumerate() {
        let (temp, mut file) = match create_temp_file(project_dir, name, index) {
            Ok(created) => created,
            Err(error) => {
                cleanup_temps(&temps);
                return Err(error);
            }
        };
        if let Err(error) = file
            .write_all(content.as_bytes())
            .and_then(|()| file.sync_all())
        {
            drop(file);
            let _ = fs::remove_file(&temp);
            cleanup_temps(&temps);
            return Err(InitError::Io(format!(
                "cannot write temporary file for {name}: {error}"
            )));
        }
        drop(file);
        temps.push((temp, project_dir.join(name)));
    }
    for (index, (temp, target)) in temps.iter().enumerate() {
        if let Err(error) = fs::rename(temp, target) {
            for (remaining, _) in &temps[index..] {
                let _ = fs::remove_file(remaining);
            }
            return Err(InitError::Io(format!(
                "cannot replace {}: {error}",
                target.display()
            )));
        }
    }
    Ok(())
}

fn serialize_init(
    root: &Path,
    args: &InitArgs,
    language: Option<&'static str>,
    input_path: &str,
) -> Result<[(&'static str, String); 3], InitError> {
    let licence = guess_licence(root);
    let config = ConfigToml {
        schema: "crabify.config/1",
        kind: args.kind.as_str(),
        path: input_path,
        language,
        build_cmd: args.build_cmd.as_deref(),
        run_cmd: args.run_cmd.as_deref(),
    };
    let authorisation = AuthorisationToml {
        schema: "crabify.authorisation/1",
        basis: args.basis.as_str(),
        statement: &args.statement,
        recorded_by: "crabify init",
        licence,
    };
    let state = StateJson {
        schema: "crabify.state/1",
        phase: "probe",
        units: BTreeMap::new(),
    };
    let config_text = toml::to_string(&config)
        .map_err(|error| InitError::Io(format!("cannot serialize config.toml: {error}")))?;
    let authorisation_text = toml::to_string(&authorisation)
        .map_err(|error| InitError::Io(format!("cannot serialize authorisation.toml: {error}")))?;
    let state_text = serde_json::to_string_pretty(&state)
        .map_err(|error| InitError::Io(format!("cannot serialize state.json: {error}")))?;
    Ok([
        ("config.toml", config_text),
        ("authorisation.toml", authorisation_text),
        ("state.json", format!("{state_text}\n")),
    ])
}

fn finish_init(root: &Path, project_dir: &Path, json: bool, quiet: bool, verbose: bool) -> Outcome {
    let stderr = if verbose && !quiet {
        format!(
            "crabify: wrote {}\n",
            INIT_FILES
                .iter()
                .map(|name| project_dir.join(name).display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    } else {
        String::new()
    };
    if json {
        let payload = serde_json::json!({
            "ok": true,
            "command": "init",
            "root": root.display().to_string(),
            "files": INIT_FILES,
        });
        let stdout = format!(
            "{}\n",
            serde_json::to_string(&payload).unwrap_or_else(|_| "{\"ok\":true}".to_owned())
        );
        Outcome {
            code: 0,
            stdout,
            stderr,
        }
    } else if quiet {
        Outcome {
            code: 0,
            stdout: String::new(),
            stderr,
        }
    } else {
        Outcome {
            code: 0,
            stdout: format!("initialized {}\n", project_dir.display()),
            stderr,
        }
    }
}

fn run_init<E: Engine + ?Sized>(cli: &Cli, args: &InitArgs, engine: &E) -> Outcome {
    let json = cli.json;
    match run_init_result(cli, args, engine) {
        Ok((root, project_dir)) => finish_init(&root, &project_dir, json, cli.quiet, cli.verbose),
        Err(error) => error.into_outcome(json),
    }
}

fn run_doctor<E: Engine + ?Sized>(cli: &Cli, engine: &E) -> Outcome {
    let json = cli.json;
    if let Err(outcome) = preflight(engine, json) {
        return outcome;
    }
    let root = match resolve_project_root(cli.project.as_deref()) {
        Ok(root) => root,
        Err(error) => return error.into_outcome(json),
    };
    let report = doctor_report(engine, &root);
    if json {
        let stdout = format!(
            "{}\n",
            serde_json::to_string(&report)
                .unwrap_or_else(|_| "{\"error\":{\"code\":\"error\"}}".to_owned())
        );
        Outcome {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    } else {
        let rea = &report["rea"];
        let node = &report["node"];
        let reachable = if rea["mcp_reachable"] == serde_json::Value::Bool(true) {
            "reachable"
        } else {
            "unreachable"
        };
        let stdout = format!(
            "crabify: rea {} (pin {}, range {}, mcp {reachable}), node {}, tools {}\n",
            rea["version"].as_str().unwrap_or("unknown"),
            rea["pin"].as_str().unwrap_or("unknown"),
            rea["range"].as_str().unwrap_or("unknown"),
            node["version"].as_str().unwrap_or("unknown"),
            report["rea_tools"].as_array().map_or(0, Vec::len),
        );
        Outcome {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    }
}

fn doctor_report<E: Engine + ?Sized>(engine: &E, root: &Path) -> serde_json::Value {
    let mcp = engine.mcp_probe();
    let rea_tools = match &mcp {
        Ok(probe) => probe.tools.clone(),
        Err(_) => Vec::new(),
    };
    let node = engine.node();
    let rea = engine.rea();
    let node_value = match node.found() {
        Some(info) => serde_json::json!({"version": info.version, "path": info.path}),
        None => serde_json::json!({"available": false}),
    };
    let rea_value = match rea.found() {
        Some(info) => serde_json::json!({
            "version": info.version,
            "pin": engine::rea_pin::REA_PIN,
            "range": format!(
                ">={},<{}",
                engine::rea_pin::REA_MIN_INCLUSIVE,
                engine::rea_pin::REA_MAX_EXCLUSIVE
            ),
            "path": info.path,
            "mcp_reachable": mcp.is_ok(),
        }),
        None => serde_json::json!({"available": false, "mcp_reachable": false}),
    };
    let harnesses = harness_markers(root);
    let rustc = match probe_process_version("rustc", &["--version"]) {
        Probe::Found((version, path)) => serde_json::json!({"version": version, "path": path}),
        Probe::NotFound => serde_json::json!({"available": false}),
    };
    let optional_tools = [
        ("c2rust", "c2rust", &["--version"][..]),
        ("cargo-fuzz", "cargo-fuzz", &["--version"][..]),
        ("miri", "cargo", &["miri", "--version"][..]),
        ("kani", "kani", &["--version"][..]),
    ]
    .into_iter()
    .map(|(name, program, arguments)| {
        let probed = match probe_process_version(program, arguments) {
            Probe::Found((version, path)) => {
                serde_json::json!({"version": version, "path": path})
            }
            Probe::NotFound => serde_json::json!({"available": false}),
        };
        (name.to_owned(), probed)
    })
    .collect::<serde_json::Map<String, serde_json::Value>>();
    let mut report = serde_json::json!({
        "rea": rea_value,
        "node": node_value,
        "rea_tools": rea_tools,
        "harnesses": harnesses,
        "rustc": rustc,
        "optional_tools": optional_tools,
    });
    if let Some(value) = language_toolchain_report(root) {
        report["language_toolchain"] = value;
    }
    report
}

fn harness_markers(root: &Path) -> Vec<String> {
    const MARKERS: [(&str, &str); 4] = [
        (".claude", "claude"),
        (".codex", "codex"),
        (".agents", "agents"),
        ("opencode.json", "opencode"),
    ];
    MARKERS
        .iter()
        .filter(|(marker, _)| root.join(marker).exists())
        .map(|(_, name)| (*name).to_owned())
        .collect()
}

fn language_toolchain_report(root: &Path) -> Option<serde_json::Value> {
    let config_path = root.join(".crabify/config.toml");
    let text = fs::read_to_string(config_path).ok()?;
    let value: serde_json::Value = toml::from_str(&text).ok()?;
    let kind = value.get("kind")?.as_str()?;
    if kind != "source" {
        return None;
    }
    let language = value.get("language")?.as_str()?;
    let binary = language_toolchain_binary(language)?;
    let found = match probe_process_version(binary, &["--version"]) {
        Probe::Found((version, path)) => {
            serde_json::json!({"binary": binary, "version": version, "path": path})
        }
        Probe::NotFound => serde_json::json!({"binary": binary, "available": false}),
    };
    Some(serde_json::json!({"language": language, "toolchain": found}))
}

fn language_toolchain_binary(language: &str) -> Option<&'static str> {
    match language {
        "c" | "cpp" => Some("cc"),
        "typescript" | "javascript" => Some("tsc"),
        "python" => Some("python3"),
        "go" => Some("go"),
        "java" => Some("javac"),
        "csharp" => Some("dotnet"),
        "ruby" => Some("ruby"),
        "shell" => Some("sh"),
        "powershell" => Some("pwsh"),
        _ => None,
    }
}

fn preflight<E: Engine + ?Sized>(engine: &E, json: bool) -> Result<(), Outcome> {
    let rea = engine.rea();
    let Some(rea_info) = rea.found() else {
        return Err(emit_error(
            3,
            "engine",
            &format!("rea not found: install with `npx rea-agents setup` (manual: {MANUAL_PATH})"),
            json,
        ));
    };
    if !engine::version_in_supported_range(&rea_info.version) {
        return Err(emit_error(
            3,
            "engine",
            &format!(
                "rea {} is outside supported range >={},<{}: install with `npx rea-agents setup`",
                rea_info.version,
                engine::rea_pin::REA_MIN_INCLUSIVE,
                engine::rea_pin::REA_MAX_EXCLUSIVE,
            ),
            json,
        ));
    }
    let node = engine.node();
    let node_ok = node
        .found()
        .is_some_and(|info: &NodeInfo| engine::check_node_version(&info.version).is_some());
    if !node_ok {
        return Err(emit_error(
            3,
            "engine",
            &format!(
                "Node 22 or newer not found: install with `npx rea-agents setup` (manual: {MANUAL_PATH})"
            ),
            json,
        ));
    }
    Ok(())
}

fn run_engine<E: Engine + ?Sized>(cli: &Cli, args: &EngineArgs, engine: &E) -> Outcome {
    let json = cli.json;
    if let Err(outcome) = preflight(engine, json) {
        return outcome;
    }
    let root = match resolve_project_root(cli.project.as_deref()) {
        Ok(root) => root,
        Err(error) => return error.into_outcome(json),
    };
    match args.action {
        EngineAction::Probe => run_engine_probe(&root, engine, json),
        EngineAction::Status => run_engine_status(&root, engine, json),
    }
}

fn engine_outcome(root: &Path, record: &serde_json::Value, json: bool) -> Outcome {
    if let Err(error) = write_engine_evidence(root, record) {
        return emit_error(3, "engine", &error, json);
    }
    if json {
        let stdout = format!(
            "{}\n",
            serde_json::to_string(record)
                .unwrap_or_else(|_| "{\"transport\":\"unknown\"}".to_owned())
        );
        Outcome {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    } else {
        let transport = record["transport"].as_str().unwrap_or("unknown");
        let version = record["rea"].as_str().unwrap_or("unknown");
        let tools = record["tools"].as_array().map_or(0, Vec::len);
        Outcome {
            code: 0,
            stdout: format!("crabify: rea {version} over {transport} with {tools} tools\n"),
            stderr: String::new(),
        }
    }
}

fn write_engine_evidence(root: &Path, record: &serde_json::Value) -> Result<(), String> {
    let evidence_dir = root.join(".crabify/evidence");
    fs::create_dir_all(&evidence_dir)
        .map_err(|error| format!("cannot create {}: {error}", evidence_dir.display()))?;
    let content = serde_json::to_string_pretty(record)
        .map_err(|error| format!("cannot serialize the engine evidence: {error}"))?;
    fs::write(evidence_dir.join("engine.json"), format!("{content}\n"))
        .map_err(|error| format!("cannot write the engine evidence: {error}"))
}

fn run_engine_probe<E: Engine + ?Sized>(root: &Path, engine: &E, json: bool) -> Outcome {
    match engine.mcp_probe() {
        Ok(probe) => {
            if !engine::version_in_supported_range(&probe.version) {
                return emit_error(
                    3,
                    "engine",
                    &format!(
                        "rea {} is outside supported range >={},<{}: install with `npx rea-agents setup`",
                        probe.version,
                        engine::rea_pin::REA_MIN_INCLUSIVE,
                        engine::rea_pin::REA_MAX_EXCLUSIVE,
                    ),
                    json,
                );
            }
            let record = serde_json::json!({
                "transport": "mcp",
                "rea": probe.version,
                "tools": probe.tools,
            });
            engine_outcome(root, &record, json)
        }
        Err(EngineError::Spawn(message)) => emit_error(
            3,
            "engine",
            &format!("rea not found: install with `npx rea-agents setup` ({message})"),
            json,
        ),
        Err(EngineError::Protocol(message)) => {
            emit_error(3, "engine", &format!("rea mcp failed: {message}"), json)
        }
    }
}

fn run_engine_status<E: Engine + ?Sized>(root: &Path, engine: &E, json: bool) -> Outcome {
    if let Ok(probe) = engine.mcp_probe() {
        if !engine::version_in_supported_range(&probe.version) {
            return emit_error(
                3,
                "engine",
                &format!(
                    "rea {} is outside supported range >={},<{}: install with `npx rea-agents setup`",
                    probe.version,
                    engine::rea_pin::REA_MIN_INCLUSIVE,
                    engine::rea_pin::REA_MAX_EXCLUSIVE,
                ),
                json,
            );
        }
        let record = serde_json::json!({
            "transport": "mcp",
            "rea": probe.version,
            "tools": probe.tools,
        });
        return engine_outcome(root, &record, json);
    }
    let rea = engine.rea();
    let Some(info) = rea.found() else {
        return emit_error(
            3,
            "engine",
            &format!("rea not found: install with `npx rea-agents setup` (manual: {MANUAL_PATH})"),
            json,
        );
    };
    let record = serde_json::json!({
        "transport": "cli",
        "rea": info.version,
        "tools": [],
    });
    engine_outcome(root, &record, json)
}

fn run_capture<E: Engine + ?Sized>(cli: &Cli, args: &CaptureArgs, engine: &E) -> Outcome {
    let json = cli.json;
    if let Err(outcome) = preflight(engine, json) {
        return outcome;
    }
    match &args.action {
        CaptureAction::Run { .. } => emit_error(
            2,
            "usage",
            "capture run is not implemented yet (ticket 05)",
            json,
        ),
    }
}

fn run_receipt<E: Engine + ?Sized>(cli: &Cli, _args: &ReceiptArgs, engine: &E) -> Outcome {
    let json = cli.json;
    if let Err(outcome) = preflight(engine, json) {
        return outcome;
    }
    emit_error(
        2,
        "usage",
        "receipt is not implemented yet (ticket 04)",
        json,
    )
}

fn run_init_result<E: Engine + ?Sized>(
    cli: &Cli,
    args: &InitArgs,
    engine: &E,
) -> Result<(PathBuf, PathBuf), InitError> {
    preflight(engine, cli.json).map_err(InitError::Engine)?;
    if args.statement.trim().is_empty() {
        return Err(InitError::Usage(
            "authorisation statement must not be empty (--statement)".to_owned(),
        ));
    }
    let language = resolve_language(args)?;
    let root = resolve_project_root(cli.project.as_deref())?;
    let (_input, display_path) = resolve_input(&root, args.kind, &args.path)?;
    let files = serialize_init(&root, args, language, &display_path)?;
    let project_dir = root.join(".crabify");
    prepare_project_dir(&project_dir, args.force)?;
    write_init_files(&project_dir, &files)?;
    Ok((root, project_dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_prints_crate_version() {
        let out = run(["--version"]);
        assert_eq!(out.code, 0);
        assert_eq!(out.stdout, format!("crabify {VERSION}\n"));
    }

    #[test]
    fn unknown_argument_is_usage_error() {
        let out = run(["--frobnicate"]);
        assert_eq!(out.code, 2);
        assert!(out.stderr.contains("unknown argument"));
    }

    #[test]
    fn wants_json_ignores_separator_and_option_values() {
        let args = |values: &[&str]| -> Vec<String> {
            values.iter().map(|value| (*value).to_owned()).collect()
        };
        assert!(wants_json(&args(&["--json", "init"])));
        assert!(wants_json(&args(&["init", "--json"])));
        assert!(!wants_json(&args(&["init", "--", "--json"])));
        assert!(!wants_json(&args(&["init", "--statement", "--json"])));
        assert!(wants_json(&args(&["init", "--statement=hi", "--json"])));
    }

    #[test]
    fn root_resolution_prefers_nearest_parent_with_crabify() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        let child = project.join("child");
        fs::create_dir_all(project.join(".crabify")).unwrap();
        fs::create_dir_all(&child).unwrap();
        let root = resolve_project_root_from(None, &child).unwrap();
        assert_eq!(root, project);
        let explicit = resolve_project_root_from(Some(&child), &child).unwrap();
        assert_eq!(explicit, child);
    }

    #[test]
    fn root_resolution_defaults_to_cwd_without_crabify() {
        let dir = tempfile::tempdir().unwrap();
        let root = resolve_project_root_from(None, dir.path()).unwrap();
        assert_eq!(root, dir.path());
    }
}
