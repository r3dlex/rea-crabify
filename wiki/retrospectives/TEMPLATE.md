---
okf_version: "0.2"
type: template
---

# Retrospective template and checklist

Copy this file to `wiki/retrospectives/YYYY-MM-DD-<tool>.md` — the stable, gate-compliant wiki location (owner decision 0617: move into wiki) — at the end of every per-tool migration and fill every section. Delete these instructions. A retrospective that cannot fill a section says so explicitly and lists what data is missing; it never invents numbers.

## 1. Scope, method and evidence base

- What conversion or migration, which repo, which date range.
- What evidence was read (PR/issue/run snapshots with their timestamps, local checkouts identified by repository name, git history, review comments) and what was not accessible. Use repository identifiers, not workstation paths, in the published document.
- State the discipline used: **facts** (verified against a named source), **inferred root causes** (marked as inference), **unknowns** (listed, not guessed).

## 2. How much of the work actually used Crabify

- Determine and state how much of the conversion used Crabify's pipeline versus manual agent work (Superman or other), with evidence from the repository's own specs and tickets (blocked tickets, owner decisions, recorded deferrals). PR authorship alone is not evidence of pipeline use in either direction.
- Do not attribute work to Crabify without evidence; record deferrals and owner decisions that bypassed the pipeline.

## 3. What went well

- Specific, evidence-linked items (PR numbers, commits, reviews).

## 4. What did not go well

- Specific, evidence-linked items: CI failure counts and recurring messages (distinguish sampled CI logs from spec/ticket notes), flaky tests, long-lived PRs, merge refusals, rework chains, tracker drift, closed/superseded PRs, and whether any reverts occurred.

## 5. Root causes

- Marked as inference. Separate environment/provisioning causes from process causes from missing-tooling causes, and attribute each to the repository it actually describes.

## 6. Time to green: method and missing data

- Define **time to green** from workflow run records: match runs to PRs by `headBranch` + `event` within the window [PR createdAt, mergedAt/closedAt] (time-windowing disambiguates reused branch names), then compute time to first green (first successful run's `updatedAt` minus PR `createdAt`) and time to final head green (last successful run's `updatedAt` minus PR `createdAt`), using each run's `createdAt`/`updatedAt`/`headSha`/`headBranch`/`conclusion`.
- Report **PR lifetime** (`mergedAt - createdAt`) separately as **cycle time**: post-green review/merge wait is not CI delay, and a long lifetime with fast green means review latency, not CI problems.
- Note missing data: unsampled logs, runs that never went green, job-level (not run-level) durations.

## 7. Incidents during the work

Record any incident that affected the work, with facts, impact, root cause and lessons. For dependency or environment incidents, check the guard list below and link the improvement tickets.

### Dependency-mutation guard checklist (added 2027-01-01 after the shared-checkout pnpm incident)

Two distinct properties are required — **lockfile immutability** (the lockfile cannot be rewritten) and **install-tree isolation** (the installed dependency tree — node_modules, site-packages, target/ — cannot be mutated in a shared checkout). One does not imply the other; the 2027-01-01 incident removed installed dependencies while the lockfile stayed unchanged.

- [ ] Did every install, build or update command run inside the agent's own per-task worktree (with a per-worktree virtualenv for Python), never in a shared main checkout?
- [ ] Was the lockfile frozen for the package manager in use? Use the matching mode, and know what each mode does and does not refuse:

| Package manager | Lockfile mode | What it refuses | What it does not prevent |
|---|---|---|---|
| pnpm | `--frozen-lockfile` (`--offline` only together with it — `--offline` alone merely disables network access) | any `pnpm-lock.yaml` change | removal/rewrite of `node_modules` (e.g. under `--prod` or a different lockfile); add `--ignore-scripts` where appropriate |
| cargo | `--locked` (`--frozen` = `--locked` + `--offline`) | any `Cargo.lock` change; `--frozen` also refuses network | mutation of a shared `target/` — use a per-worktree target dir |
| uv | `uv sync --locked` / `uv run --locked` (assert `uv.lock` unchanged, fail on drift); add `--offline` when offline | `uv.lock` drift on project commands (`uv sync`, `uv run`, `uv export`) | `uv --frozen` skips lockfile checks and silently ignores `pyproject.toml`/`uv.lock` drift — it does not refuse; it also does not imply `--offline`; neither flag applies to `uv pip install` (use `--require-hashes`/`--no-deps` there) |
| pip | `pip install --require-hashes -r <file>` | anything not pinned with a hash in the requirements file | no lockfile is frozen and a shared virtualenv can still be mutated — requires a per-worktree venv; `--no-deps` for closed hashed files; `--no-index --find-links` for offline |

- [ ] Required: a pre-command guard or an agent rule that refuses dependency-mutating commands in a shared main checkout is in place for this migration. If it is absent, file the improvement ticket before work continues (upstream proposal for the same guard: r3dlex/superman PR #336).
- [ ] If an incident happened anyway: record what ran, where (repository identifier, not workstation path), the impact, the root cause, and link the improvement ticket.
- [ ] Treat any tree restored by copying from another checkout as untrusted until re-verified against its lockfile — re-verify read-only or in a fresh worktree, never by re-running a mutating install in the shared checkout.

## 8. Concrete Crabify changes

- One Superman-layout ticket per concrete improvement, each with priority (P0/P1/P2), rationale, evidence links, acceptance criteria and dependencies. For a migration in an external repository, the retrospective lives in that repository's PR, and the improvement tickets are filed in a follow-up PR against **r3dlex/rea-crabify** (this repo) — not in the target repository's PR.
- Use machine-valid `Blocked by:` tokens for the ticket's own tracker: bare IDs within the same `.scratch/<slug>/issues/`, `spec/<branch>` activation selectors, or `None`. When a ticket waits on cross-tracker prerequisites (for example upstream `docs/tickets/NN`), set `Status: blocked` and name a `spec/<branch>` activation selector in `Blocked by:` — the ticket stays unclaimable until that spec-kind activation PR merges into main — and list the concrete upstream tickets the activation PR verifies in a labeled prose section. Bare cross-tracker numeric IDs are invalid tokens (they collide with same-slug ticket IDs), so they belong in the prose list, not in `Blocked by:`.
- Pin the vocabulary to the Superman gate grammar: `Status:` is exactly one of `blocked`, `ready-for-agent`, `resolved`, `post-v0`; `Kind:` is exactly one of `behavior`, `refactor`, `knowledge` (r3dlex/superman `docs/agents/issue-tracker.md` also defines a Gate-1-declared `regression-test` kind whose gate support rides Superman ticket 184 — do not use it in these tickets until that lands).
- [ ] Refusal check: a retrospective ticket that would need a non-vocabulary `Status:`/`Kind:` value or an invalid `Blocked by:` token is refused at filing time with the reason named; correct the ticket rather than inventing a value.
- Order the tickets with the improvements most important before the next planned migration first.
- Link existing tickets or PRs where an improvement is already tracked; do not duplicate them.

## 9. Unknowns

- Everything that could not be verified, with what would resolve it.
