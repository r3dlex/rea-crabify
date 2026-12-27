---
Status: accepted (spec PR)
---

# A canonical JSON receipt per converted unit

Neither rea (evidence ids), rustify (one project-wide YAML) nor superman (PR-level receipts with a closed `kind` enum) gives a per-unit record. crabify defines `crabify.unit-receipt/1` (docs/spec/unit-receipt.v1.schema.json): original identity and licence, authorisation basis, rea evidence ids and digests, approved spec hash, translation stages and tool versions, every gate with `pass/fail/n/a/unarmed`, verification counts and seeds, unsafe baseline/current, Rust digest, explicit limitations and a verdict. Receipts are canonical JSON with a detached sha256 and may chain via `previous`. Field vocabulary follows superman so `superman merge-ready` can check it later.

## Consequences

- The Rust types are the source; `schemas/unit-receipt.v1.json` is generated and must equal the reviewed schema.
- Enforced by CRB-006 (reviewed schema exists with the right title and `additionalProperties: false`; generated schema, once present, matches).
