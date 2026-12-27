---
Status: accepted (rea required for every input kind; decision relayed through another agent on 2026-12-07, to be confirmed by André in the spec PR review)
---

# rea is a required runtime dependency for every input kind

crabify builds on top of morluto/rea. rea captures behaviour and evidence (process capture, authenticated evidence records); crabify's skills turn that into an approved spec, Rust and verification. crabify connects to rea as an MCP client (`rmcp`, stdio, spawning the pinned `rea mcp` / `npx -y rea-agents@<pin> mcp`) with the rea CLI as fallback, consumes evidence by id and digest, links rea evidence ids from every unit receipt, and replays rea's process captures as differential scenarios. rea is never ported, embedded or vendored, and crabify's own code stays 100% Rust (ADR 0001).

**rea is required at runtime for every input kind** (`source`, `binary`, `spec`). Every `crabify` command except `--version` and `--help` first checks that rea (in the supported range) and Node 22+ are present. If either is missing, crabify exits 3 before doing any work, with the message `rea not found: install with \`npx rea-agents setup\`` (or the matching Node 22 message) and a link to the manual. Supported range `>=7.0.0, <8`, pin recorded by `crabify doctor`.

## Considered Options

- rea recommended, required for `binary` inputs only: the earlier draft; replaced by the relayed decision of 2026-12-07 that rea is required for every input kind (open question Q1). André confirms it in the spec PR review.
- No rea, crabify-only capture: rejected, loses rea's evidence, and contradicts building on top of rea.
- Port rea's process capture and evidence model to Rust in full: rejected (ADR 0001). crabify keeps a small POSIX capture of its own for scenario replay, but it does not replace rea and does not lift the requirement.
- Bundle rea or Node: rejected; rea is called over MCP or its CLI (CRB-004).

## Consequences

- Node 22+ and rea are runtime prerequisites for all users; the README and manual document `npx rea-agents setup`.
- `--version` and `--help` keep working without rea so users can identify the binary and read the install hint.
- rea is fast-moving (7.0.0 in 8 months): the adapter maps tools discovered via `tools/list` and is tested against the pin in a CI job with rea installed.
- Enforced by CRB-004 (no `package.json`/`node_modules`/vendored rea; the engine pin lives in one file once ticket 03 lands).
