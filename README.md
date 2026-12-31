# crabify

**Turn working software, source or specs into idiomatic Rust, and prove it still behaves the same.**

[![CI](https://github.com/r3dlex/rea-crabify/actions/workflows/ci.yml/badge.svg)](https://github.com/r3dlex/rea-crabify/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/crabify.svg)](https://crates.io/crates/crabify)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

> **Status: v0 implementation in progress.** The reviewed spec, decisions and tickets live
> here, and the crate now implements the CLI frame and `crabify init` (ticket 02) plus unit
> receipts and `crabify receipt verify` (ticket 04). See the [tickets](docs/tickets/) for
> what is implemented.

crabify is a set of **agent skills** for your coding agent (Claude Code, Codex,
Antigravity, OpenCode, Grok Build/Cursor) plus a **Rust helper binary**, `crabify`, that
does the deterministic work: capture how the original behaves, keep the requirements
ledger, compare outputs, fuzz the original against the Rust candidate, ratchet `unsafe`
down, and write a **receipt per converted unit** that anyone can re-check.

It **builds on top of [rea](https://github.com/morluto/rea)**, which captures behaviour and
evidence from the original program, and it is **modelled on
[rustify](https://github.com/SebastianElvis/rustify)**'s skills-driven rebuild, adding what
rustify does not have yet: a human approval gate on the recovered spec, a faithful stage
(c2rust for C) before idiomatic slices, real differential and fuzz testing, an unsafe
ratchet and per-unit receipts.

crabify does not promise magic. A unit is accepted only when it matches the original on
the recorded scenarios, property tests and fuzzing, and every receipt says what was **not**
tested.

## How it works

```
probe ─► spec ─► human approval ─► design ─► plan ─► faithful ─► idiomatic ─► validate ─► receipt
(rea +   (EARS +                            (units)  (c2rust or  (slices +    (replay + proptest +
capture)  ledger)                                     agent)      repair loop) fuzz + ratchet + parity)
```

See the [spec](docs/spec/spec.md) for the full pipeline, gates and receipt schema.

## Inputs (v0)

- **Source**, in TypeScript, JavaScript, Python, C, C++, Go, Java, C#, Ruby, Shell script
  (POSIX sh and Bash) or PowerShell. C gets a mechanical faithful stage (c2rust); the
  other languages use a behavioural-capture faithful stage built from golden I/O and the
  original's own test suite ([spec §4.1](docs/spec/spec.md#41-v0-source-languages-adr-0017)).
  Elixir and Erlang are candidates for after v0.
- **Binaries**, through rea.
- **Specifications** (Markdown/RFC/EARS).

rea (and Node 22+) is a required runtime dependency for every input kind: crabify
refuses to start without it and tells you to run `npx rea-agents setup`. crabify itself
stays 100% Rust and calls rea over MCP or its CLI.

## Install (planned, v0)

```sh
cargo install crabify --locked        # the helper binary (100% Rust)
npx rea-agents setup                  # rea + Node 22+: required for every input kind
crabify doctor                        # checks Rust, rea, c2rust, cargo-fuzz, miri, kani, plugins
```

Then install the plugin for your harness:

| Harness | Install |
|---|---|
| Claude Code | `/plugin marketplace add r3dlex/rea-crabify` then `/plugin install crabify@rea-crabify` |
| Codex | `codex plugin marketplace add r3dlex/rea-crabify` |
| Grok Build (Cursor) | from the marketplace, or add the repo as a plugin source |
| Antigravity | `agy plugin install https://github.com/r3dlex/rea-crabify` |
| OpenCode | copy `plugins/opencode/` skills and the `mcp.servers.crabify` snippet into `opencode.jsonc` |

Every harness gets the same skills and the same MCP server (`crabify mcp`).

## User manual (outline)

The full manual will live in `docs/manual/` (mdBook, ticket 17):

1. **Introduction**: what crabify is and is not; lineage (rea, rustify, c2rust)
2. **Installation**: crabify, rea, optional tools (c2rust, cargo-fuzz, miri, kani)
3. **Harness setup**: Claude Code, Codex, Grok Build, Antigravity, OpenCode
4. **Quick start**: port `examples/toy-wc` (C) end to end
5. **Input kinds**: source (v0 languages), binary (via rea), specification
6. **The pipeline**: probe, spec, approval, design, plan, faithful, idiomatic, validate
7. **Scenarios and capture**: writing scenarios, importing rea captures, sandboxing
8. **Verification gates** V1–V11 and the verdict policy
9. **Receipts**: schema, verifying a receipt, chaining, superman integration
10. **CLI reference** ([draft](docs/spec/cli.md)) and **MCP tools**
11. **Configuration**: `.crabify/config.toml`, ceilings, normalisers
12. **Lawful use and licences**: authorisation basis, GPL propagation
13. **Troubleshooting and FAQ**

## Lawful use

Use crabify only on software you have the right to analyse and rebuild. Read
[DISCLAIMER.md](DISCLAIMER.md). Not legal advice.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md).
Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Acknowledgements

- [morluto/rea](https://github.com/morluto/rea) (MIT, © 2026 morluto): the reverse-engineering
  engine crabify builds on and calls; crabify also borrows its evidence and process-capture ideas.
- [SebastianElvis/rustify](https://github.com/SebastianElvis/rustify) (Apache-2.0, Runchao Han):
  the skills-driven rebuild that crabify is modelled on. crabify is a clean reimplementation;
  no rustify file is copied.
- [immunant/c2rust](https://github.com/immunant/c2rust) (BSD-3-Clause), research such as
  C2SaferRust, VERT, Syzygy and SmartC2Rust, and Google's giflib differential-fuzzing work.

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). "REA" and "Rustify" are the names of
their respective projects; crabify is not affiliated with or endorsed by them.

## License

MIT © André Burgstahler (r3dlex). See [LICENSE](LICENSE).
