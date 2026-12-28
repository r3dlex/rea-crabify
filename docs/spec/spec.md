# crabify v0 specification

- **Status:** draft for the first spec PR (branch `spec/crabify-v0`)
- **Repo:** `r3dlex/rea-crabify` · **crate and binary:** `crabify` · **licence:** MIT
- **Owner:** André Burgstahler (r3dlex) · **Merges:** André, or an agent acting as the review identity under `docs/agents/review-identity.md`
- **Date:** 2026-12-07 (Europe/Berlin)

> One-line pitch: *crabify turns working software, source or specs into idiomatic Rust, and proves it still behaves the same.*

crabify is modelled on [SebastianElvis/rustify](https://github.com/SebastianElvis/rustify)
(a set of agent skills that rebuild a program in Rust) and **builds on top of**
[morluto/rea](https://github.com/morluto/rea) (a reverse-engineering MCP server and CLI),
which it uses as its evidence engine. It is a clean reimplementation: no rustify
file is copied, and rea is called, never ported or bundled (ADR 0001, 0004, 0006).

---

## 1. Problem

Teams want to move working software to Rust for memory safety and maintainability,
but the existing options each cover one piece:

- **c2rust** produces faithful but `unsafe`, unidiomatic Rust, for C only, and leaves the
  idiomatic step to "a human, an LLM, a deterministic tool or a combination".
- **rea** gives an agent excellent evidence about a target (binaries, process captures,
  evidence records) but does not translate anything.
- **rustify** shows that a set of agent skills can rebuild a whole product in Rust from
  binary evidence, but it takes binaries only, has no human approval gate on the
  recovered spec, no faithful stage (its own issue #2), CLI-level comparison only,
  no fuzzing at library level, no per-unit receipts, no unsafe ratchet, and its
  helpers are Python.
- LLM-only rewrites are fast but their claims of equivalence are rarely backed by
  anything an engineer can re-run.

**crabify closes the gap**: a harness-neutral set of agent skills plus a Rust helper
binary that runs the whole loop (capture → approved spec → faithful → idiomatic →
differential verification → receipt) and only accepts a unit when it can show,
with re-runnable evidence, what was tested and what is still open.

## 2. Users and jobs

| User | Job to be done |
|---|---|
| **Maintainer of a C/C++ tool or library** | Port module by module to safe Rust behind the existing tests, with a rollback path (FFI strangler) |
| **Engineer with a working binary and no usable source** (legacy, lost source, vendor tool they are licensed to analyse) | Recover a spec from rea's evidence, approve it, rebuild in Rust, prove parity on recorded scenarios |
| **Team with a written specification** (RFC, protocol doc, EARS requirements) | Turn the spec into tests first, then an idiomatic Rust implementation |
| **Agent operator** (Claude Code, Codex, Antigravity, OpenCode, Grok Build/Cursor) | Install one plugin and drive the flow from their usual harness |
| **Reviewer / auditor** | Read a per-unit receipt and re-run every claimed check |

Non-users in v0: people who want a one-click whole-product rewrite with no review;
people targeting software they have no right to analyse (§12.3).

## 3. Product shape

crabify ships as **two parts from one repo**:

1. **Agent skills** (the product's brain), written once in the Agent Skills format
   (`skills/<name>/SKILL.md`) and packaged as a plugin for every supported harness (§10).
   The skills tell the agent *what to do and in which order*; they never claim a check
   passed without calling the helper that checks it.
2. **The `crabify` crate and binary** (the product's hands), 100% Rust. It does the
   deterministic work rustify does in Python, plus what rustify lacks:
   project state and ledger, scenario capture and replay, output comparison,
   differential fuzzing, parity and traceability, the unsafe ratchet, the approval
   record, receipts, adapters to external engines, and an optional small MCP server
   that exposes those helpers to the agent (§9).

The LLM work (reading evidence, drafting the spec, writing Rust) happens in the
user's own harness with the user's own model. **crabify contains no model SDK and
makes no network call to a model provider.**

### 3.1 rea is the evidence engine (ADR 0004)

rea is a **required runtime dependency for every input kind** (`source`, `binary`,
`spec`):

- crabify talks to rea as an **MCP client** (`rmcp`, stdio, spawning the pinned
  `rea` / `npx -y rea-agents@<pin> mcp`) or, as a fallback, through rea's CLI as a
  subprocess. It never embeds, vendors or ports rea.
- **Every `crabify` command except `--version` and `--help` requires rea and Node 22+.**
  Before doing any work, crabify checks that rea (in the supported range) and Node 22+
  are present. If either is missing it exits with code 3 and a message that names the
  install command (`npx rea-agents setup`) and links the manual. `--version` and
  `--help` still work, so the user can identify the binary and read the hint.
- crabify's own code stays 100% Rust; rea (a Node app) is only ever a separate process
  reached over MCP or its CLI.
- Each rea result crabify consumes is stored as an **evidence reference**
  (`rea` evidence id + bundle digest + rea version) and is linked from the unit receipt.
- crabify borrows rea's *patterns* (process capture, authenticated evidence records,
  observations vs inferences vs unknowns, reconstruction obligation ledger) and
  implements its own small Rust equivalents for offline scenario replay
  (POSIX process capture for source/spec inputs). These do not replace rea and do not
  lift the requirement above.
- Supported rea range for v0: `>=7.0.0, <8` (tested pin recorded in `crabify doctor`).

### 3.2 Other optional external tools (ADR 0005)

All are user-installed, detected at runtime, invoked by subprocess or MCP, never bundled:

| Tool | Used for | When missing |
|---|---|---|
| `c2rust` (BSD-3) | faithful stage for C sources (`c2rust transpile`) | faithful stage falls back to agent-written faithful Rust; gate records `unarmed: c2rust not found` |
| Ghidra headless / IDA / Hopper (through rea) | decompilation evidence for binaries | rea reports the limitation; spec marks the affected behaviour as `unknown` |
| `cargo-fuzz` + nightly, `cargo-miri`, `kani` | fuzz, UB and model-checking gates | gate is `unarmed` with the reason; verdict policy decides (§8) |
| `cargo-geiger` | cross-check of the unsafe count | crabify's own `syn`-based counter is authoritative |

## 4. Inputs

| Input kind | What the user provides | rea | Spec source |
|---|---|---|---|
| `source` | a source tree in a v0 source language (§4.1) and a way to build and run it | **required** | agent drafts EARS requirements from code + tests + captures |
| `binary` | an executable or library the user is entitled to analyse | **required** | agent drafts EARS from rea evidence + captures |
| `spec` | a written specification (Markdown/RFC/EARS) and, optionally, a reference implementation | **required** | the given spec, normalised to EARS and linted |

Binaries: ELF and Mach-O on Linux/macOS (whatever rea supports there). Windows hosts
are out of scope for v0 (rea process capture is POSIX-only too).

### 4.1 v0 source languages (ADR 0017)

André decided the v0 source languages on 2026-12-07: **TypeScript, JavaScript, Python,
C, C++, Go, Java, C#, Ruby, Shell script (POSIX sh and Bash) and PowerShell**, plus
**binaries** via rea. **Elixir and Erlang** are candidates for after v0.

All languages share the pipeline (§5) and the gates (§8). They differ only in stage 1,
the faithful stage:

| Source language | Stage 1 (faithful) | Differential oracle | Ticket |
|---|---|---|---|
| C | mechanical: `c2rust transpile` (optional, user-installed); else agent-written faithful Rust | the C program (subprocess or FFI) | 10 |
| C++ | behavioural-capture faithful stage; c2rust does not support C++. Candidate optional tool: Cpp2Rust (MIT), user-installed, not adopted for v0 | the C++ program | 21 |
| TypeScript, JavaScript | behavioural-capture faithful stage (shared strategy) | the original under `node` | 19 |
| Python | behavioural-capture faithful stage | the original under `python` | 20 |
| Go | behavioural-capture faithful stage | the Go binary or `go test` | 22 |
| Java | behavioural-capture faithful stage | the JVM | 23 |
| C# | behavioural-capture faithful stage | the original under `dotnet` | 24 |
| Ruby | behavioural-capture faithful stage | the original under `ruby` | 25 |
| Shell script (POSIX sh, Bash), PowerShell | behavioural-capture faithful stage at script level (shared strategy); each scenario records its interpreter (`sh`, `bash`, `pwsh`) | the script under that interpreter | 26 |
| Binary (any language) | no source to translate: the agent rebuilds from rea's evidence and captures | the binary, through rea capture and subprocess replay | 05, 06 |

**Behavioural-capture faithful stage.** For every v0 source language other than C, v0
does not require or bundle a mechanical source-to-Rust transpiler. Stage 1 builds a
behavioural baseline instead:

1. **Golden I/O:** run the original on scenarios and record argv, environment
   (allowlist), stdin, files, exit code, stdout and stderr (§6, ticket 05).
2. **Test-suite capture:** run the original project's own test suite with its native
   runner (for example `node --test`/Jest/Vitest, `pytest`, `go test`, JUnit,
   `dotnet test`, RSpec/minitest, bats, Pester) and turn the observable outcomes into
   characterisation scenarios; assertions that cannot be observed from outside become
   requirements with evidence, not replay scenarios.
3. **Faithful Rust, tests first:** the recorded scenarios and characterisation tests go
   red before code; the agent writes Rust that passes them. This is the faithful unit:
   faithful to observed behaviour, not necessarily line-by-line. Its unsafe count is
   the ratchet baseline.
4. **Idiomatic slices** then refactor it under the same tests (§5.1).

The original's language toolchain is user-installed and optional. If it is missing, the
original cannot be run, so V4 and V6 are `unarmed` with the reason, never `pass`.

## 5. Pipeline

Each phase is one skill. Each phase ends with a helper call that writes state into
`.crabify/` and fails closed. A phase never starts while the previous one's gate is
not `pass`.

```
probe ──► spec ──► [APPROVAL] ──► design ──► plan ──► faithful ──► idiomatic ──► validate ──► receipt
  │         │                                   │        │             │             │
 rea +    EARS +                              units +  c2rust or     slices +     compare + proptest
 capture  ledger                              order    agent, tests  repair loop  + fuzz + ratchet
                                                       first         tests first  + parity
```

| # | Skill | Does | Helper calls | Exit gate |
|---|---|---|---|---|
| 1 | `crabify-probe` | Identify the target, licence and authorisation basis; record behaviour: run the original on scenarios (rea process capture for binaries, crabify capture otherwise); collect rea evidence | `crabify init`, `crabify doctor`, `crabify capture run/import-rea`, `crabify evidence add` | scenarios recorded, licence + authorisation recorded |
| 2 | `crabify-spec` | Draft EARS requirements, each linked to evidence (observation / inference / unknown); build the obligation ledger | `crabify spec lint`, `crabify ledger` | EARS lint clean; every requirement has evidence or is marked `unknown` |
| — | **human approval** | A named human approves the spec at an exact hash | `crabify approve` | approval record matches the current spec hash (ADR 0010) |
| 3 | `crabify-design` | Choose crate layout, public API, error model, FFI boundary (strangler) | `crabify ledger` | design doc links every requirement to a planned item |
| 4 | `crabify-plan` | Split into **units** (a module/function group with a stable interface), dependency-ordered, risk-ordered; walking skeleton first | `crabify plan` | unit graph acyclic; every requirement owned by ≥1 unit |
| 5 | `crabify-faithful` | Stage 1: faithful Rust per unit. C: `c2rust transpile` when available; else agent-written line-faithful Rust. Other v0 source languages: behavioural-capture faithful stage (§4.1). Tests first: unit's scenarios + generated characterisation tests go red before code | `crabify translate c2rust`, `crabify compare` | unit compiles; differential replay equal; unsafe count recorded as the ratchet baseline |
| 6 | `crabify-idiomatic` | Stage 2: idiomatic slices on top of the faithful unit (ownership, `Result`, iterators, no raw pointers), one slice at a time, with a bounded repair loop (compiler → tests → clippy → discrepancy → unsafe feedback) | `crabify compare`, `crabify ratchet`, `crabify fuzz` | after each slice: compiles, clippy `-D warnings`, differential equal, unsafe count ≤ previous |
| 7 | `crabify-validate` | Full verification of the unit: replay all scenarios, proptest, differential fuzz against the original, optional miri/kani, parity/traceability | `crabify compare`, `crabify fuzz`, `crabify parity`, `crabify ratchet` | §8 verdict policy |
| 8 | (helper) | Write and sign off the unit receipt | `crabify receipt build/verify` | receipt validates against `crabify.unit-receipt/1` |

The orchestrator skill `crabify` reads `.crabify/state.json`, tells the agent which phase
is next, and refuses to skip phases.

### 5.1 Faithful then idiomatic (ADR 0011)

The faithful stage exists so that the idiomatic stage is a *refactor under tests*,
not a rewrite from scratch. The faithful unit is kept as the reference until the
idiomatic unit passes the same gates; then it is deleted, and the receipt records
both digests. For spec inputs with no original code there is no faithful stage:
the "original" for differential testing is the reference implementation if given,
else the approved spec's executable examples (and the receipt says so).

### 5.2 Repair loop ceilings

The idiomatic loop is bounded and fails closed: default 8 repair iterations per
slice and a wall-clock ceiling per slice (configurable in `.crabify/config.toml`).
Hitting a ceiling stops the loop with a `blocked` unit status and a summary of the
last failing feedback for the human; it never relaxes a gate.

### 5.3 FFI strangler (optional per unit)

For source inputs the design may keep the original program running and swap units
behind a C ABI (`cbindgen`), so the original's own test suite runs against the mixed
binary. The receipt records which units are swapped. This is opt-in per unit.

## 6. Project state (`.crabify/`)

Created by `crabify init` in the target workspace (not in the crabify repo):

```
.crabify/
  config.toml            # input kind, source language (§4.1), original command, engines, ceilings, gate policy
  state.json             # current phase per unit; written only by crabify
  authorisation.toml     # basis for lawful analysis (§12.3), licence of the input
  evidence/              # evidence refs: rea ids + digests, crabify captures
  scenarios/<id>/        # recorded runs: argv, env allowlist, stdin, files in/out, exit, stdout, stderr
  spec/requirements.md   # EARS requirements with ids REQ-NNN
  spec/approval.json     # who, when, spec sha256, statement
  ledger.json            # obligation ledger: REQ -> evidence -> unit -> tests -> impl items
  plan.json              # unit graph
  receipts/<unit>.json   # crabify.unit-receipt/1
  cache/                 # ignored by git
```

Everything except `cache/` is meant to be committed in the target repo so reviewers can
re-run checks. State files are JSON or TOML (no YAML: `serde_yaml` is deprecated).

## 7. Per-unit receipt (`crabify.unit-receipt/1`, ADR 0008)

One receipt per converted unit. The reviewed schema is
[unit-receipt.v1.schema.json](unit-receipt.v1.schema.json). Receipts are canonical JSON
(RFC 8785 style: sorted keys, no insignificant whitespace) and carry their own sha256
in a detached `receipts/<unit>.json.sha256`.

Required fields:

| Field | Meaning |
|---|---|
| `schema` | const `crabify.unit-receipt/1` |
| `unit` | `{ id, title, requirements: [REQ-…] }` |
| `original` | `{ kind: source\|binary\|spec, path, sha256, licence (SPDX or "unknown"), build_cmd?, run_cmd? }` |
| `authorisation` | `{ basis: own-code\|licensed\|open-source\|interoperability\|research\|other, statement, recorded_by }` |
| `evidence` | list of `{ source: rea\|crabify-capture\|spec, id, digest, tool, tool_version }` (rea evidence ids are linked here) |
| `spec` | `{ sha256, approval: { by, at, statement } }` |
| `translation` | `{ stages: [ { stage: faithful\|idiomatic, strategy: c2rust\|agent\|spec-driven, tool, tool_version, model?, harness?, output_sha256 } ] }` |
| `gates` | list of `{ gate, status: pass\|fail\|n/a\|unarmed, reason?, durationMs?, details }` |
| `verification` | `{ scenarios: {total, passed}, proptest: {cases, seed}, fuzz: {engine, iterations, duration_s, divergences, corpus_digest}, unsafe: {baseline, current} }` |
| `rust` | `{ crate, version, digest (sha256 of the unit's source files), toolchain }` |
| `limitations` | free-text list: what was **not** tested; always present, may not be empty for `binary` inputs |
| `verdict` | `pass\|fail` |
| `createdAt` | strict ISO 8601 with offset |

Optional: `superman` (hash of the superman receipt of the PR that landed the unit),
`ffi` (strangler swap status), `previous` (sha256 of the unit's prior receipt, forming a chain).

Field names reuse superman's receipt vocabulary where they fit (`results`-style gate
entries with `pass/n/a/unarmed/fail`) so superman can later check crabify receipts.

## 8. Verification gates and verdict policy (ADR 0009)

| Gate | Check | Required for `pass` |
|---|---|---|
| `V1 spec-approved` | `approval.json` matches the current `spec/requirements.md` sha256 | always |
| `V2 build` | `cargo build` of the unit's crate | always |
| `V3 lint` | `cargo fmt --check`, `cargo clippy -- -D warnings` | always |
| `V4 differential-replay` | every recorded scenario replays with equal exit code, stdout, stderr and files (after declared normalisers only, e.g. timestamps) | always (n/a only for spec inputs with no reference) |
| `V5 property` | generated `proptest` properties derived from requirements; seed recorded | always for library units; n/a for pure CLI glue |
| `V6 differential-fuzz` | `cargo-fuzz`/`bolero` harness feeding the same input to original (via FFI or subprocess) and candidate; zero divergences within budget | required when an original is executable; else `n/a` |
| `V7 unsafe-ratchet` | `unsafe` count (blocks, fns, impls, extern) ≤ previous receipt; idiomatic stage target 0 outside the declared FFI module | always |
| `V8 parity` | every approved REQ maps to ≥1 passing test and ≥1 implementation item in the ledger | always |
| `V9 licence` | input licence recorded; GPL-family input forces the output crate's licence field to match or the gate fails | always |
| `V10 miri` | `cargo miri test` on the unit | optional (`unarmed` if not installed) |
| `V11 kani` | proofs for functions marked `#[crabify::prove]` in the design | optional |

Verdict: `pass` only if no gate is `fail` and no **required** gate is `unarmed`. There
are no waivers: a gate cannot be marked pass by hand. Tests give finite evidence,
not proof; receipts must say what was not tested (`limitations`).

## 9. MCP server (`crabify mcp`, optional)

A small `rmcp` server exposing the helpers as tools so the agent does not need shell
access to call them: `crabify_status`, `crabify_capture`, `crabify_compare`,
`crabify_fuzz`, `crabify_parity`, `crabify_ratchet`, `crabify_receipt`,
`crabify_ledger`. It does **not** expose `approve` (the approval gate is human-only,
CLI-only, interactive TTY required).

- Default transport: **stdio**.
- Optional Streamable HTTP (`--http 127.0.0.1:<port>`): binds loopback only by default,
  **validates the `Host` header on every request and answers 403 for an invalid host**
  (SEP-3609, DNS-rebinding protection), validates `Origin` when present, and requires a
  per-session bearer token printed on start. Non-loopback binds need
  `--allow-non-loopback` and still require the token.
- The same helper code backs CLI and MCP; the MCP layer is a thin adapter.

crabify is also an MCP **client** of rea (§3.1). The client never forwards rea's
tools to the agent; the agent talks to rea directly through rea's own plugin.

## 10. Harness support and packaging (ADR 0007)

One skills source (`skills/`) and one manifest config (`plugins.toml`) feed
`cargo xtask plugins`, which generates and commits every harness package under
`plugins/`. CI runs `cargo xtask plugins --check` and fails on drift.

| Harness | Generated package | MCP stanza |
|---|---|---|
| Claude Code | `plugins/claude/.claude-plugin/plugin.json`, `marketplace.json`, `.mcp.json`, `skills/` | `{"command":"crabify","args":["mcp"]}` |
| Codex | Agent Plugins 1.0.0 root `plugin.json` + `mcp.json` (with `type: stdio`), `extensions.com.openai` interface data; `.agents/plugins/marketplace.json` | same |
| Grok Build (formerly Cursor) | Agent Plugins layout plus `.cursor-plugin/plugin.json` (rules, commands) and `mcp.json` | same |
| Antigravity | `.antigravity-plugin/plugin.json` + `mcp_config.json` + `skills/` (`agy plugin install https://github.com/r3dlex/rea-crabify`) | same |
| OpenCode | skills under `.opencode/skills/` (or `.agents/skills`) + an `opencode.jsonc` snippet with `mcp.servers.crabify` (`type: local`, `command` array). No JS plugin (OpenCode plugins must be JS/TS; ADR 0001) | same |
| MCP Registry | `server.json` with `registryType: "cargo"`, identifier `crabify`; crate README carries a visible `mcp-name: io.github.r3dlex/crabify` line | stdio |

Install story for every harness: `cargo install crabify --locked` (or a prebuilt binary
from the GitHub release), `npx rea-agents setup` (required: rea and Node 22+ for every input kind, §3.1),
then the harness's plugin install command. `crabify doctor` checks all three.

Skills follow the Agent Skills spec (name = directory, description ≤ 1024 chars,
body < 500 lines, Antigravity's 24 KB preload ceiling respected). Planned skills:
`crabify` (orchestrator), `crabify-probe`, `crabify-spec`, `crabify-design`,
`crabify-plan`, `crabify-faithful`, `crabify-idiomatic`, `crabify-validate`.
All skill text is written fresh for crabify (ADR 0006).

## 11. CLI surface

See [cli.md](cli.md) for the full contract. Summary:

```
crabify --version | --help
crabify init [--kind source|binary|spec] <path> [--run '<cmd>'] [--build '<cmd>']
crabify doctor [--json]                      # toolchain, rea, c2rust, fuzz, miri, kani, harness registrations
crabify engine status|probe                  # rea connection (MCP or CLI) and version check
crabify capture run <scenario.toml>... | import-rea <evidence-id>...
crabify evidence add|list
crabify spec lint
crabify approve                              # human only; interactive TTY; records name + spec sha256
crabify ledger [check|show]
crabify plan [check|show]
crabify translate c2rust <unit>
crabify compare <unit> [--scenario <id>]
crabify fuzz <unit> [--budget 10m|1e6]
crabify ratchet <unit>
crabify parity [<unit>]
crabify receipt build|verify <unit>
crabify mcp [--http 127.0.0.1:<port>]
```

Global: `--json` for machine output, `-C <dir>` for the project root. Exit codes:
`0` pass, `1` gate failed, `2` usage error, `3` tool or engine error (e.g. rea missing
for a binary input), `4` a required gate is unarmed.

## 12. Security, sandboxing and lawful use

### 12.1 Running untrusted originals

Capture, replay and fuzz run the original program, which may be hostile. crabify:
- runs originals in a fresh temp working directory with an **environment allowlist**
  (no inherited secrets; `HOME` points into the temp dir);
- applies rlimits (CPU, memory, file size, process count) and a wall-clock timeout;
- on Linux, uses a no-network namespace when unprivileged user namespaces are available,
  else warns and records `sandbox: degraded` in the receipt; on macOS records `sandbox: rlimits-only`;
- never runs an original as root (refuses unless `--i-know-this-runs-as-root`);
- documents running inside a container/VM for untrusted binaries (manual).

### 12.2 MCP and supply chain

- MCP HTTP transport: Host validation (SEP-3609), loopback default, bearer token (§9).
- No model credentials ever pass through crabify.
- External tools are found on `PATH` or configured paths; crabify logs the exact binary
  path and version into the receipt, and never downloads tools itself (no curl-to-shell).
  `npx rea-agents setup` is documented as a user step, with the rea version pin.
- CI: `cargo-deny` (licences, advisories, bans, sources), Trivy filesystem scan, gitleaks
  secret scan, all actions pinned by SHA (ADR 0012).

### 12.3 Lawful use (ADR 0015)

crabify is for software the user has the right to analyse and rebuild: their own code,
open-source code under its licence, or software whose licence or local law permits
reverse engineering (for example interoperability). `crabify init` requires an
authorisation basis and records it in every receipt. crabify will not help circumvent
DRM, licence checks or anti-cheat, or reproduce protected assets. Licence propagation:
translating GPL code produces a GPL derivative, and gate V9 enforces that the output
crate's licence reflects it. See [DISCLAIMER.md](../../DISCLAIMER.md). Not legal advice.

## 13. Licensing and attribution (ADR 0006)

- crabify's own code and text: MIT, © André Burgstahler (r3dlex).
- rea (MIT, © 2026 morluto) and rustify (Apache-2.0, Runchao Han) are credited in the
  README and THIRD_PARTY_NOTICES. Their names describe lineage only; crabify does not
  use "REA" or "Rustify" as its product name.
- No file is copied from rustify (so no Apache-2.0 file-level duties), none from rea.
- No GPL/AGPL/LGPL crates (e.g. no `unicorn-engine`) and no GPL test data; `cargo-deny`
  enforces the licence allowlist. `libfuzzer-sys` (adds NCSA) is allowed for fuzz targets only.

## 14. How crabify itself is built (ADR 0016)

crabify is developed through **r3dlex/superman** and Matt Pocock's skills:
`to-spec` → this spec PR (spec, ADRs **and** Archgate rules land together, before any
code) → `to-tickets` → per ticket: `tdd` (red test first) → `implement` → `code-review`
→ PR → merged by André, or an agent acting as the review identity under
`docs/agents/review-identity.md`. See [flow.md](flow.md). All specs, tickets and
research notes live in this repo.

## 15. CI and release (ADR 0012, 0013)

- `ci.yml` on the self-hosted runner (repo-scoped registration on André's box, the
  same machine as `ned-box-runner-1`): fmt, clippy `-D warnings`, test, `cargo-deny`,
  Trivy fs scan, gitleaks, `cargo publish --dry-run`, `cargo xtask plugins --check`
  (from ticket 07), Archgate check. Pull requests from forks run on a GitHub-hosted
  runner instead, never on the self-hosted one.
- `release.yml` on tag `v*`: re-runs the checks, then publishes `crabify` to crates.io
  with the `CARGO_REGISTRY_TOKEN` repo secret, from a protected `release` environment
  that requires André's approval. After the first publish, migrate to crates.io
  Trusted Publishing (OIDC) and delete the token (open question Q5).

## 16. Milestones

| Milestone | Content | Tickets |
|---|---|---|
| **M0 spec** | This PR: spec, ADRs + Archgate rules, tickets, research, skeleton, CI | — |
| **M1 ship the name** | CI green on the runner; `crabify 0.0.x` on crates.io (`cargo install crabify` works) | 01 |
| **M2 tracer bullet** | init + doctor + rea detection + capture + compare + receipt, end to end on a toy C program ported by hand | 02–06 |
| **M3 harnesses** | orchestrator + probe/spec skills, generated plugins for all five harnesses, MCP server | 07, 15 |
| **M4 governed spec** | EARS lint, ledger, human approval gate, plan | 08, 09 |
| **M5 two stages** | c2rust faithful adapter, behavioural-capture faithful stage per v0 source language, idiomatic slice loop with ceilings, unsafe ratchet | 10–12, 19–26 |
| **M6 real verification** | proptest generation, differential fuzz, parity gate, optional miri/kani | 13, 14, 16 |
| **M7 0.1.0** | user manual (mdBook), worked examples, MCP Registry entry, release 0.1.0 | 17, 18 |

## 17. Non-goals for v0

- Porting rea (or any part of its ~234-tool analysis app) to Rust.
- A built-in decompiler, emulator or disassembler UI.
- Calling model APIs directly; hosting; telemetry.
- Windows hosts; C++ via c2rust; whole-product "one click" conversion without review.
- Elixir and Erlang sources (candidates after v0, §4.1).
- An OpenCode JS plugin (skills + MCP config instead).

## 18. Open questions for André

1. **rea as a hard requirement?** **Resolved 2026-12-07 (relayed through another agent;
   André to confirm in this PR review):** rea is required at runtime for every input
   kind; crabify refuses to start without rea and Node 22+ and points to
   `npx rea-agents setup` (§3.1, ADR 0004).
2. **"Fully Rust" and dev tooling:** the shipped crate is 100% Rust. Archgate rules
   (`.rules.ts`) and superman are TypeScript/Deno *development* tools, not shipped.
   Acceptable, or should the rules be re-expressed as `cargo xtask check-rules`?
3. **MIT only, or `MIT OR Apache-2.0`** (Rust ecosystem norm)? Draft: MIT only, as decided.
4. **Name lineage:** the repo name embeds "rea". Ask morluto before using it beyond
   attribution? Draft: no contact; attribution only.
5. **Trusted Publishing:** move to crates.io OIDC after the first token-based publish and
   revoke `CARGO_REGISTRY_TOKEN`? Draft: yes.
6. **Self-hosted runner:** **Resolved 2026-12-07:** André approved a dedicated
   repo-scoped runner registration for `r3dlex/rea-crabify` on the box
   (`ned-box-runner-crabify-1`, next to `ned-box-runner-1`). Fork PRs always go to
   hosted runners.
7. **First published version:** `0.0.1` right after the spec PR merges (claims the name,
   only `--version`), or wait for M2's tracer bullet as `0.1.0-alpha.1`?
8. **Source languages beyond C in v0:** **Resolved 2026-12-07:** TypeScript, JavaScript,
   Python, C, C++, Go, Java, C#, Ruby, Shell script (POSIX sh and Bash) and PowerShell,
   plus binaries via rea; Elixir and Erlang are candidates after v0 (§4.1, ADR 0017).
9. **Superman adoption:** run `superman init` in this repo once superman supports Rust
   (its ticket 17 Rust provider is still blocked), or use only superman's flow by hand?

## 19. Glossary

- **Unit**: the smallest piece converted and receipted on its own (module or function group).
- **Slice**: one idiomatic refactor step inside a unit, gated before the next.
- **Scenario**: one recorded run of the original (inputs and observed outputs).
- **Evidence**: an observation, inference or unknown with its source (rea id or capture).
- **EARS**: Easy Approach to Requirements Syntax ("When <trigger>, the <system> shall <response>").
- **Unarmed**: a gate that could not run (tool missing) and says why; never a pass.
