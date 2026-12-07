# 10: c2rust faithful stage adapter (C)

**Milestone:** M5

**What to build:** `crabify-faithful` skill (C path; other v0 source languages use the behavioural-capture faithful stage of tickets 19–26, ADR 0017); `translate c2rust <unit>` invoking a user-installed `c2rust transpile` with a generated `compile_commands.json`, placing output in the faithful crate, recording tool version and output digest; fallback to the agent-written faithful path with V-gate `unarmed: c2rust not found` noted.

**Blocked by:** 09

**Status:** blocked

**Kind:** behavior

- [ ] Red first: with a fake c2rust trait, the adapter passes the right arguments and records version and digest.
- [ ] Red first: with c2rust absent, the stage records the fallback and the reason in the receipt.
- [ ] `#[ignore]` integration test transpiles `examples/toy-wc` with real c2rust and V4 passes.
- [ ] The faithful unit's unsafe count is stored as the ratchet baseline.
