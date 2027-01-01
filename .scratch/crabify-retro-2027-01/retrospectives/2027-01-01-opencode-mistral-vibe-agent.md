# Retrospective: r3dlex/opencode-mistral-vibe-agent (2027-01-01)

Scope: the Mistral Vibe agent Rust conversion in `r3dlex/opencode-mistral-vibe-agent`, from governance initialization (PR #1, 2026-12-27) to the evidence snapshot of 2027-01-01 ~16:08 Europe/Berlin. Prepared for the rea-crabify retrospective PR per André's request of 2027-01-01.

Method and evidence base: GitHub PR/run snapshots taken 2027-01-01 ~16:08 Europe/Berlin (54 PRs, 149 workflow runs, failed-log samples of 7 runs), the read-only local checkout of `r3dlex/opencode-mistral-vibe-agent` (effort spec `.scratch/opencode-vibe-agent-rust/spec.md`, tickets under `.scratch/opencode-vibe-agent-rust/issues/`, research notes including `.scratch/opencode-vibe-agent-rust/research/matt-pocock-retro.md`), review comments in the PR snapshot, and `git log`. Facts are verified against those sources; root causes are marked as inference; unknowns are listed at the end.

## How much of this conversion actually used Crabify

**Based on the repository's own spec and tickets, the conversion proceeded without Crabify's conversion pipeline.** PR authorship alone proves nothing either way — 50 of the 54 PRs in the snapshot were authored by the Superman bot app and 4 (#36, #37, #52, #53) by glenn-the-frog — so the evidence is the effort's own records. The effort spec names rea-crabify as "the translation-process front" for the migration, but records that the TypeScript/JavaScript behavioural-capture stage "remains blocked by tickets 05 and 06", that a spec-branch proposal extending it (MJS, bun test, a Bun differential oracle, Windows/bun:ffi parity, proposed ADR 0018 and CRB-013) "remains unmerged and blocked", and that "no translation-front pilot implementation may start while its proposal is unmerged or unapproved". The Rust slices that did land (slice A require_identity, slice B budget reading, PRs #49, #52, #53; the pure UTF-16 redaction core PR #31; the Rust CI gate PR #41) were implemented manually under Superman tickets with hand-written shared golden vectors, not produced by Crabify capture, per the spec's record that no translation-front pilot may start while its proposal is unmerged. No work is attributed to Crabify here without evidence; this retrospective makes no stronger claim than the spec and tickets support.

## What went well

- **Rust slices landed behind shared golden vectors** (slice A PR #49, slice B PRs #52/#53, redaction core PR #31), giving both implementations one comparison baseline — the same role Crabify receipts are meant to play, done manually.
- **CI scope was deliberately bounded**: exactly Linux AMD64 and ARM64 legs required (PR #51, owner ruling 2026-12-30), hosted Windows minutes cut and the nightly Windows schedule dropped (PRs #36/#37) after the log-flush flake was understood; the Rust core gained a path-filtered fmt/clippy/test gate on both hosted legs (PR #41).
- **Zero-trust review comments caught real defects before merge**: a blocking review of PR #10 flagged timing-budget increases that would hide a race (cancelSettleMs 200 to 5000) and a disposal path that could report success while leaking intervals; a review of PR #9 flagged a fabricated input limit (input == context asserted without models.dev evidence). Both were addressed through the spec flow rather than merged as-is.
- **Merge reconciliations were recorded** when waves collided (PRs #34, #38, #40, #42), and approvals named the exact head with green CI (review identity approvals on PRs #51-#54).
- **Research discipline**: `.scratch/opencode-vibe-agent-rust/research/matt-pocock-retro.md` separates verified primary-source facts from inference about the Pocock retro skill, which is the same facts/inference/unknowns discipline this retrospective uses.

## What did not go well

- **21 of 149 CI runs failed** (~14%): 11 pull_request runs and 10 post-merge `push` runs on `main` (verified from the run snapshot). Early failures were identity-namespace errors (plugin/provider/settings identity checks); later ones included a buffered-flush test stalling the shared event loop (~15.9 s) and JSON parse errors. Verified: zero failed runs after 2026-12-29T16:14Z — CI went 100% green once PR #36 fixed the Windows log-flush flake.
- **Recurring flaky tests needed their own tickets**: async log flush (ticket 10), load-sensitive races and late-response races (ticket 19), Windows log-flush margin (ticket 24).
- **Commit-trailer/history policy cost a recreation**: PR #28 (ticket 17, occupancy hardening — not a flaky test) was closed as superseded by PR #47, which recreated its content byte-identical on a fresh trailer-complete history per André's 2026-12-30 22:24 IST ruling. Closed PR #1 was likewise superseded by PR #2 because ARC-001 identity enforcement could not land on the governance PR before the held `src/` changes.
- **Merge-ready refused a merge despite green CI** (PR #2 comment): both `CI` legs had passed on head `6d1da1c3`, but `superman merge-ready 2` refused because no `.github/workflows/superman.yml` run had tested that head — the Superman workflow was still inactive (`superman.yml.draft`) — alongside missing `.superman/ci/{bootstrap,tool-assets,execution-profiles}.json` manifests and no approver review of the exact head. Structural contrast: that inactive `superman.yml` is the main reason this repo's `CI` workflow was 128/149 green while AGY's `superman` workflow was 0/85 green.
- **Documentation contracts needed repeated correction**: the provider input-limit source was corrected across a chain of PRs (#19-#26) after limits were published without primary-source evidence; PR #22 forward-corrected PR #6's fabricated `limit.input`. No git-revert commits occurred in the conversion window (verified: `git log --grep='^Revert'` returns none) — corrections were forward fixes.
- **One PR took ~42 hours** (PR #33, structured auth recovery) and PR #17 ~16.6 h; long-lived branches needed merge reconciliations. Per the time-to-green analysis below, PR #33's lifetime was post-green review/merge wait, not CI delay.
- **Retrospective output did not feed back**: the effort spec records that the translation front's tracked retros.md holds "seven severity-ordered, evidence-linked environment proposals, all pending André; the retro implemented none of them" — lessons were captured but had no enforced path into Crabify tickets.
- One PR (#7) remained open at snapshot time with status rewrites that conflict with main, showing tracker-state drift between branches.

## Root causes (inference, not verified fact)

1. Crabify's behavioural-capture chain (upstream tickets 05, 06) does not exist, so Rust slices were specified and implemented manually under Superman; the intended Crabify pilot is blocked on an unmerged proposal.
2. Test infrastructure was written with timing budgets that mask races under load, and flakes were fixed case-by-case instead of recording environment sensitivity at capture time.
3. Published contracts (provider limits) were asserted from secondary sources, requiring correction chains; primary-source citation at write time would have prevented the rework.
4. Retrospective lessons had no mandatory, enforced feedback path into rea-crabify tickets, so they accumulated as pending proposals.

## Time to green: method and missing data

Method: the run snapshot contains `createdAt`, `updatedAt`, `headSha`, `headBranch`, `event` and `conclusion` for all 149 runs, so time-to-green is computable from run records — an earlier draft of this retrospective wrongly claimed per-head success timestamps were missing. Runs are matched to PRs by `headBranch` + `event=pull_request` within the window [PR createdAt, mergedAt/closedAt], which disambiguates the 5 reused branch names (`ticket/opencode-vibe-agent-rust-{01,07,17,18,21}`). **Time to first green** = first successful run's `updatedAt` minus PR `createdAt`; **time to final head green** = last successful run's `updatedAt` minus PR `createdAt`; PR lifetime (`mergedAt - createdAt`) is reported separately as cycle time, because post-green review/merge wait is not CI delay. Verified figures (recomputed from the snapshot, n=51 merged PRs): time to first green min **14 s**, median **33 s** (30 `spec/*` PRs: median 20 s; 21 code PRs: median **5.3 min**), max **68.3 min** (PR #33); time to final head green median **5.5 min** (327 s), max **17.7 h** (PR #53, overnight push). Four merged PRs failed CI before their first green (#10, #14, #17, #33) plus closed #28; closed PR #1 never went green. PR #33's 42.0 h lifetime decomposes into ~68 min to first green, ~89 min to final head green, then ~40.5 h of post-green review/merge wait. Missing data: per-job logs beyond the 7 sampled runs and job-level (not run-level) durations.

## Incident: shared-checkout dependency mutation (2027-01-01, addendum)

While fixing Superman PR #307, an agent ran `pnpm install` in a shared main checkout of `r3dlex/superman` instead of its own worktree. The install removed most installed dependencies; they were restored by copying from another worktree with the same lockfile. No tracked files changed. Root cause (as stated in André's addendum of 16:15 Berlin): a dependency-mutating command ran in a shared checkout instead of the agent's own per-task worktree. Lessons and guards are proposed in [the Superman ticket](https://github.com/r3dlex/superman/pull/336) and in ticket 04 of this retrospective's ticket set; the same guards are built into [the template](TEMPLATE.md). A tree restored by copying can silently diverge from its lockfile, so the next install in that checkout is not trustworthy evidence; re-verification should be read-only or done in a fresh worktree, never a mutating install in the shared checkout. Note also that `--frozen-lockfile` alone would not have prevented this: it keeps the lockfile unchanged but does not protect the installed dependency tree.

## Concrete Crabify changes (ticket set)

Filed under `.scratch/crabify-retro-2027-01/issues/` in this PR, priority-ordered with the upcoming Python-to-Rust migration first:

1. [01-python-faithful-stage-critical-path.md](../issues/01-python-faithful-stage-critical-path.md) (P0) — land the capture/compare chain so the Python faithful stage (ticket 20) can start before the upcoming Python-to-Rust migration.
2. [02-retrospective-phase-and-time-to-green.md](../issues/02-retrospective-phase-and-time-to-green.md) (P0) — a mandatory retrospective phase in the pipeline, with run-record-based time-to-green evidence in receipts; directly answers the "proposals pending, none implemented" failure above.
3. [03-doctor-preflight-report.md](../issues/03-doctor-preflight-report.md) (P1) — machine-readable toolchain preflight delta (package-manager pins and frozen modes) before capture starts.
4. [04-shared-checkout-dependency-guard.md](../issues/04-shared-checkout-dependency-guard.md) (P1) — worktree-only, frozen-lockfile guidance born from the incident above.
5. [05-scenario-environment-sensitivity.md](../issues/05-scenario-environment-sensitivity.md) (P1) — record environment sensitivity in captured scenarios so faithful tests do not inherit flakes.
6. [06-accepted-residual-vocabulary.md](../issues/06-accepted-residual-vocabulary.md) (P2) — receipt/verdict vocabulary for owner-accepted residuals with reversal paths.
7. [07-ticket-status-vocabulary.md](../issues/07-ticket-status-vocabulary.md) (P2) — crabify's retrospective ticket format and template emit the Superman status vocabulary from the start.

Already tracked elsewhere, linked not duplicated: agent approval via the review identity is open as rea-crabify PR #5; the Windows/bun:ffi parity proposal lives in that repo's own spec branch.

## Unknowns

- The content of the translation front's retros.md (seven proposals pending André) — referenced by the effort spec but not present in any local checkout available to this retrospective; its proposals may overlap this ticket set.
- Whether the MJS/Bun/Windows parity spec proposal has been approved since the snapshot.
- The final disposition of open PR #7 and of the helper's concurrent fixes in this repo; this retrospective did not modify, comment on, or rerun any existing PR.
