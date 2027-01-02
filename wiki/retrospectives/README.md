---
okf_version: "0.2"
type: index
---

# Retrospectives

Every per-tool migration that uses or evaluates Crabify ends with a retrospective written from [TEMPLATE.md](TEMPLATE.md) and filed in that migration's own gate-compliant location, `wiki/retrospectives/YYYY-MM-DD-<tool>.md` (this directory holds the 2027-01-01 retrospectives). This includes every future migration — notably the upcoming Python-to-Rust migration — not only completed ones.

The retrospective's concrete improvements are filed as Superman-layout tickets with machine-valid `Blocked by:` tokens. For a migration in an external repository, the retrospective lives in that repository's PR while the improvement tickets are filed in a follow-up PR against **r3dlex/rea-crabify** (this repo), so lessons feed back into Crabify instead of accumulating as unimplemented proposals. Each retrospective states how much of the migration actually used Crabify, with evidence from the repository's own specs and tickets, and separates facts, inferred root causes and unknowns.

## Index

- [2027-01-01-opencode-agy-rust-agent.md](2027-01-01-opencode-agy-rust-agent.md) — Antigravity OpenCode provider Rust conversion; no Crabify pipeline use per the repo's specs and tickets (deferred by owner wave reorder); Superman gate red throughout.
- [2027-01-01-opencode-mistral-vibe-agent.md](2027-01-01-opencode-mistral-vibe-agent.md) — Mistral Vibe agent Rust conversion; no Crabify pipeline use per the repo's spec (capture chain blocked); retrospectives captured but not fed back; run-record time-to-green analysis included.
- [TEMPLATE.md](TEMPLATE.md) — the reusable template and checklist, including the dependency-mutation guard checklist (lockfile immutability vs install-tree isolation; pnpm, cargo, uv, pip modes).

The ticket set produced by the 2027-01-01 retrospectives lives in `.scratch/crabify-retro-2027-01/issues` in the same PR (both repositories are r3dlex/rea-crabify here, so one PR carries both).

Ticket 07 (ticket status vocabulary) is resolved by the spec PR that added this directory: [TEMPLATE.md](TEMPLATE.md) section 8 now pins the Status/Kind vocabulary and the refusal checklist item. The upstream r3dlex/superman `to-tickets` skill vocabulary follow-up is tracked through Superman's own flow (linked from the ticket), not duplicated here.
