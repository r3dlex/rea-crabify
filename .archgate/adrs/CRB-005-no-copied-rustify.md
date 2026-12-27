---
id: CRB-005
title: "No rustify file or Apache-2.0-headed file is copied into crabify"
domain: crabify
rules: true
files: ["crates/**", "skills/**", "xtask/**", "plugins/**"]
---

Source: docs/adr/0006-licensing-and-attribution.md

## Decision

Files under `crates/`, `skills/`, `xtask/` and `plugins/` carry no `SPDX-License-Identifier: Apache-2.0` header and no rustify attribution header; skill directories are not named `rustify*`.

## Compliance and Enforcement

Rule `no-apache-headers`, rule `no-rustify-skills`.

## References

- docs/adr/0006-licensing-and-attribution.md
- docs/spec/spec.md
