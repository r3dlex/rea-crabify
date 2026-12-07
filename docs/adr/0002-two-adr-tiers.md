---
Status: accepted (spec PR)
---

# Two ADR tiers, as in superman

Pocock-style "why" ADRs live in `docs/adr/NNNN-slug.md`; enforceable decisions also get an Archgate ADR in `.archgate/adrs/CRB-NNN-slug.md` with a companion `.rules.ts`. Every Archgate ADR's first body line is `Source: docs/adr/NNNN-slug.md`, checked by GEN-001. Decisions that cannot be checked mechanically stay in `docs/adr/` only and say "not enforceable" in their consequences. Both tiers are written at spec time and change only in spec PRs.

## Consequences

- Mirrors r3dlex/superman so superman can govern this repo later.
- Rule files are TypeScript because Archgate requires it; they are excluded from the published crate.
