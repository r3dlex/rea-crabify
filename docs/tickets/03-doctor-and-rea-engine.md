# 03: `crabify doctor` and the rea engine adapter

**Milestone:** M2

**What to build:** `doctor` reports toolchain and optional tools; `engine status|probe` connects to rea as an MCP client (`rmcp`, stdio, spawning `rea mcp` or `npx -y rea-agents@<pin> mcp`), falls back to the rea CLI, checks the `>=7.0.0,<8` range, and records the tool list. rea and Node 22+ are required for every input kind (spec §3.1, ADR 0004): every command except `--version` and `--help` checks both first and, if either is missing, exits 3 before any work with `rea not found: install with \`npx rea-agents setup\`` (or the matching Node 22 message). `doctor` also reports the original's language toolchain for source inputs.

**Blocked by:** 02

**Status:** in review (implementation PR; merge waits on ticket 02 and ticket 01)

**Kind:** behavior

- [ ] Red first: with a fake engine trait returning "not found", `doctor`, `init` and `capture run` each exit 3 before any work and print the install command, for `source`, `binary` and `spec` projects alike.
- [ ] Red first: with rea present but a fake Node probe reporting Node 20 (or no Node), the same commands exit 3 with the Node 22 message.
- [ ] `--version` and `--help` exit 0 with rea and Node absent.
- [ ] A fake MCP server (in-test, rmcp) answering `tools/list` with a 7.x version passes `engine probe`; 8.0.0 fails with exit 3.
- [ ] An `#[ignore]` integration test runs against real rea in a CI job that installs the pinned rea.
- [ ] The rea pin lives in exactly one file (`crates/crabify/src/engine/rea_pin.rs`).
