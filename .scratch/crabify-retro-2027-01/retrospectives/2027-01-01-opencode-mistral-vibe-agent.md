# Retrospective: r3dlex/opencode-mistral-vibe-agent (2027-01-01)

Scope: the Mistral Vibe agent Rust conversion in `r3dlex/opencode-mistral-vibe-agent`, from governance initialization (PR #1, 2026-12-27) to the evidence snapshot of 2027-01-01 ~16:08 Europe/Berlin. Prepared for the rea-crabify retrospective PR per André's request of 2027-01-01.

Method and evidence base: GitHub PR/run snapshots taken 2027-01-01 ~16:08 Berlin (54 PRs, 149 workflow runs, failed-log samples of 7 runs), the read-only local checkout `~/Ws/opencode-mistral-vibe-agent` (effort spec `.scratch/opencode-vibe-agent-rust/spec.md`, tickets under `.scratch/opencode-vibe-agent-rust/issues/`, research notes including `research/matt-pocock-retro.md`), review comments in the PR snapshot, and `git log`. Facts are verified against those sources; root causes are marked as inference; unknowns are listed at the end.

## How much of this conversion actually used Crabify

**Based on the repository's own spec and tickets, the conversion proceeded without Crabify's conversion pipeline.** PR authorship alone proves nothing either way — 50 of the 54 PRs in the snapshot were authored by the Superman bot app and 4 (#36, #37, #52, #53) by glenn-the-frog — so the evidence is the effort's own records. The effort spec names rea-crabify as "the translation-process front" for the migration, but records that the TypeScript/JavaScript behavioural-capture stage "remains blocked by tickets 05 and 06", that a spec-branch proposal extending it (MJS, bun test, a Bun differential oracle, Windows/bun:ffi parity, proposed ADR 0018 and CRB-013) "remains unmerged and blocked", and that "no translation-front pilot implementation may start while its proposal is unmerged or unapproved". The Rust slices that did land (slice A require_identity, slice B budget reading, PRs #49, #52, #53) were implemented manually under Superman tickets with hand-written shared golden vectors, not produced by Crabify capture, per the spec's record that no translation-front pilot may start while its proposal is unmerged. No work is attributed to Crabify here without evidence; this retrospective makes no stronger claim than the spec and tickets support.

## What went well

- **Rust slices landed behind shared golden vectors** (slice A PR #49, slice B PRs #52/#53), giving both implementations one comparison baseline — the same role Crabify receipts are meant to play, done manually.
- **CI scope was deliberately bounded**: exactly Linux AMD64 and ARM64 legs required (PR #51, owner ruling 2026-12-30), hosted Windows minutes cut and the nightly Windows schedule dropped (PRs #36/#37) after the log-flush flake was understood.
- **Zero-trust review comments caught real defects before merge**: a blocking review of PR #10 flagged timing-budget increases that would hide a race (cancelSettleMs 200 to 5000) and a disposal path that could report success while leaking intervals; a review of PR #9 flagged a fabricated input limit (input == context asserted without models.dev evidence). Both were addressed through the spec flow rather than merged as-is.
- **Merge reconciliations were recorded** when waves collided (PRs #34, #38, #40, #42), and approvals named the exact head with green CI (review identity approvals on PRs #51-#54).
- **Research discipline**: `research/matt-pocock-retro.md` separates verified primary-source facts from inference about the Pocock retro skill, which is the same facts/inference/unknowns discipline this retrospective uses.

## What did not go well

- **21 of 149 CI runs failed** (~14%), early ones on identity-namespace errors (plugin/provider/settings identity checks) and later on test failures including a buffered-flush test stalling the shared event loop (~15.9 s) and JSON parse errors.
- **Recurring flaky tests needed their own tickets**: async log flush (ticket 10), load-sensitive races and late-response races (ticket 19), Windows log-flush margin (ticket 24), lower-bound cache reads recreated on a fresh history (ticket 17, PR #28 closed as superseded by #47).
- **Merge-ready refused merges despite green CI** (PR #2 comment): no approver review of the exact head and no workflow run that had tested that head — the approval flow demands exact-head evidence, which cost re-runs.
- **Documentation contracts needed repeated correction**: the provider input-limit source was corrected across a chain of PRs (#19-#26) after limits were published without primary-source evidence.
- **One PR took ~42 hours** (PR #33, structured auth recovery) and PR #17 ~16.6 h; long-lived branches needed merge reconciliations.
- **Retrospective output did not feed back**: the effort spec records that the translation front's tracked retros.md holds "seven severity-ordered, evidence-linked environment proposals, all pending André; the retro implemented none of them" — lessons were captured but had no enforced path into Crabify tickets.
- One PR (#7) remained open at snapshot time with status rewrites that conflict with main, showing tracker-state drift between branches.

## Root causes (inference, not verified fact)

1. Crabify's behavioural-capture chain (upstream tickets 05, 06) does not exist, so Rust slices were specified and implemented manually under Superman; the intended Crabify pilot is blocked on an unmerged proposal.
2. Test infrastructure was written with timing budgets that mask races under load, and flakes were fixed case-by-case instead of recording environment sensitivity at capture time.
3. Published contracts (provider limits) were asserted from secondary sources, requiring correction chains; primary-source citation at write time would have prevented the rework.
4. Retrospective lessons had no mandatory, enforced feedback path into rea-crabify tickets, so they accumulated as pending proposals.

## Time to green: method and missing data

Method: PR lifetime = mergedAt minus createdAt from the PR snapshot; CI behaviour from the run snapshot (128 success / 21 failure) and the 7 sampled failed logs. For this repo: 51 merged PRs, median ~17 min, 21 under 10 min, 10 over one hour, max ~42 h (PR #33), min 77 s. Because CI runs succeeded on many heads, a per-PR time-to-first-green could be computed from run data, but the snapshot does not include per-head first-success timestamps, so PR lifetime is used as the upper bound and noted as such. Missing data: per-job logs for all but 7 sampled runs, per-head success timestamps, and the content of the translation front's retros.md.

## Incident: shared-checkout dependency mutation (2027-01-01, addendum)

While fixing Superman PR #307 on the M3 Max, an agent ran `pnpm install` in the shared main checkout `~/Ws/superman` instead of its own worktree. The install removed most installed dependencies; they were restored by copying from another worktree with the same lockfile. No tracked files changed. Root cause (as stated in André's addendum of 16:15 Berlin): a dependency-mutating command ran in a shared checkout instead of the agent's own per-task worktree. Lessons and guards are proposed in [the Superman ticket](https://github.com/r3dlex/superman/pull/336) and in ticket 04 of this retrospective's ticket set; the same guards are built into [the template](TEMPLATE.md). A tree restored by copying can silently diverge from its lockfile, so the next install in that checkout is not trustworthy evidence.

## Concrete Crabify changes (ticket set)

Filed under `.scratch/crabify-retro-2027-01/issues/` in this PR, priority-ordered with the rib-workspace Python migration first:

1. [01-python-faithful-stage-critical-path.md](../issues/01-python-faithful-stage-critical-path.md) (P0) — land the capture/compare chain so the Python faithful stage (ticket 20) can start before the rib-workspace migration.
2. [02-retrospective-phase-and-time-to-green.md](../issues/02-retrospective-phase-and-time-to-green.md) (P0) — a mandatory retrospective phase in the pipeline, with per-gate timing evidence in receipts; directly answers the "proposals pending, none implemented" failure above.
3. [03-doctor-preflight-report.md](../issues/03-doctor-preflight-report.md) (P1) — machine-readable toolchain preflight before capture starts.
4. [04-shared-checkout-dependency-guard.md](../issues/04-shared-checkout-dependency-guard.md) (P1) — worktree-only, frozen-lockfile guidance born from the incident above.
5. [05-scenario-environment-sensitivity.md](../issues/05-scenario-environment-sensitivity.md) (P1) — record environment sensitivity in captured scenarios so faithful tests do not inherit flakes.
6. [06-accepted-residual-vocabulary.md](../issues/06-accepted-residual-vocabulary.md) (P2) — receipt/verdict vocabulary for owner-accepted residuals with reversal paths.
7. [07-ticket-status-vocabulary.md](../issues/07-ticket-status-vocabulary.md) (P2) — generated tickets emit the Superman status vocabulary from the start.

Already tracked elsewhere, linked not duplicated: agent approval via the review identity is open as rea-crabify PR #5; the Windows/bun:ffi parity proposal lives in that repo's own spec branch.

## Unknowns

- The content of the translation front's retros.md (seven proposals pending André) — referenced by the effort spec but not present in any local checkout available to this retrospective; its proposals may overlap this ticket set.
- Whether the MJS/Bun/Windows parity spec proposal has been approved since the snapshot.
- The final disposition of open PR #7 and of the helper's concurrent fixes in this repo; this retrospective did not modify, comment on, or rerun any existing PR.
