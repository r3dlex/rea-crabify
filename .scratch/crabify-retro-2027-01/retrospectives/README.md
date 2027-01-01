# Retrospectives

Every per-tool migration that uses or evaluates Crabify ends with a retrospective written from [TEMPLATE.md](TEMPLATE.md) and filed in that migration's own gate-compliant location, `.scratch/<migration-slug>/retrospectives/YYYY-MM-DD-<tool>.md` (this directory holds the 2027-01-01 retrospectives). This includes every future migration — notably the upcoming rib-workspace Python-to-Rust migration — not only completed ones.

The retrospective's concrete improvements are filed as Superman-layout tickets in the same PR under `.scratch/<slug>/issues/` (or the repo's ticket flow where one exists), so lessons feed back into rea-crabify instead of accumulating as unimplemented proposals. Each retrospective states how much of the migration actually used Crabify, with evidence, and separates facts, inferred root causes and unknowns.

## Index

- [2027-01-01-opencode-agy-rust-agent.md](2027-01-01-opencode-agy-rust-agent.md) — Antigravity OpenCode provider Rust conversion; no Crabify pipeline use (deferred by owner wave reorder); Superman gate red throughout.
- [2027-01-01-opencode-mistral-vibe-agent.md](2027-01-01-opencode-mistral-vibe-agent.md) — Mistral Vibe agent Rust conversion; no Crabify pipeline use (capture chain blocked); retrospectives captured but not fed back.
- [TEMPLATE.md](TEMPLATE.md) — the reusable template and checklist, including the dependency-mutation guard checklist (pnpm, cargo, uv, pip frozen modes).

The ticket set produced by the 2027-01-01 retrospectives lives in [the issues directory](../issues/) in the same PR.
