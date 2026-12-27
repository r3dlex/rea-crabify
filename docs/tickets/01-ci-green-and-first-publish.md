# 01: CI green on the runner and `crabify` on crates.io

**Milestone:** M1

**What to build:** The skeleton from the spec PR passes `ci.yml` on the self-hosted runner, and tag `v0.0.1` publishes `crabify` so `cargo install crabify` prints the version. No product behaviour beyond `--version`/`--help`.

**Blocked by:** spec PR merged; repo `r3dlex/rea-crabify` exists; runner registered (Q6, resolved: `ned-box-runner-crabify-1`); `CARGO_REGISTRY_TOKEN` secret; `release` environment with André as reviewer

**Status:** ready once unblocked

**Kind:** infra

- [ ] Red first: a process test asserts `crabify --version` prints `crabify <CARGO_PKG_VERSION>` and exits 0 (already in the skeleton; it must run in CI and fail if the version line changes).
- [ ] `ci.yml` passes on a same-repo PR on `[self-hosted, Linux, X64]`, and a fork PR runs on `ubuntu-24.04`.
- [ ] fmt, clippy `-D warnings`, test, cargo-deny, Trivy, gitleaks, `cargo publish --dry-run`, Archgate all pass.
- [ ] `release.yml` on `v0.0.1` waits for André's environment approval, then publishes; `cargo install crabify --locked` on a clean machine prints `crabify 0.0.1`.
- [ ] README on crates.io renders and links the repo.
