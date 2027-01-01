# 07: Emit the Superman status vocabulary from generated tickets from the start

**What to build:** When Crabify's to-tickets flow (tickets 08/09 area) generates tickets for a migration, emit only the Superman status vocabulary — blocked, ready-for-agent, resolved, post-v0 — and the kind vocabulary (behavior, refactor, knowledge, regression-test) with the Blocked by line computing the status, so adopting repositories never need a normalization PR.

**Blocked by:** 08 (spec lint and approval gate), 09 (ledger and plan)

**Status:** blocked

**Kind:** knowledge

**Priority:** P2

## Why this ticket exists (rationale)

Both conversions needed dedicated normalization PRs after ticket statuses drifted from the allowed vocabulary: agy PR #37 normalized 14 ticket statuses, and the vibe repo normalized blocked ticket Status lines in PR #44. The drift cost review cycles in both repos; generating the vocabulary correctly from the start removes the class of error.

## Evidence

- r3dlex/opencode-agy-rust-agent PR #37 (normalize 14 ticket statuses to the allowed vocabulary, open at snapshot time).
- r3dlex/opencode-mistral-vibe-agent PR #44 (normalize blocked ticket Status lines to the claimable bare value, merged 2026-12-30).
- ~/Ws/superman docs/agents/issue-tracker.md (Status is blocked, ready-for-agent, resolved or post-v0, no other value; Kind is behavior, refactor, knowledge or regression-test).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, "What did not go well" (status vocabulary drift).

## Acceptance criteria

- [ ] Generated ticket files carry only vocabulary-valid Status and Kind lines, with Blocked by computing the status per the issue-tracker rules.
- [ ] A generated ticket that would need a non-vocabulary status fails generation with the reason, instead of emitting drift.
- [ ] The generator's own tests pin the vocabulary so a future edit cannot reintroduce drift silently.
