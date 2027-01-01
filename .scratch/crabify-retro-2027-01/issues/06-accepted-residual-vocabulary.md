# 06: Add an owner-accepted-residual vocabulary to receipts and the verdict policy

**What to build:** Extend the receipt schema work (docs/tickets/04) and verdict policy so a gate result can be recorded as an accepted residual: the finding, its blast-radius evidence, the owner ruling with date, and the reversal path (what upstream fix or local change would clear it). Today conversions invent ad-hoc formats for this (known-red records, accepted-residual spec sections); the vocabulary should be first-class so a residual is machine-readable, reviewable and never confusable with a pass.

**Blocked by:** spec/crabify-v0-receipt-ready

**Status:** blocked

**Kind:** behavior

**Priority:** P2

**Upstream v0 prerequisites (prose — the concrete list behind the activation selector):** docs/tickets/04 (receipt schema and verdict policy — open PR #7). The machine-readable gate is the named activation selector in `Blocked by:` above: the ticket stays `Status: blocked` and unclaimable until the `spec/crabify-v0-receipt-ready` spec-kind activation PR merges into main, verifying that docs/tickets/04 has landed. Bare cross-tracker numbers are invalid `Blocked by:` tokens, so the concrete upstream list lives here in prose.

## Why this ticket exists (rationale)

The agy conversion carried a 22-HIGH Trivy residual (tar 7.5.23 in dormant transitive maintainer tooling, in `pnpm-lock.yaml`) for days, recorded through spec sections, known-red PRs and owner rulings because no receipt vocabulary existed for it. ADR 0005 already defines unarmed-with-reason for missing tools; the accepted residual is the adjacent case — a real finding a human accepted — and deserves the same honesty: recorded, never suppressed, never a pass.

## Evidence

- r3dlex/opencode-agy-rust-agent effort spec wave records: ticket 02 residual accepted 2026-12-28 (22 HIGH + 5 moderate, blast-radius proof, reversal path) and the G11 accepted residual in the ticket 11 adoption decisions; PRs #32 and #34 (known-red records and delegation declarations, open at snapshot time).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, "What did not go well" (gate red throughout with the accepted residual recurring in every run).
- docs/adr/0005-optional-external-tools.md (unarmed-with-reason, never pass) as the adjacent existing vocabulary.
- André's settled decision 2027-01-01 13:11 Berlin (Superman ticket 178: Trivy scans Cargo.lock only) — settled for r3dlex/rea-crabify; treated as settled, this ticket does not reopen it.

## Acceptance criteria

- [ ] Red first: a verdict-policy test asserting an accepted residual never counts as pass fails today (no such vocabulary exists) and passes once the schema and policy land.
- [ ] The receipt schema has an accepted-residual field naming the finding, evidence, owner ruling date and reversal path; a residual never counts as pass in the verdict policy.
- [ ] Suppression files remain forbidden (SUP-007 pattern); the vocabulary records instead of hiding.
- [ ] A conversion can carry a residual from capture to receipt without inventing a repo-local format.
- [ ] The schema change rides the docs/tickets/04 schema generation so docs/spec/unit-receipt.v1.schema.json and the generated schema stay in sync per CRB-006.
