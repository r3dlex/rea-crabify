# 13: Property tests and differential fuzzing (gates V5, V6)

**Milestone:** M6

**What to build:** generation of `proptest` properties from approved requirements with recorded seeds, and `fuzz <unit>`: a generated `cargo-fuzz`/`bolero` harness that feeds the same input to the original (subprocess, or FFI for libraries) and the candidate and reports divergences, iterations, duration and corpus digest.

**Blocked by:** 06, 09

**Status:** blocked

**Kind:** behavior

- [ ] Red first: a planted divergence in a fixture candidate is found within the test budget and minimised into a new scenario.
- [ ] Red first: without nightly/cargo-fuzz, V6 is `unarmed` with the reason and the verdict follows §8.
- [ ] Seeds and corpus digests appear in the receipt and replay deterministically.
