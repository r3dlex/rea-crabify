# 11: Idiomatic slices with a bounded repair loop

**Milestone:** M5

**What to build:** `crabify-idiomatic` skill (tests first, one slice at a time) and state-machine support: `status` exposes the slice, the feedback (compiler, tests, clippy, discrepancy, unsafe) and the remaining repair budget; ceilings from `config.toml` stop the loop with `blocked`.

**Blocked by:** 10

**Status:** blocked

**Kind:** behavior

- [ ] Red first: after 8 failed iterations (default) the unit becomes `blocked` with the last feedback summary; no gate is relaxed.
- [ ] Red first: a slice that raises the unsafe count is rejected before the next slice may start.
- [ ] The receipt lists the faithful and idiomatic stages with digests.
