---
id: CRB-001
title: "crabify's tracked code is Rust; no shell, Python, JS or TS outside .archgate"
domain: crabify
rules: true
files: ["**/*"]
---

Source: docs/adr/0001-all-rust-codebase.md

## Decision

The repository tracks no `*.sh`, `*.py`, `*.js`, `*.mjs`, `*.cjs`, `*.ts` or `package.json` outside `.archgate/`, and no vendored tool tree (`third_party/`, `vendor/`, `node_modules/`).

## Compliance and Enforcement

Rule `rust-only-sources` reports each such file; rule `no-vendored-tools` reports any path under `third_party/`, `vendor/` or `node_modules/`.

## References

- docs/adr/0001-all-rust-codebase.md
- docs/spec/spec.md
