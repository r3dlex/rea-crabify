//! `crabify` binary entry point. All logic lives in the library.

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let out = crabify::run(std::env::args().skip(1));
    // Ignore broken pipes: there is nothing useful to do if stdout is closed.
    let _ = std::io::stdout().write_all(out.stdout.as_bytes());
    let _ = std::io::stderr().write_all(out.stderr.as_bytes());
    ExitCode::from(u8::try_from(out.code).unwrap_or(1))
}
