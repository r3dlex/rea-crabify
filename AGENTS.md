# Instructions for coding agents working on crabify

- Read `docs/spec/spec.md`, `docs/spec/flow.md` and the ADRs before changing anything.
- Work one ticket at a time from `docs/tickets/`. Tests first: commit the "Red first" test, see it fail, then implement.
- All code is Rust (ADR 0001). Do not add shell, Python or JS/TS files; use `cargo xtask`.
- Never copy code or text from rustify, rea or other projects (ADR 0006).
- Never edit `plugins/` by hand; run `cargo xtask plugins` (ADR 0007).
- Spec, ADRs, `.archgate/`, `.github/` and `deny.toml` change only in spec PRs.
- Before pushing: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`.
- Never push to `main`, never force-push, never approve or merge. Only the maintainer merges.
