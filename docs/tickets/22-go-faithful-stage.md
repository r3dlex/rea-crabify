# 22: Behavioural-capture faithful stage for Go

**Milestone:** M5

**What to build:** the behavioural-capture faithful stage (spec §4.1, ADR 0017) for Go: language detection recorded in `.crabify/config.toml` (`language`), golden I/O scenarios from crabify capture or rea process capture, test-suite capture that runs the original's own tests with `go test` and converts observable outcomes into characterisation scenarios (non-observable assertions become requirements with evidence), and the faithful-stage skill guidance for the agent to write Rust that passes that baseline, tests first. Differential oracle: the compiled Go binary. The original's language toolchain is user-installed and optional; if missing, V4 and V6 are `unarmed` with the reason. Fixture: `examples/toy-go/` (a small Go CLI, written for this repo, MIT). Note: Goroutine scheduling makes some outputs order-dependent; such outputs need declared normalisers, never silent ones.

**Blocked by:** 05, 06, 10

**Status:** blocked

**Kind:** behavior

- [ ] Red first: `init --kind source <dir> --language go` records the language in `config.toml`; an unknown language is rejected with exit 2 and lists the v0 languages.
- [ ] Red first: test-suite capture on the fixture turns each passing original test's observable outcome into a characterisation scenario, and a faithful Rust candidate that differs on one of them fails V4 with the diff.
- [ ] Red first: with the original's toolchain missing (fake probe), V4 and V6 are `unarmed` with the reason `original toolchain not found`, never `pass`.
- [ ] The faithful unit's receipt records `strategy: agent` and the characterisation scenario count (the source language lives in `.crabify/config.toml`), and its unsafe count is the ratchet baseline.
