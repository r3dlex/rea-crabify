---
id: CRB-002
title: "No GPL-family licence is allowed in dependencies"
domain: crabify
rules: true
files: ["deny.toml", "**/Cargo.toml"]
---

Source: docs/adr/0006-licensing-and-attribution.md

## Decision

`deny.toml` allows only permissive licences and lists no GPL, LGPL or AGPL identifier; no `Cargo.toml` depends on `unicorn-engine`.

## Compliance and Enforcement

Rule `deny-allowlist-permissive` reads deny.toml's `allow` list; rule `no-unicorn` scans every Cargo.toml.

## References

- docs/adr/0006-licensing-and-attribution.md
- docs/spec/spec.md
