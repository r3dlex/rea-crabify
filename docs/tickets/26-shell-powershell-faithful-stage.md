# 26: Behavioural-capture faithful stage for Shell script and PowerShell

**Milestone:** M5

**What to build:** the behavioural-capture faithful stage (spec §4.1, ADR 0017) for Shell script (POSIX sh and Bash) and PowerShell (shared strategy): language detection recorded in `.crabify/config.toml` (`language`), golden I/O scenarios from crabify capture or rea process capture, test-suite capture that runs the original's own tests with bats (Shell) or Pester (PowerShell) and converts observable outcomes into characterisation scenarios (non-observable assertions become requirements with evidence), and the faithful-stage skill guidance for the agent to write Rust that passes that baseline, tests first. Differential oracle: the script under its recorded interpreter (`sh`, `bash` or `pwsh`). The original's language toolchain is user-installed and optional; if missing, V4 and V6 are `unarmed` with the reason. Fixture: `examples/toy-sh/` (a small POSIX sh script and a Bash script) and `examples/toy-ps1/` (a small PowerShell script), written for this repo, MIT. Note: Each scenario records the interpreter and version; a POSIX sh script and the same script under Bash may differ, and the difference is evidence, not noise.

**Blocked by:** 05, 06, 10

**Status:** blocked

**Kind:** behavior

- [ ] Red first: `init --kind source <dir> --language shell` or `--language powershell` records the language in `config.toml`, and each scenario records its interpreter (`sh`, `bash` or `pwsh`); an unknown language is rejected with exit 2 and lists the v0 languages.
- [ ] Red first: test-suite capture on the fixture turns each passing original test's observable outcome into a characterisation scenario, and a faithful Rust candidate that differs on one of them fails V4 with the diff.
- [ ] Red first: with the original's toolchain missing (fake probe), V4 and V6 are `unarmed` with the reason `original toolchain not found`, never `pass`.
- [ ] The faithful unit's receipt records `strategy: agent` and the characterisation scenario count (the source language lives in `.crabify/config.toml`), and its unsafe count is the ratchet baseline.
