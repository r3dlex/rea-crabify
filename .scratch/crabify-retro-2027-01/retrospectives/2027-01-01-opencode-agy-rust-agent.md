# Retrospective: r3dlex/opencode-agy-rust-agent (2027-01-01)

Scope: the Antigravity OpenCode provider Rust conversion in `r3dlex/opencode-agy-rust-agent`, from the Superman adoption (PR #1, 2026-12-27) to the evidence snapshot of 2027-01-01 ~16:08 Europe/Berlin. Prepared for the rea-crabify retrospective PR per André's request of 2027-01-01.

Method and evidence base: GitHub PR/issue/run snapshots taken 2027-01-01 ~16:08 Europe/Berlin (40 PRs, 85 workflow runs, failed-log samples of 12 runs), the read-only local checkout of `r3dlex/opencode-agy-rust-agent` (effort spec `.scratch/opencode-agy-agent-rust/spec.md`, tickets under `.scratch/opencode-agy-agent-rust/issues/`, ADR 0004), and `git log`. Facts are verified against those sources; root causes are marked as inference; unknowns are listed at the end. Sampled CI logs and effort-spec notes are attributed separately below. Timing method is described in its own section.

## How much of this conversion actually used Crabify

**Based on the repository's own specs and tickets, the conversion proceeded without Crabify's conversion pipeline.** PR authorship alone proves nothing either way — all 40 PRs in the snapshot happen to be authored by the Superman bot app, but authorship does not show which process produced the work. The evidence is the effort's own records:

- Ticket 17 ("Crabify JavaScript conversion pipeline", `.scratch/opencode-agy-agent-rust/issues/17-crabify-javascript-pipeline.md`) is **blocked**: Crabify's JavaScript behavioural-capture stage (upstream tickets 05, 06, 10, 19) is not implemented, and upstream tickets 02-26 were blocked at recording time.
- The effort spec (`.scratch/opencode-agy-agent-rust/spec.md`) states: "Use crabify's behavioral-capture and per-unit receipt process **when its JavaScript pipeline is ready**" and "AGI Rust slices wait for the corresponding crabify capability rather than assuming the v0 skeleton implements it."
- The owner's wave-reorder decision of 2026-12-28 (recorded in the same spec) put the Rust slices (tickets 13-16) **before** ticket 17, with the recorded consequence, "accepted by the owner: the Rust slices in 13-16 proceed **without the crabify parity-receipt process** until ticket 17 lands."

So, per those records, the conversion so far is manual agent work under Superman (security fixes, contract goldens, runtime tests), with Crabify adoption explicitly deferred by owner decision. No work is attributed to Crabify here without evidence; the deferral is what the specs and tickets record, and this retrospective makes no stronger claim than they support.

## What went well

- **Security fixes landed first, each with a red test**: fail-closed permission selection (PR #3), exact own-tool identity (PR #4), diagnostic and account redaction (PR #6), same-session serialization (PR #8), bounded refusal and recovery (PR #10), generation drain (PR #11), containment and process ownership (PR #12). The ACP wire repro (allow-1 for a foreign tool when only allow options existed) was captured before fixing, per the spec's evidence notes.
- **Public contracts were frozen before Rust slices** via golden tests (ticket 12, PR #15), so later Rust work has a comparison baseline even without Crabify receipts.
- **Zero-trust evidence discipline**: the spec separates verified facts from ticket hypotheses, records accepted residuals with blast-radius proof and a reversal path (ticket 02 tar residual, 22 HIGH findings all in dormant transitive maintainer tooling), and refuses to claim host compatibility from static evidence.
- **Reviews caught real design issues**: the GEN-002 line-accurate YAML/shell parser was reviewed against `RuleContext.readYAML` and justified through the spec flow instead of being silently rewritten.

## What did not go well

- **The Superman gate was red throughout**: all 85 workflow runs in the snapshot window ended in failure. Causes verified in the 12 sampled CI logs: Trivy reporting 22 HIGH findings in `pnpm-lock.yaml` (the accepted tar 7.5.23 residual), undeclared G11 delegations on ci legs, `doctor: SUPERMAN_APP_KEY_PATH is not set`, pnpm version mismatch against the lockfile pin (12.16.1 vs 12.29.0), and G7 skills verify red. Separately, the effort spec (not the sampled logs) records G2 misparsing a bare-JSON stdout diagnostic as a Vitest report and G3 knip dead exports — verified: zero occurrences of "Vitest" or "knip" across the 12 sampled log files, and run 52275004268 records `G3: pass`.
- **Merges were not CI-gated**: 27 of 29 merged PRs merged in under one minute (median 7 seconds). Merges were owner/batch-driven while the gate stayed red; several spec-kind PRs sat open for days (known-red records, G11 delegations, pnpm provisioning).
- **Environment provisioning was discovered mid-flight** (App key path, pnpm pin, Deno bin, SSH push remote, App installation coverage) instead of being verified by a preflight before work started.
- **Flaky tests needed dedicated deflake tickets**: the sign-in confirmation test depended on filesystem mtime granularity (ticket 20, PR #30 open), and the real-process containment tests flaked (ticket 19, PR #19).
- **Ticket status vocabulary drifted**: 14 ticket statuses had to be normalized to the allowed vocabulary in a dedicated spec PR (#37, still open at snapshot time).
- Ten PRs remained open at snapshot time, including the Rust pure core ticket 13 (PR #28) proceeding without the Crabify receipt process per the owner's wave reorder. Closed PR #26 (closed as a duplicate of PR #25 during the repository rename) is part of the record. No git-revert commits occurred in the conversion window (verified: `git log --grep='^Revert'` returns none).

## Root causes (inference, not verified fact)

1. Crabify's behavioural-capture chain (upstream tickets 05, 06, 19) does not exist yet, so every conversion that wants receipts must either wait or proceed manually; this one proceeded manually by explicit owner decision.
2. AGY's own gate-shape problems are recorded in its effort spec: the Superman config schema cannot express this repository's honest shape (an honest zero-skill activation is not expressible; knip reports dead exports). Note the repo shape: `r3dlex/opencode-agy-rust-agent` on main is a TypeScript/JS repository (`package.json`, `pnpm-lock.yaml`, `knip.json`, no `Cargo.lock`), and its G11 failures were the 22 HIGH Trivy findings in `pnpm-lock.yaml` plus undeclared leg delegations. The recurring mismatches André settled on 2027-01-01 13:11 Berlin (Superman tickets 176 knip, 178 Trivy Cargo.lock, 181 skills check deferral, plus the no-app-key-on-PR-CI fork guard per ADR 0005) were settled for **r3dlex/rea-crabify**, a pure-Rust repo — they do not describe AGY's repo shape; the overlap is only upstream, where Superman fixes such as D9/176/181 change gate behavior for every adopting repository. Those decisions are treated as settled here and are not re-litigated.
3. No preflight verified the toolchain before work began, so provisioning gaps surfaced as mid-flight gate failures.
4. Tests were written against environment-sensitive assumptions (mtime granularity, process timing) without recording those assumptions, so flakes appeared only on CI runners.

## Time to green: method and missing data

Method: PR lifetime = `mergedAt - createdAt` from the PR snapshot (cycle time, including post-green review/merge wait); CI behaviour from the workflow-run snapshot (conclusion per run) and the 12 sampled failed logs. For this repo: 29 merged PRs, median 7 s, 27 of 29 under one minute, max 5 h 42 min (PR #1, the adoption PR). **No CI-green time exists to measure**: all 85 sampled superman workflow runs failed, so time-to-green for the gate is undefined in this window; merges happened against a red gate, and PR lifetime here measures owner/batch merge latency, not CI delay. Missing data: per-job logs for all but 12 sampled runs, per-head success timestamps (no run ever succeeded on a PR head), and job-level durations.

## Incident: shared-checkout dependency mutation (2027-01-01, addendum)

While fixing Superman PR #307, an agent ran `pnpm install` in a shared main checkout of `r3dlex/superman` instead of its own worktree. The install removed most installed dependencies; they were restored by copying from another worktree with the same lockfile. No tracked files changed. Root cause (as stated in André's addendum of 16:15 Berlin): a dependency-mutating command ran in a shared checkout instead of the agent's own per-task worktree. Lessons and guards are proposed in [the Superman ticket](https://github.com/r3dlex/superman/pull/336) and in ticket 04 of this retrospective's ticket set; the same guards are built into [the template](TEMPLATE.md). A tree restored by copying can silently diverge from its lockfile, so the next install in that checkout is not trustworthy evidence; re-verification should be read-only or done in a fresh worktree, never a mutating install in the shared checkout. Note also that `--frozen-lockfile` alone would not have prevented this: it keeps the lockfile unchanged but does not protect the installed dependency tree.

## Concrete Crabify changes (ticket set)

Filed under `.scratch/crabify-retro-2027-01/issues/` in this PR, priority-ordered with the upcoming Python-to-Rust migration first:

1. [01-python-faithful-stage-critical-path.md](../issues/01-python-faithful-stage-critical-path.md) (P0) — land the capture/compare chain so the Python faithful stage (ticket 20) can start before the upcoming Python-to-Rust migration.
2. [02-retrospective-phase-and-time-to-green.md](../issues/02-retrospective-phase-and-time-to-green.md) (P0) — a mandatory retrospective phase in the pipeline, with per-gate timing evidence in receipts.
3. [03-doctor-preflight-report.md](../issues/03-doctor-preflight-report.md) (P1) — machine-readable toolchain preflight delta (package-manager pins and frozen modes) before capture starts.
4. [04-shared-checkout-dependency-guard.md](../issues/04-shared-checkout-dependency-guard.md) (P1) — worktree-only, frozen-lockfile guidance born from the incident above.
5. [05-scenario-environment-sensitivity.md](../issues/05-scenario-environment-sensitivity.md) (P1) — record environment sensitivity in captured scenarios so faithful tests do not inherit flakes.
6. [06-accepted-residual-vocabulary.md](../issues/06-accepted-residual-vocabulary.md) (P2) — receipt/verdict vocabulary for owner-accepted residuals with reversal paths.
7. [07-ticket-status-vocabulary.md](../issues/07-ticket-status-vocabulary.md) (P2) — crabify's retrospective ticket format and template emit the Superman status vocabulary from the start.

## Unknowns

- Whether any uncommitted Crabify work in other checkouts (referenced by agy ticket 17 as "concurrent uncommitted spec, Archgate, workflow, ticket and retro changes") overlaps or conflicts with this PR's content.
- The final disposition of the ten PRs open at snapshot time; a helper is fixing failing PRs in these repos concurrently, and this retrospective did not modify, comment on, or rerun any of them.
- Whether the owner's wave reorder (Rust slices without Crabify receipts) is still current after the 2027-01-01 settled decisions.
