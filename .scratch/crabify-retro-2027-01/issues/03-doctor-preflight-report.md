# 03: Extend crabify doctor with package-manager pin/frozen-mode checks and a persisted preflight report (delta over docs/tickets/03 and PR #8)

**What to build:** Scope strictly to the delta over docs/tickets/03 and its open implementation PR #8. docs/spec/cli.md already specifies `doctor [--json]` reporting the Rust toolchain, rea (version, MCP reachable) and Node 22+ (exit 3 with the install command if missing), the original's language toolchain, c2rust/cargo-fuzz/miri/kani, and harness plugin registrations, with `engine status/probe` writing `evidence/engine.json`. The genuine delta this ticket adds: (1) package-manager pin and frozen-mode verification for the managers a migration touches (pnpm/cargo/uv/pip per the retrospective template guard table) — detecting pin mismatches like the pnpm 12.16.1-vs-12.29.0 failure before work starts; (2) one persisted, machine-readable preflight report under `.crabify/evidence/` combining the existing doctor checks with the new package-manager checks, so a migration records committable evidence reviewers can re-run. Everything already specified in docs/spec/cli.md and implemented in PR #8 is out of scope.

**Blocked by:** spec/crabify-v0-doctor-ready

**Status:** blocked

**Kind:** behavior

**Priority:** P1

**Upstream v0 prerequisites (prose — the concrete list behind the activation selector):** docs/tickets/03 and its open PR #8 (the base doctor implementation this delta extends). The machine-readable gate is the named activation selector in `Blocked by:` above: the ticket stays `Status: blocked` and unclaimable until the `spec/crabify-v0-doctor-ready` spec-kind activation PR merges into main, verifying that docs/tickets/03 has landed. Bare cross-tracker numbers are invalid `Blocked by:` tokens (they collide with this slug's own tickets), so the concrete upstream list lives here in prose.

## Why this ticket exists (rationale)

Both retrospectives record environment provisioning discovered mid-flight: the agy conversion hit SUPERMAN_APP_KEY_PATH unset, a pnpm 12.16.1-vs-12.29.0 pin mismatch, and missing Deno bins as CI failures days into the work. A preflight that fails before work starts converts those into one honest report — but the base doctor already covers rea/Node/toolchain, so only the package-manager and persistence delta belongs here.

## Evidence

- docs/spec/cli.md, the `doctor [--json]` and `engine status/probe` rows (existing scope, ticket 03); r3dlex/rea-crabify PR #8 (open implementation of docs/tickets/03).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, "What did not go well" (provisioning discovered mid-flight; pnpm pin mismatch in PR #35 comment evidence).
- .scratch/crabify-retro-2027-01/retrospectives/TEMPLATE.md, dependency-mutation guard table (the frozen modes this delta verifies).

## Acceptance criteria

- [ ] Red first: a doctor test with a fake package-manager pin mismatch (for example pnpm reporting a version different from the lockfile pin) fails today (no such check exists) and passes once the delta lands, exiting 3 with the exact remediation command before any capture command runs.
- [ ] `crabify doctor` verifies each touched package manager's pin and frozen mode (pnpm/cargo/uv/pip per the template table) in addition to the existing docs/spec/cli.md checks.
- [ ] One machine-readable preflight report is persisted under `.crabify/evidence/` and is committable, so reviewers can re-run it; missing optional tools stay unarmed-with-reason per ADR 0005, never pass.
- [ ] No re-specification of the existing docs/spec/cli.md doctor scope; the delta is named explicitly in the implementation PR.
