# 01: Land the behavioural-capture critical path for the Python faithful stage before the rib-workspace migration

**What to build:** Treat upstream tickets 05 (capture and rea import) and 06 (compare and tracer bullet) as the critical path for ticket 20 (behavioural-capture faithful stage: Python), and verify end-to-end that a Python source input can go from capture to a compared faithful unit with a receipt before the rib-workspace Python-to-Rust migration starts. Where the chain has gaps for Python specifically (scenario recording with the Python toolchain, characterisation tests via the native runner), file them as explicit sub-items rather than discovering them mid-migration.

**Blocked by:** 03, 04 (doctor and receipt schema, in flight as PRs #8 and #7), then 05, 06

**Status:** blocked

**Kind:** behavior

**Priority:** P0

## Why this ticket exists (rationale)

Both 2027-01-01 retrospectives found the same wall: neither the opencode-agy-rust-agent nor the opencode-mistral-vibe-agent conversion could use Crabify, because the behavioural-capture chain does not exist yet. Both proceeded manually under Superman, one by explicit owner wave-reorder. The next planned migration — rib-workspace, Python to Rust — will hit the same wall unless the chain lands first. ADR 0017 makes Python a v0 source language via ticket 20, blocked by 05, 06 and 10.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, section "How much of this conversion actually used Crabify" (ticket 17 blocked; owner wave reorder 2026-12-28: Rust slices proceed without the Crabify parity-receipt process).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md, same section (capture stage blocked by tickets 05 and 06; pilot proposal unmerged).
- docs/tickets/README.md: ticket 20 blocked by 05, 06, 10; docs/adr/0017-v0-source-languages.md (Python behavioural-capture stage).
- r3dlex/opencode-agy-rust-agent PR #28 (ticket 13, Rust pure core) open at snapshot time, proceeding without Crabify receipts.

## Acceptance criteria

- [ ] A Python toy input (per the examples/toy-wc pattern of ticket 06, written under a permissive licence) completes capture, compare and a unit receipt on a developer machine with only the documented toolchain.
- [ ] The receipt records the source language in .crabify/config.toml per ADR 0017 and names what was not tested.
- [ ] Any Python-specific gap found (native test runner integration, characterisation scenario format) is filed as its own ticket with evidence, not absorbed silently.
- [ ] The rib-workspace migration's entry criteria name this ticket's completion, so the migration does not start on a manual-only path by default.
