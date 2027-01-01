# 04: Guard against dependency-mutating commands in shared checkouts during migrations

**What to build:** Add to the Crabify migration guidance (skills, and the user manual of ticket 17) an explicit operating rule born from the 2027-01-01 shared-checkout incident: dependency-mutating commands (install, build, update, add, remove) run only inside the agent's own per-task worktree, never in a shared main checkout; lockfiles stay frozen per package manager (pnpm --frozen-lockfile, cargo --locked/--frozen, uv --locked/--frozen, pip --require-hashes with hashed requirements); and a tree restored by copying from another checkout is treated as untrusted until re-verified against its lockfile. The capture stage records which package manager and frozen mode were used, so receipts carry the evidence.

**Blocked by:** 07 (skills and generated plugins), 17 (user manual)

**Status:** blocked

**Kind:** knowledge

**Priority:** P1

## Why this ticket exists (rationale)

On 2027-01-01, while fixing Superman PR #307 on the M3 Max, an agent ran pnpm install in the shared main checkout ~/Ws/superman, removing most installed dependencies; they were restored by copying from another worktree with the same lockfile, and no tracked files changed. The same class of accident can hit any migration workspace. The same guard is proposed upstream in r3dlex/superman PR #336 (ticket 186); this ticket carries it into Crabify's own guidance and capture evidence.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md and 2027-01-01-opencode-mistral-vibe-agent.md, section "Incident: shared-checkout dependency mutation".
- André's addendum of 2027-01-01 16:15 Berlin (incident report and the three proposed guards).
- https://github.com/r3dlex/superman/pull/336 (Superman ticket 186, same guard upstream).
- .scratch/crabify-retro-2027-01/retrospectives/TEMPLATE.md, dependency-mutation guard checklist with the per-package-manager frozen modes.

## Acceptance criteria

- [ ] The migration skills and user manual state the worktree-only rule and the per-package-manager frozen modes (pnpm, cargo, uv, pip) as operating rules, not suggestions.
- [ ] The capture stage records the package manager, its version and the frozen mode used for each scenario, in the receipt evidence.
- [ ] The guidance states that a copy-restored tree is untrusted until re-verified against its lockfile.
- [ ] The rule is stated in the retrospective template checklist so every future retrospective re-checks it.
