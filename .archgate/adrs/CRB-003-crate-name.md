---
id: CRB-003
title: "The only published crate is crabify, licensed MIT"
domain: crabify
rules: true
files: ["Cargo.toml", "crates/*/Cargo.toml", "xtask/Cargo.toml"]
---

Source: docs/adr/0003-crate-name-crabify.md

## Decision

`crates/crabify/Cargo.toml` declares `name = "crabify"`; the workspace licence is `MIT`; `xtask` and any other member set `publish = false`.

## Compliance and Enforcement

Rule `crabify-name`, rule `workspace-mit`, rule `others-unpublished`.

## References

- docs/adr/0003-crate-name-crabify.md
- docs/spec/spec.md
