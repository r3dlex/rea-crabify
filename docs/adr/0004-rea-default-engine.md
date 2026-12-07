---
Status: proposed (André: "It should build on top of rea"; hard-requirement question open)
---

# rea is the recommended default evidence engine; required for binaries

crabify builds on top of morluto/rea. rea captures behaviour and evidence (process capture, authenticated evidence records); crabify's skills turn that into an approved spec, Rust and verification. crabify connects to rea as an MCP client (`rmcp`, stdio, spawning the pinned `rea mcp` / `npx -y rea-agents@<pin> mcp`) with the rea CLI as fallback, consumes evidence by id and digest, links rea evidence ids from every unit receipt, and replays rea's process captures as differential scenarios. rea is never ported, embedded or vendored. For `binary` inputs rea is **required**: without it crabify exits 3 with "rea not found: install with `npx rea-agents setup`". For `source` and `spec` inputs rea is optional and crabify's own POSIX capture is used when it is absent. Supported range `>=7.0.0, <8`, pin recorded by `crabify doctor`.

## Considered Options

- rea mandatory for all inputs: possible, kept as open question Q1 for André.
- No rea, crabify-only capture: rejected, loses rea's binary evidence, which binaries need.
- Port rea's process capture and evidence model to Rust in full: rejected (ADR 0001); crabify implements only the small offline capture it needs for source/spec inputs and borrows rea's evidence vocabulary (observation / inference / unknown).

## Consequences

- Node 22+ is a runtime prerequisite for binary inputs; the manual documents `npx rea-agents setup`.
- rea is fast-moving (7.0.0 in 8 months): the adapter maps tools discovered via `tools/list` and is tested against the pin in a CI job with rea installed.
- Enforced by CRB-004 (no `package.json`/`node_modules`/vendored rea; the engine pin lives in one file once ticket 03 lands).
