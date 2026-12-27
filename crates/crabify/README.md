# crabify

Turn working software, source or specs into idiomatic Rust, and prove it still behaves the same.

`crabify` is the Rust helper binary behind the crabify agent skills: scenario capture,
differential replay and fuzzing, unsafe ratchet, requirements ledger, human approval
gate and per-unit receipts. It builds on [rea](https://github.com/morluto/rea) as its
evidence engine and is modelled on [rustify](https://github.com/SebastianElvis/rustify).

**Status:** v0 spec phase; this release only answers `--version` and `--help`.

See the repository for the spec, roadmap and manual: <https://github.com/r3dlex/rea-crabify>

Use only on software you have the right to analyse. MIT licensed.
