# 09: Obligation ledger and unit plan

**Milestone:** M4

**What to build:** `crabify-design` and `crabify-plan` skills; `ledger check|show` (REQ → evidence → unit → tests → impl items) and `plan check|show` (acyclic unit graph, every REQ owned, walking skeleton first).

**Blocked by:** 08

**Status:** blocked

**Kind:** behavior

- [ ] Red first: a plan with a cycle fails with the cycle printed; a REQ with no owning unit fails.
- [ ] Red first: the ledger reports a REQ whose only test was deleted.
- [ ] `plan show --json` gives a dependency order that the orchestrator follows.
