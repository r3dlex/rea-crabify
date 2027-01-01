# 03: Emit a machine-readable preflight report from crabify doctor before capture starts

**What to build:** Extend crabify doctor (ticket 03) so that before any capture or conversion work it emits one machine-readable preflight report verifying the whole toolchain the migration will touch: rea version range and Node 22+ (spec section 3.1), the harness plugins, the original language toolchain (ADR 0017), and the package manager with its pin and frozen mode (pnpm/cargo/uv/pip per the retrospective template guard table). The report names each missing or mismatched item with the exact install or pin command, and exits 3 (tool error) before any work starts, instead of letting provisioning gaps surface as mid-flight gate failures.

**Blocked by:** 03 (doctor and rea engine adapter, in flight as PR #8)

**Status:** blocked

**Kind:** behavior

**Priority:** P1

## Why this ticket exists (rationale)

Both retrospectives record environment provisioning discovered mid-flight: the agy conversion hit SUPERMAN_APP_KEY_PATH unset, pnpm 12.16.1 against a 12.29.0 lockfile pin, and missing Deno bins as CI failures days into the work; the vibe conversion hit identity and toolchain errors in its early CI runs. A preflight that fails before work starts converts those into one honest report.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, "What did not go well" (provisioning discovered mid-flight; pnpm pin mismatch in PR #35 comment evidence).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md, "What did not go well" (early CI identity/toolchain failures).
- r3dlex/opencode-agy-rust-agent .scratch/opencode-agy-agent-rust/issues/17-crabify-javascript-pipeline.md acceptance criterion 1 (doctor proves the required helper, rea with Node 22+, and harness plugins before conversion starts).
- docs/spec/spec.md section 3.1 (every command except --version/--help requires rea and Node 22+, exit 3 with the install command).

## Acceptance criteria

- [ ] crabify doctor emits a single JSON preflight report covering rea, Node, harness plugins, the source-language toolchain and the package manager pin/frozen mode.
- [ ] Each missing or mismatched item names the exact remediation command; the exit code is 3 and no capture command runs after a failed preflight.
- [ ] The report is committable evidence: a migration records it under .crabify/evidence/ so reviewers can re-run it.
- [ ] Missing optional tools stay unarmed-with-reason per ADR 0005, never pass.
