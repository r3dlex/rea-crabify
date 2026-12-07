# 03: `crabify doctor` and the rea engine adapter

**Milestone:** M2

**What to build:** `doctor` reports toolchain and optional tools; `engine status|probe` connects to rea as an MCP client (`rmcp`, stdio, spawning `rea mcp` or `npx -y rea-agents@<pin> mcp`), falls back to the rea CLI, checks the `>=7.0.0,<8` range, and records the tool list. Binary inputs without rea fail with exit 3 and the message `rea not found: install with \`npx rea-agents setup\``.

**Blocked by:** 02

**Status:** blocked

**Kind:** behavior

- [ ] Red first: with a fake engine trait returning "not found", `doctor` on a `binary` project exits 3 and prints the install command.
- [ ] Red first: same fake on a `source` project exits 0 and reports rea as `recommended, missing`.
- [ ] A fake MCP server (in-test, rmcp) answering `tools/list` with a 7.x version passes `engine probe`; 8.0.0 fails with exit 3.
- [ ] An `#[ignore]` integration test runs against real rea in a CI job that installs the pinned rea.
- [ ] The rea pin lives in exactly one file (`crates/crabify/src/engine/rea_pin.rs`).
