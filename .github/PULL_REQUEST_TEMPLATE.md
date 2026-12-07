## What and why

<!-- Ticket: docs/tickets/NN-....md, or spec PR -->

## Kind

- [ ] spec (spec, ADRs, `.archgate/`, CI, release, deny.toml)
- [ ] behavior (ticket)
- [ ] docs / chore

## Tests first

- [ ] The first commit adds the failing "Red first" test(s); later commits make them pass.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check` pass locally.

## Checklist

- [ ] All new code is Rust; no copied third-party code or text (ADR 0001, 0006).
- [ ] No new dependency outside the cargo-deny allowlist.
- [ ] Docs / manual updated where behaviour changed.
- [ ] Receipts or gates: nothing reports `pass` without running the check.
