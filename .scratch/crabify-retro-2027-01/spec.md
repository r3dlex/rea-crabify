# spec/crabify-retro-2027-01: 2027-01-01 conversion retrospectives and improvement tickets

## Summary

This spec directory records the improvement tickets fed back into Crabify from the 2027-01-01 r3dlex/opencode-agy-rust-agent and r3dlex/opencode-mistral-vibe-agent conversions; the retrospectives and the reusable retrospective template are maintained in `wiki/retrospectives/`. It exists so that future `ticket/crabify-retro-2027-01-<nn>` PRs pass the G8 traceability check, which requires this `spec.md` on the base, and so the ticket map below cannot drift from each ticket's own `**Blocked by:**` line.

## Contents

- `wiki/retrospectives/2027-01-01-opencode-agy-rust-agent.md` — retrospective of the agy conversion.
- `wiki/retrospectives/2027-01-01-opencode-mistral-vibe-agent.md` — retrospective of the mistral-vibe-agent conversion, with run-record time-to-green analysis.
- `wiki/retrospectives/TEMPLATE.md` — the reusable template and checklist (dependency-mutation guard checklist; section 8 ticket vocabulary rules).
- `wiki/retrospectives/README.md` — index and filing rule.
- `issues/01`–`07` — the improvement tickets (map below).

## Ticket map

| Ticket | Summary | Blocked by | Activation |
|---|---|---|---|
| 01 | Behavioural-capture critical path for the Python faithful stage | spec/crabify-v0-capture-ready | Activation PR verifies docs/tickets/03, 04, 05, 06 landed |
| 02 | Mandatory retrospective phase with time-to-green evidence | spec/crabify-v0-skills-ready | Activation PR verifies docs/tickets/04, 07, 08 landed |
| 03 | Doctor preflight report (delta over docs/tickets/03 and PR #8) | spec/crabify-v0-doctor-ready | Activation PR verifies docs/tickets/03 landed |
| 04 | Guard against dependency-mutating commands in shared checkouts | spec/crabify-v0-guidance-ready | Activation PR verifies docs/tickets/04, 05, 07, 17 landed |
| 05 | Environment sensitivity recorded in captured scenarios | spec/crabify-v0-capture-ready | Activation PR verifies docs/tickets/04, 05, 06 landed |
| 06 | Owner-accepted-residual vocabulary in receipts and verdict policy | spec/crabify-v0-receipt-ready | Activation PR verifies docs/tickets/04 landed |
| 07 | Superman status vocabulary in the retrospective format and template | None | Resolved by the spec PR that added this directory (`wiki/retrospectives/TEMPLATE.md` section 8); upstream r3dlex/superman `to-tickets` follow-up referenced in `wiki/retrospectives/README.md` |

The **Blocked by** column is the machine-readable value from each ticket's own `**Blocked by:**` line; readiness is derived from that grammar, not declared here. Tickets 01–06 stay `Status: blocked` and unclaimable until their named activation `spec/<branch>` PR merges into main; each ticket's prose prerequisite section lists the concrete upstream `docs/tickets/NN` the activation PR verifies. Ticket 07 is `Status: resolved` with `Blocked by: None`.
