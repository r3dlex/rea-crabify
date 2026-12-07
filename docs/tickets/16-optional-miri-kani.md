# 16: Optional miri and kani gates (V10, V11)

**Milestone:** M6

**What to build:** adapters that run `cargo miri test` and `cargo kani` for functions marked in the design, record results, and are `unarmed` with a reason when the tools are missing.

**Blocked by:** 14

**Status:** blocked

**Kind:** behavior

- [ ] Red first: with fakes, a miri UB report sets V10 `fail`; a missing tool sets `unarmed` and the verdict still passes (optional gate).
- [ ] `#[ignore]` integration tests run with real miri/kani in a CI job that has them.
