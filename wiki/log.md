# Wiki Update Log

Record newest-first `YYYY-MM-DD` headings with one PR-number-keyed entry per PR before review.
## Jan 01 2027

* [#8](https://github.com/r3dlex/rea-crabify/pull/8): implements ticket 03 — the rea preflight (exit 3 with the install hint before any work on every command except `--version`/`--help`), `doctor [--json]` (rea with pin and range, Node 22+, MCP reachability and rea tools, harness registrations, rustc, the source project's language toolchain, and the optional c2rust/cargo-fuzz/miri/kani probes), `engine status|probe` over MCP with CLI fallback and `.crabify/evidence/engine.json`, and the rea pin isolated in `crates/crabify/src/engine/rea_pin.rs`. Stacked on #6; built on the recovered red tests from the stalled sweep.
