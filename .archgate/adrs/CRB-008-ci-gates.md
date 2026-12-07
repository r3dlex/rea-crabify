---
id: CRB-008
title: "CI pins actions, runs every required check, and keeps forks off the self-hosted runner"
domain: crabify
rules: true
files: [".github/workflows/*.yml"]
---

Source: docs/adr/0012-ci-self-hosted.md

## Decision

Every `uses:` is pinned to a 40-hex commit SHA; ci.yml runs fmt, clippy with `-D warnings`, test, cargo-deny, Trivy, gitleaks and `cargo publish --dry-run`; every `self-hosted` selection in ci.yml is guarded by the same-repository condition.

## Compliance and Enforcement

Rules `pinned-actions`, `required-steps`, `forks-hosted`.

## References

- docs/adr/0012-ci-self-hosted.md
- docs/spec/spec.md
