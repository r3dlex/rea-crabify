---
id: CRB-010
title: "DISCLAIMER and SECURITY ship from the first commit and the README links them"
domain: crabify
rules: true
files: ["README.md", "DISCLAIMER.md", "SECURITY.md"]
---

Source: docs/adr/0015-lawful-use.md

## Decision

`DISCLAIMER.md` and `SECURITY.md` exist at the root; README.md links `DISCLAIMER.md` and credits both rea and rustify.

## Compliance and Enforcement

Rule `responsible-use-files`.

## References

- docs/adr/0015-lawful-use.md
- docs/spec/spec.md
