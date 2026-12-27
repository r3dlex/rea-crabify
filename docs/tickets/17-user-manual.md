# 17: User manual

**Milestone:** M7

**What to build:** an mdBook manual in `docs/manual/` (built in CI, published to GitHub Pages later): install (cargo, rea via `npx rea-agents setup`, optional tools), per-harness setup, the pipeline walkthrough on `examples/toy-wc`, input kinds, receipts and gates, sandboxing and lawful use, troubleshooting, FAQ.

**Blocked by:** 06, 07

**Status:** blocked

**Kind:** docs

- [ ] Red first: a CI check (`mdbook build` plus an xtask link checker) fails on a broken internal link or a CLI flag that `crabify --help` does not list.
- [ ] Every command in cli.md has a manual section with a runnable example.
- [ ] Each harness page states the tested harness version and date.
