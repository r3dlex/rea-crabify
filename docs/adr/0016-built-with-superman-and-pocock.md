---
Status: accepted (André, 2026-12-07)
---

# crabify is built through superman's flow and Matt Pocock's skills

André: "be sure to use r3dlex/superman and matt pocock skill(s) as much as possible and ensure all the specs, tickets and info on scratchpad will hit the repo". The spec PR carries spec, ADRs and Archgate rules before any code; tickets are vertical slices with tests-first acceptance criteria; each ticket runs `tdd` → `implement` → `code-review` → PR; only André merges; research notes live in `docs/research/`. Private details of other r3dlex repositories are redacted from the research copies.

## Consequences

- Tests-first is checked in review and, once superman governs this repo, by superman's G9 replay. Not enforceable by Archgate today.
- Enforced partly by CRB-011 (every ticket file has Status, Blocked by, and a "Red first" item).
