---
Status: accepted (André, 2026-12-07)
---

# Publish one crate and binary named `crabify`; the repo stays `rea-crabify`

André chose "crabify, with repo rea-crabify". `crabify` was free on crates.io on 2026-12-07 (`rustify` and `rea` are taken by unrelated crates). v0 publishes a **single** crate, `crabify` (lib + bin), with internal modules (`receipt`, `capture`, `compare`, `fuzz`, `ratchet`, `ledger`, `engine`, `mcp`); `xtask` is `publish = false`. Splitting into `crabify-*` crates waits until a second consumer needs a sub-crate.

## Considered Options

- `rea-crabify` as crate: rejected, ties the brand to a tool crabify only calls and is hard to say.
- A multi-crate workspace from day one: rejected for v0, every path dependency would also need publishing in order on each release.

## Consequences

- Crate names are permanent; the first release claims `crabify` (no separate reservation).
- Enforced by CRB-003 (`crates/crabify/Cargo.toml` names `crabify`; only `crabify` is publishable).
