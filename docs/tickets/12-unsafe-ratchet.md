# 12: Unsafe ratchet (gate V7)

**Milestone:** M5

**What to build:** `ratchet <unit>`: a `syn`-based count of unsafe blocks, unsafe fns, unsafe impls and extern blocks, compared to the previous receipt; idiomatic target 0 outside the declared FFI module; optional cross-check with `cargo-geiger` when installed.

**Blocked by:** 04

**Status:** blocked

**Kind:** behavior

- [ ] Red first: fixture crates with known counts (0, 3, 3 + one new block) give pass, pass, fail.
- [ ] Red first: unsafe inside the declared FFI module is counted separately and does not fail the idiomatic target.
- [ ] Macro-generated unsafe is reported as a limitation, not silently skipped.
