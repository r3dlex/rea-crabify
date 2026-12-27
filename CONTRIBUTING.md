# Contributing to crabify

Thanks for your interest! crabify is early (v0 spec phase), so the most useful contributions
right now are reviews of the [spec](docs/spec/spec.md), [ADRs](docs/adr/) and
[tickets](docs/tickets/).

## Ground rules

- **All code is Rust.** No shell, Python or JS/TS helpers (ADR 0001); write a `cargo xtask`
  task instead. External tools (rea, c2rust, …) are called, never vendored.
- **Tests first.** Every change starts with a failing test that the ticket's "Red first"
  items describe, then the implementation (ADR 0016).
- **Spec before code.** Changes to the spec, ADRs, Archgate rules (`.archgate/`), CI or
  release config go in a spec-kind PR on their own.
- **No copied code or text** from rustify, rea or other projects (ADR 0006). Write your own.
- **No GPL dependencies.** `cargo deny check` must pass.
- **Lawful use.** Do not add fixtures or examples from software you may not redistribute.

## Workflow

1. Pick a ticket in `docs/tickets/` whose blockers are resolved, or open an issue first.
2. Branch `ticket/crabify-v0-NN-short-name`.
3. Commit the failing test(s), then the implementation.
4. Locally run:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo deny check
   ```
5. Open a draft PR using the template. CI must be green. The maintainer (@r3dlex) reviews and
   merges, or an agent acting as the review identity approves and merges once independent code
   review and fix loops are complete and every finding is addressed or fixed
   (`docs/agents/review-identity.md`).

## Commit style

Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `ci:`, `chore:`), one logical
change per commit.

## Licensing of contributions

By contributing you agree that your contribution is licensed under the MIT licence of this
repository (inbound = outbound).
