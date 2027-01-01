# How crabify itself is built

André's rules for this repo (2026-12-07): build it with **r3dlex/superman** and
**Matt Pocock's skills** as much as possible, and keep every spec, ticket and research
note in the repo.

## Flow

1. **Research** (done): Robo's and Magus's notes in `docs/research/`.
2. **`to-spec`** → this spec PR (`spec/crabify-v0`). ADRs (`docs/adr/`) and their Archgate
   rules (`.archgate/adrs/`) are written **now**, at spec time, and reviewed and merged with
   the spec under `docs/agents/review-identity.md`. No feature code before it merges.
3. **`to-tickets`** → `docs/tickets/NN-*.md`, vertical slices, ordered, each with
   test-first acceptance criteria.
4. Per ticket, on a branch `ticket/crabify-v0-NN`:
   1. **`tdd`**: write the failing test(s) from the ticket's "Red first" items; commit them red.
   2. **`implement`**: make them green at the agreed seams; run `cargo test` for the touched
      crate while working and the full suite once at the end.
   3. **`code-review`**: review the diff against the ticket, the spec and the ADRs.
   4. Open the PR (draft first). CI must be green. André merges, or an agent acting as the
      review identity approves and merges under `docs/agents/review-identity.md`.
5. Spec changes (spec, ADRs, Archgate rules, CI, release config) go in spec-kind PRs only.

## Seams for tests

- CLI logic is a library function `crabify::run(args) -> Outcome`, tested in-process.
- One process test per command runs the real binary (`CARGO_BIN_EXE_crabify`).
- External tools (rea, c2rust, cargo-fuzz, miri, kani) sit behind traits with a fake in
  tests; real-tool tests are marked `#[ignore]` and run in a CI job where the tool is
  installed, so a missing tool is a tool error (exit 3) and never a red test.

## superman

superman's own CLI is TypeScript/Deno and its Rust provider (superman ticket 17) is not
ready, so v0 uses superman's *flow and conventions* (two ADR tiers, Archgate rules at spec
time, tests first, receipts, merges under `docs/agents/review-identity.md`) and adopts `superman init` later (open
question Q9).
