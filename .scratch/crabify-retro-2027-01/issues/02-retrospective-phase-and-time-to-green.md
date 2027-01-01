# 02: Add a mandatory retrospective phase with time-to-green evidence to the Crabify pipeline

**What to build:** Add a final retrospective phase to the Crabify orchestrator skill and the spec pipeline (spec section 5): every completed per-tool migration ends with a retrospective written from that migration's own `.scratch/<migration-slug>/retrospectives/TEMPLATE.md` copy, and the phase refuses to be skipped, the same way other phases refuse to be skipped. The retrospective's concrete improvements are filed as tickets back into rea-crabify in the same PR. To make retrospectives measurable without manual run-log archaeology, per-unit receipts record per-gate durations and the wall-clock time from unit start to green, so time-to-green can be computed from receipt data.

**Blocked by:** 07 (skills and generated plugins), 08 (spec lint and approval gate)

**Status:** blocked

**Kind:** behavior

**Priority:** P0

## Why this ticket exists (rationale)

The mistral-vibe-agent effort captured retrospective lessons in a tracked retros.md with seven severity-ordered proposals, all pending the owner, and implemented none of them, because no enforced path existed from lessons to tickets. The agy effort's ticket 17 already requires that lessons return to Crabify through its own spec and ticket flow, but nothing enforces the loop. This PR's .scratch/crabify-retro-2027-01/retrospectives/README.md states the rule; this ticket makes the pipeline enforce it.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md, "What did not go well" (retros.md proposals pending, none implemented) and "Time to green" (per-head success timestamps missing from snapshots).
- r3dlex/opencode-agy-rust-agent .scratch/opencode-agy-agent-rust/issues/17-crabify-javascript-pipeline.md acceptance criteria (lessons return through Crabify's own flow).
- docs/spec/spec.md section 5 (the orchestrator skill refuses to skip phases) — the retrospective phase extends the same mechanism.
- .scratch/crabify-retro-2027-01/retrospectives/TEMPLATE.md (the template the phase requires).

## Acceptance criteria

- [ ] The orchestrator skill names a retrospective phase after validate/receipt and refuses to mark a migration complete without it.
- [ ] The phase produces a `.scratch/<migration-slug>/retrospectives/YYYY-MM-DD-<tool>.md` file from that migration's TEMPLATE.md copy and files each concrete improvement as a ticket in the same PR.
- [ ] Receipts carry per-gate durations and unit time-to-green, so a retrospective can compute timing from receipt data instead of GitHub run logs.
- [ ] The spec change rides a spec-kind PR per docs/spec/flow.md; this ticket only proposes it.
