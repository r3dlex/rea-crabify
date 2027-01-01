# Retrospective template and checklist

Copy this file to `.scratch/<migration-slug>/retrospectives/YYYY-MM-DD-<tool>.md` — the stable, gate-compliant location, allowed on a `spec/<migration-slug>` branch — at the end of every per-tool migration and fill every section. Delete these instructions. A retrospective that cannot fill a section says so explicitly and lists what data is missing; it never invents numbers.

## 1. Scope, method and evidence base

- What conversion or migration, which repo, which date range.
- What evidence was read (PR/issue/run snapshots with their timestamps, local checkouts and paths, git history, review comments) and what was not accessible.
- State the discipline used: **facts** (verified against a named source), **inferred root causes** (marked as inference), **unknowns** (listed, not guessed).

## 2. How much of the work actually used Crabify

- Determine and state how much of the conversion used Crabify's pipeline versus manual agent work (Superman or other), with evidence from the repository's own specs and tickets (blocked tickets, owner decisions, recorded deferrals). PR authorship alone is not evidence of pipeline use in either direction.
- Do not attribute work to Crabify without evidence; record deferrals and owner decisions that bypassed the pipeline.

## 3. What went well

- Specific, evidence-linked items (PR numbers, commits, reviews).

## 4. What did not go well

- Specific, evidence-linked items: CI failure counts and recurring messages, flaky tests, long-lived PRs, merge refusals, rework chains, tracker drift.

## 5. Root causes

- Marked as inference. Separate environment/provisioning causes from process causes from missing-tooling causes.

## 6. Time to green: method and missing data

- State the measurement method (for example PR lifetime = mergedAt - createdAt, plus run conclusions) and its limits.
- Note missing data: unsampled logs, missing per-head timestamps, gates that never went green.

## 7. Incidents during the work

Record any incident that affected the work, with facts, impact, root cause and lessons. For dependency or environment incidents, check the guard list below and link the improvement tickets.

### Dependency-mutation guard checklist (added 2027-01-01 after the shared-checkout pnpm incident)

- [ ] Did every install, build or update command run inside the agent's own per-task worktree, never in a shared main checkout?
- [ ] Was the lockfile frozen for the package manager in use? Use the matching mode:

| Package manager | Frozen / locked mode | Refuses |
|---|---|---|
| pnpm | `--frozen-lockfile` (`--offline` only together with it — `--offline` alone merely disables network access and does not keep the lockfile unchanged) | any lockfile change |
| cargo | `--locked` (or `--frozen` = locked + offline) | any Cargo.lock change / network |
| uv | `--locked` (assert lock unchanged) or `--frozen` (use lock as-is) | any lockfile change |
| pip | install only from hashed requirements with `--require-hashes` | anything not pinned with a hash |

- [ ] Required: a pre-command guard or an agent rule that refuses dependency-mutating commands in a shared main checkout is in place for this migration. If it is absent, file the improvement ticket before work continues (upstream proposal for the same guard: r3dlex/superman PR #336).
- [ ] If an incident happened anyway: record what ran, where, the impact, the root cause, and link the improvement ticket.
- [ ] Treat any tree restored by copying from another checkout as untrusted until re-verified against its lockfile.

## 8. Concrete Crabify changes

- One Superman-layout ticket per concrete improvement under `.scratch/<slug>/issues/` in the retrospective PR, each with priority (P0/P1/P2), rationale, evidence links, acceptance criteria and dependencies.
- Order the tickets with the improvements most important before the next planned migration first.
- Link existing tickets or PRs where an improvement is already tracked; do not duplicate them.

## 9. Unknowns

- Everything that could not be verified, with what would resolve it.
