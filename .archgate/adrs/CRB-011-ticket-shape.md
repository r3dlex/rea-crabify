---
id: CRB-011
title: "Every ticket names its status, blockers and a red-first test"
domain: crabify
rules: true
files: ["docs/tickets/[0-9][0-9]-*.md"]
---

Source: docs/adr/0016-built-with-superman-and-pocock.md

## Decision

Each `docs/tickets/NN-*.md` has `**Status:**`, `**Blocked by:**`, `**Kind:**` and at least one acceptance item starting `Red first`.

## Compliance and Enforcement

Rule `ticket-fields`.

## References

- docs/adr/0016-built-with-superman-and-pocock.md
- docs/spec/spec.md
