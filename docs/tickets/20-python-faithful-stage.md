# 20: Behavioural-capture faithful stage for Python

**Milestone:** M5

**What to build:** the behavioural-capture faithful stage (spec §4.1, ADR 0017) for Python: language detection recorded in `.crabify/config.toml` (`language`), golden I/O scenarios from crabify capture or rea process capture, test-suite capture that runs the original's own tests with `pytest` or `unittest` and converts observable outcomes into characterisation scenarios (non-observable assertions become requirements with evidence), and the faithful-stage skill guidance for the agent to write Rust that passes that baseline, tests first. Differential oracle: `python`. The original's language toolchain is user-installed and optional; if missing, V4 and V6 are `unarmed` with the reason. Fixture: `examples/toy-py/` (a small Python CLI, written for this repo, MIT). Note: Dynamic typing and implicit conversions are recorded as evidence, not assumed.

**Blocked by:** 05, 06, 10

**Status:** blocked

**Kind:** behavior

- [ ] Red first: `init --kind source <dir> --language python` records the language in `config.toml`; an unknown language is rejected with exit 2 and lists the v0 languages.
- [ ] Red first: test-suite capture on the fixture turns each passing original test's observable outcome into a characterisation scenario, and a faithful Rust candidate that differs on one of them fails V4 with the diff.
- [ ] Red first: with the original's toolchain missing (fake probe), V4 and V6 are `unarmed` with the reason `original toolchain not found`, never `pass`.
- [ ] The faithful unit's receipt records `strategy: agent` and the characterisation scenario count (the source language lives in `.crabify/config.toml`), and its unsafe count is the ratchet baseline.
