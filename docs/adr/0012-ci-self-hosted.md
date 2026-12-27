---
Status: accepted (dedicated repo-scoped runner approved by André on 2026-12-07, open question Q6)
---

# CI on the self-hosted box runner, hosted for forks

As in r3dlex/superman (ADR 0015 there) and personal-vault, CI prefers André's self-hosted runner on the assistant box (where `ned-box-runner-1` runs). Runners there are repo-scoped, so rea-crabify needs its own registration; jobs target the default labels `[self-hosted, Linux, X64]`. André approved this on 2026-12-07: the dedicated runner `ned-box-runner-crabify-1` is registered to `r3dlex/rea-crabify` on the box, next to `ned-box-runner-1`. Because the repo is public, pull requests from forks never run on the self-hosted runner: they fall back to `ubuntu-24.04`, and the repo setting "require approval for all outside collaborators" stays on. `ci.yml` runs fmt, clippy `-D warnings`, test, `cargo-deny`, Trivy fs scan (pinned version and checksum), gitleaks secret scan, `cargo publish --dry-run`, and the Archgate check. Actions are pinned by commit SHA; workflow permissions default to `contents: read`.

## Consequences

- Enforced by CRB-008 (actions pinned by SHA; required steps present; self-hosted only behind the same-repo condition).
