# 07: Emit the Superman status vocabulary in crabify's retrospective ticket format and template

**What to build:** Retargeted to the components that actually exist in this repo: crabify's retrospective ticket format (this effort's `.scratch/<slug>/issues/` tickets) and the retrospective template (wiki/retrospectives/TEMPLATE.md). Require that both emit only the Superman status vocabulary — blocked, ready-for-agent, resolved, post-v0 — and kind vocabulary (behavior, refactor, knowledge, regression-test), with machine-valid `Blocked by:` tokens (bare IDs within the same slug, `spec/<branch>` selectors, or `None`) and cross-tracker prerequisites documented in a labeled prose section. The upstream `to-tickets` skill in r3dlex/superman is the real ticket generator for building Crabify itself (docs/spec/flow.md); vocabulary drift there is filed through Superman's own flow, not this repo — linked here, not duplicated.

**Blocked by:** None

**Status:** resolved

**Kind:** knowledge

**Priority:** P2

**Upstream v0 prerequisites (prose — outside this slug's blocker grammar):** none in this repo; the upstream generator (r3dlex/superman `to-tickets` skill) is out of scope and linked, not duplicated. This slug's `Blocked by:` grammar cannot express cross-repo prerequisites (activation selectors match merged PRs in this repository's forge), so the upstream generator is recorded here in prose and linked, not duplicated.

## Why this ticket exists (rationale)

Both conversions needed dedicated normalization PRs after ticket statuses drifted from the allowed vocabulary: agy PR #37 normalized 14 ticket statuses, and the vibe repo normalized blocked ticket Status lines in PR #44. This PR's own first draft also used invalid, self-referential `Blocked by:` tokens (caught in independent review) — the drift class is real in both directions. Documentation and template guidance in this repo can pin the vocabulary for everything crabify's retrospective flow produces.

## Evidence

- r3dlex/opencode-agy-rust-agent PR #37 (normalize 14 ticket statuses to the allowed vocabulary, open at snapshot time).
- r3dlex/opencode-mistral-vibe-agent PR #44 (normalize blocked ticket Status lines to the claimable bare value, merged 2026-12-30).
- r3dlex/superman docs/agents/issue-tracker.md (Status is blocked, ready-for-agent, resolved or post-v0, no other value; Kind is behavior, refactor, knowledge or regression-test) and src/gates/traceability.ts (the machine grammar for `Blocked by:` tokens and status/blocker agreement).
- wiki/retrospectives/2027-01-01-opencode-agy-rust-agent.md, "What did not go well" (status vocabulary drift).

## Acceptance criteria

- [x] The retrospective template (`wiki/retrospectives/TEMPLATE.md` section 8) requires machine-valid `Blocked by:` tokens and the vocabulary-valid Status/Kind lines, with cross-tracker prerequisites in a labeled prose section.
- [x] This effort's tickets 01-07 use only vocabulary-valid Status/Kind lines and machine-valid `Blocked by:` tokens (verified in this PR's revision).
- [x] A generated or hand-written retrospective ticket that would need a non-vocabulary status or an invalid blocker token is refused by the template's checklist with the reason named.
- [x] The upstream `to-tickets` skill vocabulary fix is linked as an r3dlex/superman follow-up through Superman's own flow, not implemented here.

Resolution (the spec PR that added this directory): AC1 and AC3 are satisfied by `wiki/retrospectives/TEMPLATE.md` section 8 in that same spec PR — the explicit Status/Kind vocabulary list and the refusal checklist item were added there, because a `ticket/crabify-retro-2027-01-07` PR may not edit other `.scratch/` files under G8. AC2 is satisfied by that revision: tickets 01-06 carry `Status: blocked` with named `spec/<branch>` activation selectors and this ticket is `resolved`. AC4 is the reference in `wiki/retrospectives/README.md`; the upstream r3dlex/superman `to-tickets` vocabulary follow-up is tracked through Superman's own flow, not implemented here.
