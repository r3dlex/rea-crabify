//! `crabify`: Rust helpers and checks behind the crabify agent skills.

use clap::{Args, Parser, Subcommand, ValueEnum, error::ErrorKind};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
#[command(name = "crabify", version = VERSION, about = "Rust helpers and checks behind the crabify agent skills")]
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
    language: Option<&'a str>,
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

/// Run the CLI with `args` (without the program name).
#[must_use]
pub fn run<I, S>(args: I) -> Outcome
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
    let json = args.iter().any(|a| a == "--json");
    let mut command_line = vec!["crabify".to_owned()];
    command_line.extend(args.iter().cloned());
    if args.is_empty() {
        command_line.push("--help".to_owned());
    }
    match Cli::try_parse_from(command_line) {
        Ok(cli) => {
            let _ = (cli.quiet, cli.verbose);
            match cli.command {
                Command::Init(init) => run_init(cli.project.as_deref(), &init, cli.json),
            }
        }
        Err(error) => clap_error(&error, json),
    }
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

fn resolve_root(project: Option<&Path>, kind: Kind, path: &Path) -> Result<PathBuf, String> {
    if let Some(project) = project {
        return Ok(project.to_path_buf());
    }
    if kind == Kind::Source && path.is_dir() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir().map_err(|error| format!("cannot determine current directory: {error}"))
}

fn display_input_path(root: &Path, path: &Path) -> String {
    if root == path {
        return ".".to_owned();
    }
    if let Ok(relative) = path.strip_prefix(root) {
        if relative.as_os_str().is_empty() {
            return ".".to_owned();
        }
        return relative.to_string_lossy().replace('\\', "/");
    }
    path.to_string_lossy().replace('\\', "/")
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

fn serialize_init(
    root: &Path,
    args: &InitArgs,
    language: Option<&'static str>,
) -> Result<[(&'static str, String); 3], String> {
    let input_path = display_input_path(root, &args.path);
    let licence = guess_licence(root);
    let config = ConfigToml {
        schema: "crabify.config/1",
        kind: args.kind.as_str(),
        path: &input_path,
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
        .map_err(|error| format!("cannot serialize config.toml: {error}"))?;
    let authorisation_text = toml::to_string(&authorisation)
        .map_err(|error| format!("cannot serialize authorisation.toml: {error}"))?;
    let state_text = serde_json::to_string_pretty(&state)
        .map_err(|error| format!("cannot serialize state.json: {error}"))?;
    Ok([
        ("config.toml", config_text),
        ("authorisation.toml", authorisation_text),
        ("state.json", format!("{state_text}\n")),
    ])
}

fn finish_init(root: &Path, project_dir: &Path, json: bool) -> Outcome {
    if json {
        let payload = serde_json::json!({
            "ok": true,
            "command": "init",
            "root": root.display().to_string(),
            "files": ["config.toml", "authorisation.toml", "state.json"],
        });
        let stdout = format!(
            "{}\n",
            serde_json::to_string(&payload).unwrap_or_else(|_| "{\"ok\":true}".to_owned())
        );
        Outcome {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    } else {
        Outcome {
            code: 0,
            stdout: format!("initialized {}\n", project_dir.display()),
            stderr: String::new(),
        }
    }
}

fn resolve_language(args: &InitArgs, json: bool) -> Result<Option<&'static str>, Outcome> {
    if args.kind == Kind::Source {
        let requested = args.language.as_deref().unwrap_or("c");
        let Some(canonical) = canonical_language(requested) else {
            let message = format!(
                "unknown language `{requested}`; v0 languages: {}",
                LANGUAGES.join(", ")
            );
            return Err(emit_error(2, "usage", &message, json));
        };
        return Ok(Some(canonical));
    }
    if args.language.is_some() {
        return Err(emit_error(
            2,
            "usage",
            "--language is only valid with --kind source",
            json,
        ));
    }
    Ok(None)
}

fn run_init(project: Option<&Path>, args: &InitArgs, json: bool) -> Outcome {
    let language = match resolve_language(args, json) {
        Ok(language) => language,
        Err(outcome) => return outcome,
    };
    let root = match resolve_root(project, args.kind, &args.path) {
        Ok(root) => root,
        Err(message) => return emit_error(3, "io", &message, json),
    };
    let project_dir = root.join(".crabify");
    if project_dir.exists() && !args.force {
        let message = format!(
            "{} already exists; pass --force to overwrite",
            project_dir.display()
        );
        return emit_error(2, "usage", &message, json);
    }
    if let Err(error) = fs::create_dir_all(&project_dir) {
        let message = format!("cannot create {}: {error}", project_dir.display());
        return emit_error(3, "io", &message, json);
    }
    let files = match serialize_init(&root, args, language) {
        Ok(files) => files,
        Err(message) => return emit_error(3, "io", &message, json),
    };
    for (name, content) in files {
        let path = project_dir.join(name);
        if let Err(error) = fs::write(&path, content) {
            let message = format!("cannot write {}: {error}", path.display());
            return emit_error(3, "io", &message, json);
        }
    }
    finish_init(&root, &project_dir, json)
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
}
