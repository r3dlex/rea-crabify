//! `crabify`: Rust helpers and checks behind the crabify agent skills.
//!
//! This is the v0 skeleton from the spec PR. It only knows `--version` and
//! `--help`; every other subcommand arrives through a ticket in
//! `docs/tickets/`, test first.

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

const HELP: &str =
    "crabify: rebuild working software as idiomatic Rust, and prove it still behaves the same.

Usage: crabify [--version | --help]

Subcommands (project, capture, approve, compare, fuzz, parity, ratchet,
receipt, mcp, doctor) are specified in docs/spec/ and not implemented yet.
";

/// Run the CLI with `args` (without the program name).
#[must_use]
pub fn run<I, S>(args: I) -> Outcome
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|a| a.as_ref().to_owned()).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => Outcome {
            code: 0,
            stdout: format!("crabify {VERSION}\n"),
            stderr: String::new(),
        },
        None | Some("--help" | "-h") => Outcome {
            code: 0,
            stdout: HELP.to_owned(),
            stderr: String::new(),
        },
        Some(other) => Outcome {
            code: 2,
            stdout: String::new(),
            stderr: format!("crabify: unknown argument `{other}` (try --help)\n"),
        },
    }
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
