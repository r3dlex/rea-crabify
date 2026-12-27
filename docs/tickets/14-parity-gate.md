# 14: Parity and traceability (gate V8) and licence gate (V9)

**Milestone:** M6

**What to build:** `parity [<unit>]` checks every approved REQ maps to ≥1 passing test and ≥1 implementation item (via `syn` item paths in the ledger); V9 checks the recorded input licence and that a GPL-family input yields a matching output crate licence.

**Blocked by:** 09, 13

**Status:** blocked

**Kind:** behavior

- [ ] Red first: a REQ whose test is ignored or failing fails V8.
- [ ] Red first: a GPL-2.0 input with an MIT output crate fails V9 with a clear message.
- [ ] `crabify-validate` skill runs V1–V11 and builds the receipt.
