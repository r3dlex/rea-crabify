# 02: Add a mandatory retrospective phase with time-to-green evidence to the Crabify pipeline

**What to build:** Add a final retrospective phase to the Crabify orchestrator skill and the spec pipeline (spec section 5): every completed per-tool migration ends with a retrospective written from that migration's own `.scratch/<migration-slug>/retrospectives/TEMPLATE.md` copy, and the phase refuses to be skipped, the same way other phases refuse to be skipped. For a migration in an external repository, the retrospective lives in that repository's PR, and its concrete improvements are filed as tickets in a follow-up PR against r3dlex/rea-crabify (this repo) — not in the target repository's PR. To make retrospectives measurable without manual run-log archaeology, per-unit receipts record per-gate durations and the wall-clock time from unit start to green, so time-to-green can be computed from receipt and run records (run `createdAt`/`updatedAt`/`headSha`/`headBranch`/`conclusion`), with PR lifetime reported separately as cycle time.

**Blocked by:** spec/crabify-v0-skills-ready

**Status:** blocked

**Kind:** behavior

**Priority:** P0

**Upstream v0 prerequisites (prose — the concrete list behind the activation selector):** docs/tickets/07 (skills and generated plugins), docs/tickets/08 (spec lint and approval gate), and docs/tickets/04 (receipt schema — AC3 extends receipts). Implementation sequencing waits for these. The machine-readable gate is the named activation selector in `Blocked by:` above: the ticket stays `Status: blocked` and unclaimable until the `spec/crabify-v0-skills-ready` spec-kind activation PR merges into main, and that activation PR verifies docs/tickets/04, 07 and 08 have landed. Bare cross-tracker numbers are invalid `Blocked by:` tokens (they collide with this slug's own tickets), so the concrete upstream list lives here in prose. The spec change itself rides a spec-kind PR per docs/spec/flow.md when implemented.

## Why this ticket exists (rationale)

The mistral-vibe-agent effort captured retrospective lessons in a tracked retros.md with seven severity-ordered proposals, all pending the owner, and implemented none of them, because no enforced path existed from lessons to tickets. The agy effort's ticket 17 already requires that lessons return to Crabify through its own spec and ticket flow, but nothing enforces the loop. This PR's .scratch/crabify-retro-2027-01/retrospectives/README.md states the rule; this ticket makes the pipeline enforce it.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md, "What did not go well" (retros.md proposals pending, none implemented) and "Time to green" (run records carry createdAt/updatedAt/headSha/headBranch/conclusion for all 149 runs; verified time-to-first-green median 33 s vs PR-lifetime median ~17 min — cycle time and CI time-to-green must be reported separately).
- r3dlex/opencode-agy-rust-agent .scratch/opencode-agy-agent-rust/issues/17-crabify-javascript-pipeline.md acceptance criteria (lessons return through Crabify's own flow).
- docs/spec/spec.md section 5 (the orchestrator skill refuses to skip phases) — the retrospective phase extends the same mechanism.
- .scratch/crabify-retro-2027-01/retrospectives/TEMPLATE.md (the template the phase requires, including its run-record time-to-green method).

## Acceptance criteria

- [ ] Red first: an orchestrator-skill test asserting a migration cannot be marked complete without a retrospective artifact fails today (no such phase exists) and passes once the phase lands.
- [ ] The orchestrator skill names a retrospective phase after validate/receipt and refuses to mark a migration complete without it.
- [ ] The phase produces a `.scratch/<migration-slug>/retrospectives/YYYY-MM-DD-<tool>.md` file from that migration's TEMPLATE.md copy; for external-repository migrations the improvement tickets are filed in a follow-up PR against r3dlex/rea-crabify.
- [ ] Receipts carry per-gate durations and unit time-to-green computed from run records, so a retrospective can compute timing from receipt data instead of GitHub run logs, and reports PR lifetime separately as cycle time.
- [ ] The spec change rides a spec-kind PR per docs/spec/flow.md when this behavior ticket is implemented (this ticket proposes and specifies the behavior; it does not itself amend the spec).
