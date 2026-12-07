---
Status: accepted (spec PR)
---

# Two translation stages: faithful first, then idiomatic slices

Following rustify issue #2, C2SaferRust and c2rust's own advice, each unit is first translated faithfully (`c2rust transpile` for C when available, else agent-written line-faithful Rust), verified by differential replay, and then refactored into idiomatic Rust one slice at a time under the same tests, with a bounded repair loop (default 8 iterations per slice) that fails closed. The unsafe count of the faithful stage is the ratchet baseline.

## Considered Options

- Direct idiomatic rewrite: rejected for source inputs, it mixes translation and redesign and makes failures hard to localise. Spec inputs have no faithful stage.

## Consequences

- Receipts list both stages with their digests.
- Not enforceable by Archgate; enforced by the orchestrator state machine (tickets 10–12).
