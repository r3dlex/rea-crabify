//! Repository automation, run as `cargo xtask <task>`.
//!
//! v0 skeleton. Ticket 07 implements `plugins`, which generates every
//! harness manifest under `plugins/` from `skills/` and `plugins.toml`, and
//! `plugins --check`, which CI runs to fail on drift.

use std::process::ExitCode;

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    let message = if task.as_deref() == Some("plugins") {
        "xtask plugins: not implemented yet (ticket 07)"
    } else {
        "usage: cargo xtask plugins [--check]"
    };
    eprintln!("{message}");
    ExitCode::from(2)
}
