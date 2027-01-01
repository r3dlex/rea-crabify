# 01: Land the behavioural-capture critical path for the Python faithful stage before the upcoming Python-to-Rust migration

**What to build:** Treat upstream docs/tickets/05 (capture and rea import) and docs/tickets/06 (compare and tracer bullet) as the critical path for docs/tickets/20 (behavioural-capture faithful stage: Python), and verify end-to-end that a Python source input can go from capture to a compared faithful unit with a receipt before the upcoming Python-to-Rust migration starts. This ticket owns critical-path sequencing and end-to-end verification, not re-specifying those upstream tickets. Scope decision to make explicit rather than silently drop: docs/tickets/20 is currently blocked by docs/tickets/10 (the c2rust C adapter) as well as 05 and 06 — this ticket proposes decoupling the Python stage from the C-only c2rust adapter via a spec-kind PR decision, because Python uses the behavioural-capture stage (ADR 0017), not c2rust. Where the chain has gaps for Python specifically (scenario recording with the Python toolchain, characterisation tests via the native runner), file them as explicit sub-items rather than discovering them mid-migration.

**Blocked by:** spec/crabify-v0-capture-ready

**Status:** blocked

**Kind:** behavior

**Priority:** P0

**Upstream v0 prerequisites (prose — the concrete list behind the activation selector):** docs/tickets/03, 04, 05, 06 (capture chain), docs/tickets/10 and 20 (see the scope decision above). Implementation sequencing waits for these. The machine-readable gate is the named activation selector in `Blocked by:` above: the ticket stays `Status: blocked` and unclaimable until the `spec/crabify-v0-capture-ready` spec-kind activation PR merges into main, and that activation PR verifies docs/tickets/03, 04, 05 and 06 have landed. Bare cross-tracker numbers are invalid `Blocked by:` tokens (they collide with this slug's own tickets 01-07), so the concrete upstream list lives here in prose.

## Why this ticket exists (rationale)

Both 2027-01-01 retrospectives found the same wall in the repositories' own specs and tickets: neither the opencode-agy-rust-agent nor the opencode-mistral-vibe-agent conversion could use Crabify, because the behavioural-capture chain does not exist yet. Both proceeded manually under Superman, one by explicit owner wave-reorder. The next planned migration — the upcoming Python-to-Rust migration — will hit the same wall unless the chain lands first. ADR 0017 makes Python a v0 source language via docs/tickets/20, blocked by docs/tickets/05, 06 and 10.

## Evidence

- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md, section "How much of this conversion actually used Crabify" (ticket 17 blocked; owner wave reorder 2026-12-28: Rust slices proceed without the Crabify parity-receipt process).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md, same section (capture stage blocked by upstream tickets 05 and 06; pilot proposal unmerged).
- docs/tickets/README.md: docs/tickets/20 blocked by 05, 06, 10; docs/adr/0017-v0-source-languages.md (Python behavioural-capture stage); docs/tickets/20-python-faithful-stage.md (fixture `examples/toy-py/`, language recorded in `.crabify/config.toml`).
- r3dlex/opencode-agy-rust-agent PR #28 (ticket 13, Rust pure core) open at snapshot time, proceeding without Crabify receipts.

## Acceptance criteria

- [ ] Red first: an end-to-end Python scenario (init → capture → compare → receipt on the `examples/toy-py/` fixture from docs/tickets/20) fails today because the capture chain is unimplemented, and passes once docs/tickets/05 and 06 land.
- [ ] `init --kind source <dir> --language python` records the language in `.crabify/config.toml` per docs/tickets/20 and commit dfcd381 ("tickets 19-26 record the source language in config.toml, not the receipt"); the receipt references that config and names what was not tested — it does not record the source language itself.
- [ ] The decoupling of docs/tickets/20 from docs/tickets/10 (c2rust is C-only; Python uses the behavioural-capture stage per ADR 0017) is proposed explicitly through a spec-kind PR decision, not silently dropped.
- [ ] Any Python-specific gap found (native test runner integration, characterisation scenario format) is filed as its own ticket with evidence, not absorbed silently.
- [ ] The upcoming Python-to-Rust migration's entry criteria name this ticket's completion, so the migration does not start on a manual-only path by default.
