# 05: Record environment sensitivity in captured scenarios so faithful tests do not inherit flakes

**What to build:** Extend the capture stage (ticket 05) so each recorded scenario carries its environment sensitivity: filesystem timestamp granularity, timing budgets and waits, load assumptions, and runner class. The faithful-stage guidance then requires that characterisation tests either remove the sensitivity (for example setting mtimes explicitly instead of comparing against wall-clock start times) or record it as a known flake risk with the evidence, instead of discovering it as a CI-only failure later.

**Blocked by:** 05 (capture and rea import)

**Status:** blocked

**Kind:** behavior

**Priority:** P1

## Why this ticket exists (rationale)

Both conversions lost days to flakes that were environment assumptions baked into tests: the agy sign-in confirmation test compared a log file's mtimeMs strictly against a wall-clock start and failed on coarse-mtime filesystems (agy ticket 20); the agy containment tests flaked as real-process tests (ticket 19); the vibe repo needed tickets for async log flush (10), load-sensitive races (19) and the Windows log-flush margin (24), plus a blocking review of PR #10 that flagged timing-budget increases hiding a race. Capturing the sensitivity at record time turns each of these from a surprise into a recorded decision.

## Evidence

- r3dlex/opencode-agy-rust-agent .scratch/opencode-agy-agent-rust/issues/20-deflake-signin-confirmation-test.md (mtime granularity root cause with CI run evidence) and 19-deflake-containment-tests.md.
- r3dlex/opencode-mistral-vibe-agent issues 10-bugfix-async-log-flush.md, 19-test-infra-load-hardening.md, 24-bugfix-windows-log-flush-margin.md; PR #10 blocking review comment (cancelSettleMs 200 to 5000 hiding a race; disposal path leaking intervals on rejection).
- .scratch/crabify-retro-2027-01/retrospectives/2027-01-01-opencode-agy-rust-agent.md and 2027-01-01-opencode-mistral-vibe-agent.md, "What did not go well" (flaky tests sections).

## Acceptance criteria

- [ ] Each captured scenario records timestamp granularity, timing budgets, load assumptions and runner class in its evidence.
- [ ] The faithful-stage guidance requires removing or recording each sensitivity before the faithful unit is accepted, with the deflake pattern (explicit mtimes, finally-cleanup, surfaced rejections) as the named examples.
- [ ] A scenario whose test would be environment-sensitive fails capture review with the reason named, instead of passing silently.
- [ ] Raising a timing budget to make a test pass is refused unless a spec-flow contract amendment records the before/after evidence.
