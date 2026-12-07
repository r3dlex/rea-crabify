# crabify CLI contract (v0)

Status: reviewed contract. Only `--version` and `--help` exist in the skeleton; each
command below lands through the ticket named in the last column, test first.

## Global behaviour

- `crabify [GLOBAL] <command> [ARGS]`; built with `clap` (ticket 02).
- `-C <dir>`: project root (default: nearest parent with `.crabify/`, else cwd).
- `--json`: one JSON document on stdout; human text goes to stderr. Without it, stdout is human text.
- `--quiet`, `--verbose`.
- No command prompts unless it is `approve`. No command downloads anything.
- **rea and Node 22+ are required (spec §3.1, ADR 0004).** Every command except
  `--version` and `--help` first checks that rea (supported range) and Node 22+ are
  present; if either is missing it exits 3 before any work with
  `rea not found: install with \`npx rea-agents setup\`` (or the matching Node 22 message).
- Exit codes: `0` pass, `1` a gate failed, `2` usage error, `3` tool or engine error
  (missing rea or Node 22+, missing tool, I/O), `4` a required gate is unarmed.

## Commands

| Command | Purpose | Writes | Ticket |
|---|---|---|---|
| `--version`, `--help` | version and help | — | skeleton |
| `init [--kind source\|binary\|spec] <path> [--language LANG] [--run CMD] [--build CMD] [--basis BASIS --statement TEXT]` | create `.crabify/`, record input, source language (spec §4.1), licence guess, authorisation basis | `config.toml`, `authorisation.toml`, `state.json` | 02 |
| `doctor [--json]` | report Rust toolchain, rea (version, MCP reachable) and Node 22+ (both required), the original's language toolchain, c2rust, cargo-fuzz, miri, kani, harness plugin registrations; exit 3 if rea or Node 22+ is missing | — | 03 |
| `engine status` / `engine probe` | connect to rea over MCP (or CLI fallback), list tools, check version range | `evidence/engine.json` | 03 |
| `capture run <scenario.toml>...` | run the original in the sandbox and record a scenario | `scenarios/<id>/` | 05 |
| `capture import-rea <evidence-id>...` | fetch a rea process capture / evidence bundle and convert it to scenarios + evidence refs | `scenarios/`, `evidence/` | 05 |
| `evidence add\|list` | add or list evidence references | `evidence/` | 05 |
| `spec lint` | check EARS syntax, ids, evidence links, `unknown` markers | — | 08 |
| `approve` | interactive, TTY only: show spec hash and summary, ask for name and statement, record approval | `spec/approval.json` | 08 |
| `ledger check\|show` | obligation ledger REQ → evidence → unit → tests → impl | `ledger.json` | 09 |
| `plan check\|show` | unit graph (acyclic, every REQ owned) | `plan.json` | 09 |
| `translate c2rust <unit>` | run `c2rust transpile` for the unit's C files into the faithful crate | unit crate | 10 |
| `compare <unit> [--scenario ID]` | differential replay of scenarios against the candidate | gate result in `cache/` | 06 |
| `ratchet <unit>` | count `unsafe` (syn-based), compare with previous receipt | gate result | 12 |
| `fuzz <unit> [--budget 10m\|1000000]` | generate/run the differential fuzz harness | corpus, gate result | 13 |
| `parity [<unit>]` | every approved REQ has ≥1 passing test and ≥1 impl item | gate result | 14 |
| `receipt build <unit>` / `receipt verify <unit>` | assemble, canonicalise, hash, validate; verify re-checks digests and schema | `receipts/<unit>.json(.sha256)` | 04/06 |
| `mcp [--http 127.0.0.1:PORT] [--allow-non-loopback]` | MCP server over stdio (default) or Streamable HTTP | — | 15 |

## Output contract

Every gate-running command emits, with `--json`:

```json
{ "gate": "V4 differential-replay", "unit": "u-parse", "status": "pass|fail|n/a|unarmed",
  "reason": "…", "durationMs": 1234, "details": { } }
```

and the same structure is what `receipt build` collects.
