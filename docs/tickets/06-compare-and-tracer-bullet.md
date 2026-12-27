# 06: Differential replay (`compare`) and the end-to-end tracer bullet

**Milestone:** M2

**What to build:** `compare <unit>` replays every scenario against the candidate and emits gate V4 with a readable diff (`similar`), honouring only declared normalisers. Tracer bullet: `examples/toy-wc/` (a ~100-line C program written for this repo, MIT) with a hand-written Rust port goes through init → capture → compare → receipt build/verify.

**Blocked by:** 05

**Status:** blocked

**Kind:** behavior

- [ ] Red first: a candidate that differs in one stdout byte fails V4 and the diff names the scenario and line.
- [ ] Red first: an undeclared timestamp difference fails; the same with a declared normaliser passes.
- [ ] The tracer bullet produces a receipt that validates, lists V4 pass and every not-yet-implemented gate as `unarmed` with a reason, and verdict `fail` (honest: required gates unarmed).
- [ ] The tracer bullet runs in CI.
