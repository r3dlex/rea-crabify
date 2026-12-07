# Third-party notices and acknowledgements

crabify's own code and documentation are MIT licensed (see [LICENSE](LICENSE)).

## Projects crabify builds on (no code or text copied)

| Project | Licence | Relationship |
|---|---|---|
| [morluto/rea](https://github.com/morluto/rea) | MIT, Copyright (c) 2026 morluto | External evidence engine, called over MCP or its CLI; never bundled. Ideas borrowed: process capture, evidence records, reconstruction obligation ledger. |
| [SebastianElvis/rustify](https://github.com/SebastianElvis/rustify) | Apache-2.0, author Runchao Han | Design inspiration: a skills-driven rebuild of software in Rust. crabify's skills and helpers are written from scratch; no rustify file is included, so no Apache-2.0 file notices apply. |
| [immunant/c2rust](https://github.com/immunant/c2rust) | BSD-3-Clause | Optional external tool for the faithful stage, user-installed. |

If a future change copies any third-party file, this document will list it with its licence
text, copyright and the changes made, and the file will carry an SPDX header.

## Rust dependencies

The published crate currently has no dependencies. As dependencies are added, their
licences are checked by `cargo deny` (allowlist in [deny.toml](deny.toml)), and a generated
list will be added here before 0.1.0.

## External tools invoked at runtime

rea (Node.js; required at runtime for every input kind, ADR 0004), Ghidra, IDA, Hopper,
c2rust, cargo-fuzz/libFuzzer, miri, kani and cargo-geiger are installed by the user and
keep their own licences. crabify does not redistribute them. The toolchains that build
and run an original in a v0 source language (spec §4.1) are likewise user-installed.
