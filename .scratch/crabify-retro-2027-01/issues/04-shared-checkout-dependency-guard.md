# 04: Guard against dependency-mutating commands in shared checkouts during migrations

**What to build:** Add to the Crabify migration guidance (skills, and the user manual of docs/tickets/17) an explicit operating rule born from the 2027-01-01 shared-checkout incident, covering all three guards André proposed: (1) dependency-mutating commands (install, build, update, add, remove) run only inside the agent's own per-task worktree — with a per-worktree virtualenv for Python — never in a shared main checkout; (2) lockfiles stay frozen per package manager, distinguishing lockfile immutability from install-tree isolation: pnpm `--frozen-lockfile` keeps `pnpm-lock.yaml` unchanged but does not protect `node_modules` (add `--ignore-scripts` where appropriate; `--offline` only together with it), cargo `--locked`/`--frozen`, uv `uv sync --locked`/`uv run --locked` (`--frozen` skips lock checks and silently ignores drift; it does not imply `--offline`; project commands only, not `uv pip install`), pip `--require-hashes` with hashed requirements in a per-worktree venv (`--no-deps` for closed files); (3) a pre-command guard or agent rule that refuses dependency-mutating commands in a shared main checkout — for Crabify migrations this is an agent rule in the skills and user manual (Crabify has no CLI pre-command wrapper yet; a CLI guard would be a separate behavior ticket). The capture stage records which package manager, version and frozen mode were used, so receipts carry the evidence. A tree restored by copying is untrusted until re-verified against its lockfile — read-only or in a fresh worktree, never a mutating install in the shared checkout.

**Blocked by:** spec/crabify-v0-guidance-ready

**Status:** blocked

**Kind:** behavior

**Priority:** P1

**Upstream v0 prerequisites (prose — the concrete list behind the activation selector):** docs/tickets/04 (receipt schema — the capture/receipt evidence AC), docs/tickets/05 (capture stage — the recording AC), docs/tickets/07 (skills), docs/tickets/17 (user manual). The machine-readable gate is the named activation selector in `Blocked by:` above: the ticket stays `Status: blocked` and unclaimable until the `spec/crabify-v0-guidance-ready` spec-kind activation PR merges into main, verifying that docs/tickets/04, 05, 07 and 17 have landed (finer-grained than the capture-chain selector because this ticket also waits on the skills and user-manual tickets). Bare cross-tracker numbers are invalid `Blocked by:` tokens, so the concrete upstream list lives here in prose.

## Why this ticket exists (rationale)

On 2027-01-01, while fixing Superman PR #307, an agent ran `pnpm install` in a shared main checkout of r3dlex/superman, removing most installed dependencies; they were restored by copying from another worktree with the same lockfile, and no tracked files changed. The incident also proved that `--frozen-lockfile` alone would not have prevented it: the lockfile stayed unchanged while the installed tree was removed. The same class of accident can hit any migration workspace. The same guard is proposed upstream in r3dlex/superman PR #336 (ticket 186); this ticket carries it into Crabify's own guidance and capture evidence.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md and 2027-01-01-opencode-mistral-vibe-agent.md, section "Incident: shared-checkout dependency mutation".
- André's addendum of 2027-01-01 16:15 Berlin (incident report and the three proposed guards).
- https://github.com/r3dlex/superman/pull/336 (Superman ticket 186, same guard upstream).
- .scratch/crabify-retro-2027-01/retrospectives/TEMPLATE.md, dependency-mutation guard checklist (lockfile immutability vs install-tree isolation; per-package-manager modes).

## Acceptance criteria

- [ ] Red first: a capture-stage test asserting the package manager, version and frozen mode are recorded in scenario evidence fails today (no such recording exists) and passes once the recording lands.
- [ ] The migration skills and user manual state all three guards as operating rules: worktree-only dependency-mutating commands (with per-worktree venv for Python); frozen lockfiles with the corrected per-package-manager modes above (lockfile immutability distinguished from install-tree isolation); and the pre-command guard or agent rule refusing dependency-mutating commands in a shared main checkout.
- [ ] The capture stage records the package manager, its version and the frozen mode used for each scenario, in the receipt evidence (behavior change; hence Kind: behavior).
- [ ] The guidance states that a copy-restored tree is untrusted until re-verified against its lockfile, read-only or in a fresh worktree.
- [ ] The retrospective template checklist already states the rule (done in the spec PR's TEMPLATE.md); any future change to that template rides a spec-kind PR under the path policy, not this ticket PR — this ticket's own scope is the skills and user-manual guidance plus the capture-stage recording.
