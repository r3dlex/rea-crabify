---
Status: proposed (token flow until Trusted Publishing, open question Q5)
---

# Release to crates.io from a tag, behind André's approval

`release.yml` runs on tags `v*`. It verifies the tag equals the workspace version, re-runs fmt, clippy, tests and `cargo publish --dry-run`, then publishes `crabify` with `cargo publish --locked` using the `CARGO_REGISTRY_TOKEN` repository secret, inside a `release` environment with André as required reviewer. The first publish must use a token (crates.io requires it); afterwards the plan is to switch to Trusted Publishing (`rust-lang/crates-io-auth-action`, OIDC) and revoke the token. GitHub release notes and prebuilt binaries (cargo-dist) come in ticket 18.

## Consequences

- No one, including the bot, can publish without André approving the environment run.
- Enforced by CRB-009 (token only referenced in the publish job of release.yml, which uses `environment: release`; no `--allow-dirty`; tag trigger only).
