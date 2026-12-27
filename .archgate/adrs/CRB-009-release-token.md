---
id: CRB-009
title: "CARGO_REGISTRY_TOKEN is used only by the approved release job"
domain: crabify
rules: true
files: [".github/workflows/*.yml"]
---

Source: docs/adr/0013-release-crates-io.md

## Decision

Only release.yml references `secrets.CARGO_REGISTRY_TOKEN`; it triggers on `v*` tags only, its publish job uses `environment: release`, and no workflow passes `--allow-dirty`.

## Compliance and Enforcement

Rules `token-only-in-release`, `release-shape`, `no-allow-dirty`.

## References

- docs/adr/0013-release-crates-io.md
- docs/spec/spec.md
