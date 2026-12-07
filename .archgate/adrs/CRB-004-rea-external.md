---
id: CRB-004
title: "rea is an external engine: never vendored, never a Node package here"
domain: crabify
rules: true
files: ["**/*"]
---

Source: docs/adr/0004-rea-default-engine.md

## Decision

No tracked path contains a rea copy (`rea/`, `rea-agents` package contents) or a Node manifest; crabify reaches rea only over MCP or its CLI.

## Compliance and Enforcement

Rule `no-rea-copy` reports any tracked path under a `rea/` directory or a `package.json`/`package-lock.json`/`pnpm-lock.yaml`. Rule `rea-required-docs` checks that spec §3.1, ADR 0004 and README say rea is a "required runtime dependency for every input kind", that cli.md says "rea and Node 22+ are required", and that none of those files or ticket 03 still say rea is required only for binaries.

## References

- docs/adr/0004-rea-default-engine.md
- docs/spec/spec.md
