# 04: Unit receipt types, canonical JSON and verdict policy

**Milestone:** M2

**What to build:** Rust types for `crabify.unit-receipt/1`, `schemas/unit-receipt.v1.json` generated with `schemars`, canonical JSON serialisation (sorted keys, no whitespace) with detached sha256, `receipt verify`, and the verdict policy of spec §8.

**Blocked by:** 02

**Status:** in review (implementation PR; merge waits on ticket 02)

**Kind:** behavior

- [x] Red first: a golden receipt fixture round-trips byte-identically through canonical serialisation and its sha256 matches the fixture's `.sha256`.
- [x] Red first: verdict tests: any `fail` → fail; a required gate `unarmed` → fail with exit 4; only optional gates unarmed → pass.
- [x] The generated schema's top-level properties and required list equal `docs/spec/unit-receipt.v1.schema.json` (CRB-006 goes active).
- [x] `receipt verify` detects a one-byte change in a receipt or a referenced digest.
- [x] `unarmed` without `reason` is rejected by the schema and by the types.
