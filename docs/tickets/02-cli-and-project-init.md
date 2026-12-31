# 02: CLI frame and `crabify init`

**Milestone:** M2

**What to build:** `clap`-based CLI with global `-C`, `--json`, exit-code contract (cli.md), and `crabify init` writing `.crabify/config.toml`, `authorisation.toml` and `state.json` for a source, binary or spec input.

**Blocked by:** 01

**Status:** in review (implementation PR; merge waits on ticket 01)

**Kind:** behavior

- [x] Red first: in-process tests for `init --kind source <dir> --run CMD --basis own-code --statement S` asserting the three files and their contents (golden TOML/JSON via `insta`).
- [x] Red first: `init` without `--basis` fails with exit 2 and names the flag (lawful-use, ADR 0015).
- [x] `init` refuses to overwrite an existing `.crabify/` (exit 2) unless `--force`.
- [x] Unknown command exits 2; `--json` errors are JSON on stdout.
- [x] No new dependency outside the cargo-deny allowlist.
