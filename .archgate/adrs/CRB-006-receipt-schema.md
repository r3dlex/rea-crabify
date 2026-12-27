---
id: CRB-006
title: "The reviewed unit-receipt schema is closed and the generated one matches it"
domain: crabify
rules: true
files: ["docs/spec/unit-receipt.v1.schema.json", "schemas/unit-receipt.v1.json"]
---

Source: docs/adr/0008-per-unit-receipt.md

## Decision

`docs/spec/unit-receipt.v1.schema.json` has title `crabify.unit-receipt/1` and `additionalProperties: false`; once `schemas/unit-receipt.v1.json` exists (ticket 04), its `properties` keys and `required` list equal the reviewed file's.

## Compliance and Enforcement

Rule `reviewed-schema-closed`, rule `generated-matches-reviewed`.

## References

- docs/adr/0008-per-unit-receipt.md
- docs/spec/spec.md
