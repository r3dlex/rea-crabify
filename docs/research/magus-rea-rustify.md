<!-- Copied from the research scratchpad on 2026-12-07 (Europe/Berlin). A third-party email address was omitted. -->

# rea-crabify research: morluto/rea and SebastianElvis/rustify

Author: Magus. Date: 2026-12-07 (Europe/Berlin, evening). Read-only research for Ayla's `r3dlex/rea-crabify` brief.
Nothing was pushed, published, commented, or opened. Both repos were cloned on the shared box only, never on André's Mac.

**Not legal advice.** Section 1 is a plain-language reading of licence texts. Have a lawyer confirm before the first release.

Conventions: `[inference]` marks my own conclusion, not a fact from a source. "not found" means I looked and did not find it. Berlin time is UTC+1.

## 0. What I examined

| Item | Value |
|---|---|
| rea clone | `/workspace/rea-crabify-research/repos/rea`, shallow (`--depth 50`), HEAD `79239dc34cd778ce10e559e73f963b3813a4f5f2` (2026-12-07 18:56 UTC, `refactor: reuse binary views in raw and APK readers (#17962)`). Version 7.0.0 (`.release-please-manifest.json`). |
| rustify clone | `/workspace/rea-crabify-research/repos/rustify`, HEAD `814777dd96f8c975441a06d950c8b9368e9046c2` (2026-11-12, `The project root is a Cargo workspace with private .rustify/ records (#14)`). Full history is 14 commits. |
| Other raw data | `/workspace/rea-crabify-research/data/` (crates.io API JSON per crate, superman tree and receipt files, Cursor changelog HTML). |
| Method | Read files; no code from either repo was executed. Crates checked live on the crates.io API on 2026-12-07. Harness docs fetched 2026-12-07. |
| Limits | Shallow rea clone: licence history and blame come from the GitHub API, not local git. I read rea's top-level docs, config, plugin files, Frida/process/capture docs and directory structure, not its ~1.6M lines of TypeScript. |

Repo facts (GitHub API, 2026-12-07):
- `morluto/rea`: created 2026-04-14 (first commit `729d3e927`, "betterBinaryMCP - Enhanced MCP server for Hopper Disassembler"), MIT, about 492k stars, pushed today. 45 of the visible 50 commits are by one author (Vincent Koc) [from `git log` in the shallow clone].
- `SebastianElvis/rustify`: created 2026-10-24, Apache-2.0, 5 stars, all 14 commits by "Runchao Han" (email omitted). Maturity is early. [inference]

---

## 1. Licence obligations (MIT + Apache-2.0 into an MIT project)

### 1.1 What the repos actually contain

**rea** (`rea/LICENSE`, commit 6aef5cc is only the shallow boundary; upstream first commit `729d3e927` already MIT). Full text of the licence file:

```
MIT License

Copyright (c) 2026 morluto

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, ...
```

- No `NOTICE` file in rea (`find` for `NOTICE*` outside `node_modules` found only `rea/licenses/ghidra-12.2-NOTICE.txt`, a preserved third-party notice).
- rea carries its own third-party material: `THIRD_PARTY_NOTICES.md` (28 KB) and `licenses/` (about 25 files: Apache-2.0, GPL-3.0, LGPL-2.0, `frida-17.23.2-COPYING.txt` (wxWindows Library Licence 3.1), Ghidra licence and NOTICE, pefile MIT, UF2 MIT, napi-rs MIT, etc.). Its statement: "REA-authored code is licensed under MIT. Third-party material retains its own copyright, license, attribution, and NOTICE requirements." Unicorn (GPL-2.0) is listed as a separately obtained engine.
- Git submodules (`rea/.gitmodules`): jadx-headless-mcp, binwalk, unblob, ghidra-nativeaot, wakaru. Their licences are theirs, not rea's MIT. Do not vendor them.
- `rea/DISCLAIMER.md` is not a licence term but a project policy: it says REA will not support "circumventing DRM, license checks, anti-cheat systems", "copying proprietary software or reproducing its protected code and assets", and similar. A tool whose purpose is to convert software into Rust sits close to the last item. See section 6.

**rustify** (`rustify/LICENSE`, commit `42ae365a2`, 2026-10-28; first added in `235c41c5b`): the unmodified Apache License 2.0 text (11,358 bytes). The appendix still reads `Copyright [yyyy] [name of copyright owner]`, so the file names **no copyright holder**. Copyright attribution has to come from other files: `pyproject.toml` (`authors = [{ name = "Runchao Han" }]`) and `.claude-plugin/plugin.json` (`"author": {"name": "Runchao Han"}`, `"license": "Apache-2.0"`). The README says: "Rustify uses the Apache License 2.0. Some evaluation files derive from upstream test suites. These files keep their upstream licenses."
- **No `NOTICE` file** in rustify (`git ls-files` has none). So Apache-2.0 §4(d) currently has nothing to carry forward.
- Per-track licences inside `eval/open/*/README.md` (these are not Apache-2.0):

| Track | Licence stated in its README |
|---|---|
| base64 (`upstream-vectors.yaml`) | GPL-3.0-or-later (derived from GNU coreutils tests, "keeps that license") |
| doom | GPL-2.0 (engine) and BSD-3-Clause (data); Freedoom 0.13.0 |
| b3sum | CC0-1.0 / Apache-2.0 / Apache-2.0 WITH LLVM-exception |
| bzip2 | bzip2-1.0.6 (BSD-style) |
| lua, xh, zenity | MIT |
| ninja | Apache-2.0 |
| sqlite | public domain |

### 1.2 Obligations, in plain words

The Apache-2.0 text is in `rustify/LICENSE`. Section 4 says (verbatim):

> (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and
> (b) You must cause any modified files to carry prominent notices stating that You changed the files; and
> (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
> (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file ...

and: "You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License."

§3 has a patent-termination clause (a patent suit against the Work ends the patent licences you got under it). §6: no trademark licence.

My reading ([inference], not legal advice):

| Situation | MIT (rea) | Apache-2.0 (rustify) |
|---|---|---|
| **Reimplement from scratch, ideas only** (own Rust code, no copied text or code) | No licence obligation for ideas, algorithms or interfaces. Courtesy credit is still good practice. | Same. Skill prose is copyrightable expression, so do not paraphrase closely; write your own. |
| **Copy or closely adapt code/text into rea-crabify** | Keep rea's copyright line and the MIT permission notice with the copied part (in the file header or in a `THIRD_PARTY_NOTICES`/`LICENSES` entry). | Keep the Apache-2.0 text (§4a); mark each modified file "changed by ..." (§4b); keep copyright, patent, trademark and attribution notices from the source files (§4c); carry NOTICE content if one exists (§4d, none today). The Apache-2.0 part stays Apache-2.0. |
| **Whole project licence** | Compatible. MIT code can go into any project that keeps its notice. | Apache-2.0 code can sit inside a project whose own code is MIT. The result is a mixed-licence work: rea-crabify's own files are MIT, the copied rustify files stay Apache-2.0 and bring §3/§4 duties and the patent-termination clause. [inference] |
| **Using as a dependency / external tool** (call rea over MCP, run c2rust) | Nothing to copy, so no notice duty for the tool you merely invoke. Document the dependency. | Same. |
| **Mixed files** | Never merge MIT and Apache-2.0 text in one file without recording origin per file. | Same. Use SPDX headers per file (`SPDX-License-Identifier: Apache-2.0` on copied files). |

Practical recipe (all [inference]):
1. Root `LICENSE` = MIT for rea-crabify's own code, with André as copyright holder.
2. If any rustify file is copied or adapted, add `LICENSES/Apache-2.0.txt`, a root `NOTICE` (or a `THIRD_PARTY_NOTICES.md` section) crediting "Runchao Han / SebastianElvis/rustify, Apache-2.0, commit 814777dd96f8c975441a06d950c8b9368e9046c2", and a header on each such file: `SPDX-License-Identifier: Apache-2.0` plus "Modified by rea-crabify: <what/when>".
3. If any rea text or code is copied, keep "Copyright (c) 2026 morluto" and the MIT permission paragraph beside it.
4. Prefer **clean reimplementation** for code (fresh Rust). It removes the file-level bookkeeping. Keep only attribution in the README ("builds on the ideas of ...") and a link. Credit is courtesy there, not a duty.
5. For publishing on crates.io, put `license = "MIT"` in `Cargo.toml`, and for crates that contain Apache-2.0 files use a licence expression or `license-file` accordingly (crates.io uses SPDX). [inference]
6. Trademarks: do not use the "REA" or "Rustify" names as the product name. The tool name `rea-crabify` embeds "rea". Ask morluto if that is wanted. [inference]

### 1.3 Things you must not copy into an MIT crate

- `rustify/eval/open/base64/*` and `upstream-vectors.yaml` (GPL-3.0-or-later) and `eval/open/doom` material (GPL-2.0): copying would pull GPL terms into the repo. Fetch them at test time or write new vectors.
- rea's `THIRD_PARTY_NOTICES.md` rows for GPL/LGPL tools and anything under `third_party/` (submodules and pwntools, pwndbg, wabt, evmole READMEs). They are not rea's MIT code.
- Crates with incompatible licences: `unicorn-engine` is GPL-2.0 on crates.io (see section 3). Use only as an external, user-installed tool if at all.

---

## 2. Architecture of each repo, mapped to Magus's five steps

Magus's pipeline: (1) behaviour capture (recorded I/O, golden files, traces); (2) spec extraction with human approval; (3) translation (c2rust for C, else LLM idiomatic or spec-driven); (4) differential tests (proptest, fuzzing) against the original; (5) a receipt per unit.

### 2.1 rea (TypeScript, Node, ~1.6M lines of TS incl. tests)

What it is: a local-only reverse-engineering toolkit with one shared application layer behind a CLI (`rea`, `scripts/rea.mjs`) and an MCP server. `package.json`: name `rea-agents`, version 7.0.0, `bin: rea, rea-agents`, `engines.node ^22.23.4 || ^24.22.1 || >=26.12.1`, 42 runtime npm dependencies, one optional (`frida` 17.23.2), `mcpName: io.github.morluto/rea`. The MCP catalog evaluated on 2026-11-05 has **234 tools** (`docs/verification/mcp-catalog-codex-2026-11-05.json`, `tool_count: 234`, tools JSON about 4 MB).

Layout (`AGENTS.md`: "Dependencies flow inward: domain semantics and contracts, provider adapters, shared application workflows, then CLI/MCP adapters"). Approximate sizes from `find src -name '*.ts'`, tests included:

| Path | Role | TS files |
|---|---|---|
| `src/domain/` | pure semantics, error algebra (`Result`), Evidence, settings | 2,045 |
| `src/application/` | shared workflows | 790 |
| `src/artifacts/` | readers for ~100 container formats (ASAR, APK, boot images, `.deb`, OCI, ...) | 298 |
| `src/native/`, `src/ghidra/`, `src/hopper/`, `src/ida/`, `src/cutter/`, `src/kuna/`, `src/rizin/`, `src/gdb/` | native analysis provider adapters | 242 / 130 / 47 / 42 / 9 / 38 / 6 / 6 |
| `src/browser/`, `src/javascript/`, `src/electron/` | web, JS and Electron analysis | 217 / 39 / 10 |
| `src/process/` | supervised child processes, leases, PTY | 202 |
| `src/frida/` | Frida device/session/script manager (`FridaInstrumentationManager.ts` 1,546 lines) | 6 |
| `src/cli/`, `src/server/`, `src/main/`, `src/composition/`, `src/ports/` | adapters and wiring | 141 / 88 / 14 / 90 / 90 |
| `bridge/` | non-TS helpers: `hopper_bridge.py`, `ghidra/*.java` (12), `ida/*.py`, `cutter/*.py`, `android/ReaJadxBridge.java`, `native/*.swift` + `rea_lldb_tracer.py`, `process/*.swift`, `mitmproxy/capture.py`, `agentenv/*.py`, `pwntools/`, `pwndbg/` | polyglot |
| `native/windows/src/*.cc,*.hpp` | Windows N-API addon (C++) | |
| `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `.agents/`, `mcp.json`, `server.json` | packaging (section 4) | |

Takeaway: rea itself is **not** Rust-portable. It is a Node app that orchestrates external engines (Hopper, Ghidra, IDA, Cutter, Kuna, jadx, Frida, tshark) through Python, Java, Swift and C++ bridges. `rea/README.md`: "REA connects your agent to tools for inspecting native binaries, JavaScript and Electron apps, .NET assemblies, and websites."

**Evidence model (the part worth copying conceptually).** Evidence-producing tools return a canonical Evidence record with `evidence_id`, an authenticated bundle (`evidence_format: 2`), `export_evidence_bundle`, `get_evidence_bundle`, `record_unknown`, and `inspect_analysis_view` (docs: `docs/reference/mcp-contracts.md`, "Retained application Evidence inputs"; `docs/getting-started/cli.md`). Evidence distinguishes "observations, derivations, inferences, and unknowns" (`AGENTS.md`). IDs must authenticate before use; a tampered record is an input error (`docs/reconstruction-coverage.md`).

**Mapping to the five steps:**

| Step | What rea has | Evidence (path) | Gap |
|---|---|---|---|
| 1 Behaviour capture | **Process Capture**: runs one command in a PTY, records terminal behaviour, scheduled interactions, process lifetime and selected filesystem state; designed to "compare two direct runs of the same scenario, such as an authority build and a reconstruction". Linux/macOS only, "Native Windows capture is unavailable". Also: Frida sessions and bounded message capture, browser/HAR/Playwright-trace/pcap capture, desktop application capture/state/tasks. | `docs/guides/runtime/process-capture.md`, `docs/guides/runtime/frida-instrumentation.md`, `docs/desktop-application-capture.md`, `docs/playwright-traces.md`, `src/process/`, `src/frida/` | Not a general golden-file store; captures are Evidence records, not an input/output corpus format a Rust tool can consume directly without parsing rea's Evidence JSON. [inference] |
| 2 Spec extraction + human approval | Evidence plus `guided_workflows`, `record_unknown`, a **reconstruction obligation ledger** (`build_reconstruction_obligation_ledger`): a deterministic list of claims that "closes only when one manifest binding supplies a unique owner ... and a passing verifier". | `docs/reference/reconstruction-obligation-ledgers.md` | Produces obligations and coverage, not a human-readable spec. No approval step found ("not found"). |
| 3 Translation | **None.** rea analyses; it does not translate. `src/rust/` and `docs/rust-binaries.md` concern analysing Rust binaries. | | Entire step missing. |
| 4 Differential tests | `evaluate_reconstruction_coverage` and the ledger check closure; Process Capture compares two runs; artifact and function comparison tools. "proptest/fuzz" is not part of rea's product (grep in docs found only web/ADB/JS mentions). | `docs/reconstruction-coverage.md`, `docs/reference/mcp-contracts.md` ("Function comparison limitations") | No differential runner against a rewrite, no fuzzing. |
| 5 Receipt per unit | Evidence bundles with canonical IDs; ledger entries bind "outcome to the exact owner implementation digest and obligation revision". | `docs/reference/reconstruction-obligation-ledgers.md` ("proof applicability") | Closest existing model of a receipt. Needs a Rust implementation. |

### 2.2 rustify (Python helpers + Markdown skills, 164 tracked files)

What it is: **agent skills** (Agent Skills format) plus four small Python helpers. It is a workflow, not a compiler. README: "Rustify gives AI agents a workflow to reconstruct software from a binary in idiomatic Rust. ... Rustify depends on REA for reverse engineering." `docs/architecture.md`: "eight skills, one shared standards guide, and four runtime Python helpers."

Layout:

| Path | Role |
|---|---|
| `skills/rustify/SKILL.md` + `scripts/project.py` (335 lines), `assets/model.yaml`, `references/{project,rea,standards}.md` | orchestrator, project state, phase checkpoints, ledger skeleton |
| `skills/rustify-probe/` (+ `scripts/compare.py` 254 lines, `scripts/fuzz.py` 86 lines, `references/{comparison,investigation,rea}.md`) | capture and compare CLI runs; NEZHA-style differential fuzzing |
| `skills/rustify-{product,design,architecture}/` | discovery: EARS requirements, UX/CLI spec, C4 architecture |
| `skills/rustify-plan/` (`references/rust-stack.md`) | one-to-one original-to-Rust module correspondences, walking skeleton, risk-ordered slices, ADRs |
| `skills/rustify-implement/` | implement one slice, tests first |
| `skills/rustify-validate/` (+ `scripts/parity.py` 245 lines) | parity gate, reflexion check, assurance case |
| `eval/` | benchmark: 11 tracks (base64, b3sum, bzip2, doom, lua, ninja, sqlite, xh, zenity open; iconutil, textutil closed), Python scorers, references need macOS |
| `.claude-plugin/{plugin,marketplace}.json` | Claude Code packaging only |
| `.github/workflows/test.yml` | runs on `macos-latest`: Python 3.12, Node 24, `npm install -g @anthropic-ai/claude-code`, `make test` |

Target project layout it generates: Cargo workspace with `crates/`, `docs/design.md`, `docs/adr/`, `docs/compatibility.md`; private gitignored `.rustify/` holding `state.yaml`, `recovered/model.yaml` (single traceability ledger), `evidence.yaml`, `scenarios.yaml`, `tests.yaml`, `verification/{checks,comparison,fuzz,parity}.yaml`, `work/` (`docs/architecture.md`).

**Mapping to the five steps:**

| Step | What rustify has | Evidence (path) | Gap |
|---|---|---|---|
| 1 Behaviour capture | `rustify-probe` characterises first scenarios via REA, then `compare.py`: deterministic CLI cases (`args`, `stdin_b64`, `files`, `env`), same argv[0] and environment, separate temp dirs, compares stdout, stderr, status, regular files (content, mode, owner, group, mtime kept), reports with raw captures and executable hashes; default limits 512 MiB, 64 processes, 16 MiB per stream. | `skills/rustify-probe/references/comparison.md`, `scripts/compare.py` | Desktop/service/game targets use "target-specific host replay" (no helper). Tied to POSIX APIs (`ctypes`, `preexec_fn`). |
| 2 Spec extraction + human approval | `rustify-product` / `-design` / `-architecture` write EARS requirements ("one EARS pattern and one 'shall'"), C4 components, evidence links into `.rustify/recovered/model.yaml`. | `skills/rustify-product/SKILL.md`, `AGENTS.md`, `assets/model.yaml` | **No human approval gate.** Rustify says "The user controls repository creation and publication" but runs the whole reconstruction autonomously. [inference: Magus's step 2 approval is an addition]. |
| 3 Translation | **Spec-driven, from binary evidence.** No c2rust, no source translation: the root skill says "Use for binary reconstruction rather than source translation." "Each original component corresponds to one Rust module"; `rustify-implement` builds one slice at a time, acceptance tests first. `rust-stack.md` maps requirements to tokio/reqwest/axum/Tauri 2/serde/clap/tracing. | `skills/rustify/SKILL.md`, `skills/rustify-plan/references/rust-stack.md` | No source-to-Rust path for software where source exists. |
| 4 Differential tests | `compare.py` (fixed cases) + `fuzz.py` (mutates scenario inputs; keeps inputs that make programs differ or yield a new pair of exit-status/diagnostic classes, "NEZHA (Petsios et al., IEEE S&P 2017)"). `parity.py` is the gate: derives each requirement result from evidence and captures; a "reflexion check" compares the recovered component graph to the Rust module graph. `semantic_truth_verified` stays `false`: "The evaluator still judges real coverage." | `skills/rustify-probe/scripts/fuzz.py`, `skills/rustify-validate/scripts/parity.py`, `skills/rustify-validate/references/reporting.md` | Whole-process CLI differential only; no proptest/cargo-fuzz (library-level) harnesses. |
| 5 Receipt per unit | `.rustify/verification/{comparison,fuzz,parity}.yaml` plus `docs/compatibility.md` (GSN assurance case); results "bind logs to the implementation bytes" via `project.py`. | `skills/rustify-validate/references/reporting.md`, `docs/architecture.md` | Project-wide, not per unit. YAML, not a signed/canonical receipt. |

Maturity: the one graded evaluation trial (Doom) **scored 0** because the process cap (33 vs 32) stopped the agent at 4,184 s with no comparison report; a resumed session cost 120.35 USD and reached gate 1, FPS 0.707, feature coverage 0.576, "455 of 479 requirements passed and 406 open gaps" (`eval/docs/benchmark.md` section 7.2). Baselines still "need three trials". [quoted] Also, `AGENTS.md` and the README link `skills/rustify/references/standards.md`; that file exists. No missing links found.

### 2.3 Reusing superman for the receipt (r3dlex/superman)

Accessible (public, no `LICENSE` file; `license: null` from GitHub API; default branch `main`; HEAD at research time `e50205f7cbe55884e9a2a7c579fa70415a61fbce`, 2026-12-07 18:37 UTC, `feat(skills): add canonical ship and adr-rule overlay skills (ticket 09) (#37)`).

- `schema/receipt.v1.json` (6,953 bytes): `$id https://superman.dev/schema/receipt.v1.json`, title `superman.receipt/1`, `additionalProperties: false`. Required: `schema`, `kind`, `results`, `verdict`, `startedAt`, `durationMs`. Properties: `repo`, `baseSha`, `headSha`, `testedMergeSha`, `evaluatedSha`, `branch`, `prKind`, `tools`, `results[]` (`gate`, `status` in pass/n/a/unarmed/fail, `target`, `durationMs`, `score`, `baseScore`, `survivors`, `cached{key,tier,producerSha}`), `unarmed`, `feedback`, `exitCode`, `mergeReady`, `behaviorReplay`, `refactorReplay`, `verdict` (pass/fail).
- **`kind` is a closed enum:** `gate.pre-commit | gate.pre-pr | gate.ci | doctor | merge-ready`. A conversion-unit receipt would need a new kind (for example `crabify.unit`) or a sibling schema. [inference]
- `src/merge-ready.ts` re-checks a **pull request's** admission against the forge ("never against what CI claims"), prints a head-pinned merge command, "never approves or merges". `src/audit.ts` reads merges since a date and reports every one that bypassed approval rules; read-only. Both are **forge/PR-level**, written in TypeScript with a zero-runtime-dependency ADR (`.archgate/adrs/SUP-001-zero-runtime-deps.md`) and a no-`sh`/`py` ADR.
- Rust relevance: ticket 17 (Rust provider via `cargo metadata`) and ticket 37 (`cargo-mutants` engine, pinned 27.1.0) are in `.scratch/superman-v0/issues/` and still `Status: blocked` at the time I read them.

[inference] What rea-crabify can reuse: the **schema ideas** (SHA-pinned identity, gate results with `cached` provenance, `unarmed` honesty field, closed verdict) and the idea of running `superman merge-ready` on the PR that lands a converted unit. It cannot reuse the code (TypeScript, no licence file) in a Rust-only crate; the receipt for each unit should be a **new Rust-defined schema** (`crabify.unit-receipt/1`) that references the superman receipt by hash for the PR gate. superman needs a `LICENSE` before anyone copies anything from it.

---

## 3. Reimplement in Rust versus call out to

Principle [inference]: "Whole project written in Rust" is satisfiable if (a) every line of rea-crabify is Rust and (b) heavy external engines (Ghidra, Hopper, IDA, rea itself, c2rust's LLVM, frida-server) are **optional, user-installed tools invoked by subprocess or MCP** and never vendored or required. State this in the README so the claim stays true. Decision needed from André: is "calls an external Node/Java tool" acceptable under "fully Rust"? If not, drop rea as a runtime dependency and use only the Rust crates below.

### 3.1 rea components

| rea part | Verdict [inference] | Rust replacement or call-out |
|---|---|---|
| CLI + MCP server shell, tool catalog (234 tools) | **Reimplement a small subset only.** 234 tools and ~1.6M lines are not portable. | `rmcp` (server), `clap` (CLI), `serde`/`schemars` (contracts). |
| Evidence record, canonical JSON, IDs, bundles | **Reimplement** (small, high value). | `serde_json` + a canonical-JSON step (RFC 8785) + `sha2`. rea uses `canonicalize` (npm); pick a Rust JCS crate [not verified here]. |
| Process Capture (PTY run, scenario, FS snapshot) | **Reimplement** for POSIX; mirrors rustify `compare.py`. | `std::process`, `portable-pty` or `expectrl` for PTY, `wait-timeout`, `nix` for rlimits/signals, `tempfile`. Windows: not supported by rea either. |
| Frida instrumentation (`src/frida/`) | **Call out / optional feature.** Frida Core is C; REA's bindings are Node (`frida` 17.23.2). | `frida` crate (frida-rust) + `frida-sys`, behind a cargo feature. Needs frida-server on the target; licence wxWindows. |
| Binary/format readers (`src/artifacts/`, ELF/PE/Mach-O/DWARF) | **Reimplement the few you need** (ELF/PE/Mach-O, DWARF, WASM). Skip the other ~90 formats. | `object`, `goblin`, `gimli`, `wasmparser`, `rustc-demangle`, `cpp_demangle`, `symbolic-demangle`, `pdb`. |
| Disassembly | **Reimplement via crates.** | `iced-x86` (x86/x64, pure Rust), `capstone` (multi-arch, wraps C Capstone), `yaxpeax-x86`, `zydis`. |
| Decompilation (Ghidra/Hopper/IDA/Cutter bridges: Java, Python, Swift) | **Call out.** No Rust decompiler of that quality exists in what I checked. | Optional MCP/CLI call to rea or Ghidra headless. Do not vendor. |
| Browser/Playwright/Electron/JS analysis | **Out of scope for v0** or call out to rea. | none |
| Android/jadx, `bridge/android` | **Call out.** | none |
| Emulation | **Do not use `unicorn-engine`** in an MIT crate (GPL-2.0). | External tool only. |

### 3.2 rustify components

| rustify part | Verdict [inference] | Rust replacement |
|---|---|---|
| Skills (Markdown, Agent Skills format) | **Ship as Markdown** from the Rust repo; this is data, not code. Rewrite in your own words if you want to avoid Apache-2.0 bookkeeping. | none needed |
| `project.py` (phase state, checkpoints, freshness) | **Reimplement** as `crabify` subcommands. | `clap`, `serde`, `sha2`, a YAML crate. Note: `serde_yaml` is deprecated (`0.9.34+deprecated`, last updated 2024-03-25); `serde_norway` 0.9.42 is a maintained fork. Or use JSON/TOML instead of YAML. |
| `compare.py` | **Reimplement.** | As Process Capture above, plus `similar` for diffs. |
| `fuzz.py` | **Reimplement** (NEZHA-style steering) and **add library-level** fuzzing. | `cargo-fuzz` + `libfuzzer-sys` + `arbitrary`; `proptest`; `bolero` (one front-end for proptest/libFuzzer/AFL); `afl`. |
| `parity.py` (gate, reflexion check) | **Reimplement.** | `cargo_metadata` for the Rust module graph; `syn` for item-level mapping. |
| `eval/` tracks | **Do not copy** (Python, macOS-only, GPL data). Re-create a small Rust-driven eval later. | `assert_cmd`, `insta` snapshots. |
| c2rust (not in rustify) | **Call out** for C inputs, per Magus's step 3. | `c2rust` 0.22.1 (BSD-3-Clause), published 2026-02-11, repo pushed 2026-12-05. README: output is "unsafe and unidiomatic", requires "LLVM 15 or later with its corresponding clang", CMake, and its optional postprocess tool is LLM-based Python (so invoke only `c2rust transpile`). |

### 3.3 Crate verification (crates.io API, 2026-12-07)

Version = max stable. "Updated" = crates.io `updated_at`. "Repo push" = GitHub `pushed_at`. Status is my reading: **active** = release or push in the last ~3 months.

| Crate | Exists | Version | Updated | Licence | Repo push | Status / note |
|---|---|---|---|---|---|---|
| `frida` | yes | 0.17.2 | 2026-05-03 | wxWindows | 2026-07-30 | Slower: last push ~4 months ago, 29 open issues. Pinned to Frida 17.x. Needs frida-server. |
| `frida-sys` | yes | 0.17.2 | 2026-05-03 | wxWindows | (same) | As above. |
| `goblin` | yes | 0.10.7 | 2026-05-28 | MIT | 2026-12-07 | Active. ELF/PE/Mach-O/archive parsing. |
| `object` | yes | 0.41.0 | 2026-11-10 | Apache-2.0 OR MIT | 2026-12-07 | Active. Read and write object files. 774M downloads. |
| `gimli` | yes | 0.34.0 | 2026-06-25 | MIT OR Apache-2.0 | 2026-12-07 | Active. DWARF. |
| `iced-x86` | yes | 1.22.0 | 2026-10-31 | MIT | 2026-11-29 | Active. x86/x64 only. |
| `capstone` | yes | 0.14.0 | 2026-01-04 | MIT | 2026-11-23 | Maintained. Wraps C Capstone (needs C build). |
| `yaxpeax-x86` | yes | 2.2.1 | 2026-11-17 | 0BSD | n/a | Active. Pure Rust. |
| `zydis` | yes | 4.1.1 | 2024-03-09 | MIT | n/a | **Stale** (almost 3 years). Prefer `iced-x86`. |
| `unicorn-engine` | yes | 2.1.5 | 2025-09-09 | **GPL-2.0** | n/a | Licence conflicts with an MIT crate. External only. |
| `wasmparser` | yes | 0.264.0 | 2026-12-02 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | n/a | Active. |
| `rustc-demangle` | yes | 0.1.28 | 2026-10-11 | MIT/Apache-2.0 | n/a | Active. |
| `cpp_demangle` | yes | 0.6.0 | 2026-11-15 | MIT OR Apache-2.0 | n/a | Active. |
| `symbolic-demangle` | yes | 13.9.0 (14.0.0-alpha.6) | 2026-12-04 | MIT | n/a | Active. |
| `pdb` | yes | 0.8.0 | 2022-06-08 | MIT OR Apache-2.0 | n/a | **Stale** (4+ years). |
| `proptest` | yes | 1.12.0 | 2026-10-10 | MIT OR Apache-2.0 | 2026-10-10 | Maintained (158 open issues). MSRV 1.88. |
| `quickcheck` | yes | 1.1.0 | 2026-02-10 | Unlicense OR MIT | n/a | Maintained. |
| `bolero` | yes | 0.13.7 | 2026-10-03 | MIT | n/a | Active. |
| `cargo-fuzz` | yes | 0.13.2 | 2026-06-09 | MIT OR Apache-2.0 | 2026-12-07 | Active (cargo subcommand). |
| `libfuzzer-sys` | yes | 0.4.13 | 2026-06-04 | (MIT OR Apache-2.0) AND NCSA | n/a | Active. Note the extra NCSA licence (LLVM). |
| `arbitrary` | yes | 1.5.0 | 2026-10-06 | MIT OR Apache-2.0 | n/a | Active. |
| `afl` | yes | 0.19.2 | 2026-12-05 | Apache-2.0 | n/a | Active. |
| `c2rust` | yes | 0.22.1 | 2026-02-11 | BSD-3-Clause | 2026-12-05 | Active repo, 410 open issues, C99 only. 74k total downloads. |
| `c2rust-transpile` | yes | 0.22.1 | 2026-02-11 | BSD-3-Clause | (same) | Library form of `c2rust transpile`. |
| `rmcp` | yes | 3.12.1 | 2026-12-02 | Apache-2.0 | 2026-12-06 | Official MCP Rust SDK (`modelcontextprotocol/rust-sdk`), release `rmcp-v3.12.1`. README: implements MCP `2026-07-28` and stays compatible with `2025-11-25`. 3.x migration guide exists. |
| `clap` | yes | 4.6.10 | 2026-11-24 | MIT OR Apache-2.0 | n/a | Active. |
| `serde` / `serde_json` | yes | 1.0.229 / 1.0.157 | 2026-07-18 / 2026-12-07 | MIT OR Apache-2.0 | n/a | Active. |
| `schemars` | yes | 1.2.3 | 2026-10-12 | MIT | n/a | JSON Schema from types. |
| `jsonschema` | yes | 0.65.0 | 2026-12-07 | MIT | n/a | Validate receipts against schema. |
| `sha2` | yes | 0.11.3 | 2026-11-30 | MIT OR Apache-2.0 | n/a | Active. |
| `similar` | yes | 3.2.1 | 2026-10-24 | Apache-2.0 | n/a | Diffing. |
| `insta` | yes | 1.49.0 | 2026-10-03 | Apache-2.0 | n/a | Snapshot/golden tests. |
| `assert_cmd` | yes | 2.2.2 | 2026-05-11 | MIT OR Apache-2.0 | n/a | CLI tests. |
| `tempfile` | yes | 3.27.0 | 2026-03-11 | MIT OR Apache-2.0 | n/a | |
| `nix` | yes | 0.32.0 (newest listed 0.31.4) | 2026-11-17 | MIT | n/a | POSIX API. |
| `portable-pty` | yes | 0.9.0 | 2025-02-11 | MIT | n/a | Part of wezterm; no release for ~22 months. |
| `expectrl` | yes | 0.9.0 | 2026-05-11 | MIT | n/a | |
| `wait-timeout` | yes | 0.2.1 | 2025-02-03 | MIT/Apache-2.0 | n/a | Stable, small. |
| `cargo_metadata` | yes | 0.23.1 | 2025-11-12 | MIT | n/a | |
| `syn` | yes | 3.0.10 | 2026-11-09 | MIT OR Apache-2.0 | n/a | |
| `tree-sitter` | yes | 0.27.2 | 2026-11-07 | MIT | n/a | For parsing source languages in spec extraction. |
| `yara-x` | yes | 1.25.0 | 2026-11-26 | BSD-3-Clause | n/a | Rust YARA, if rule matching is wanted. |
| `lief` | yes | 1.0.0 | 2026-07-12 | Apache-2.0 | n/a | Binding to C++ LIEF. |
| `ghidra` | yes | 0.1.0 | 2026-07-10 | Apache-2.0 | n/a | 119 downloads; not a decompiler. Ignore. |
| `cargo-mutants` | yes | 27.1.0 | 2026-06-02 | MIT | n/a | Active. superman ticket 37 pins this. |
| `cargo-nextest`, `cargo-llvm-cov`, `cargo-deny`, `cargo-about`, `cargo-semver-checks`, `cargo-public-api` | yes | 0.9.152, 0.9.4, 0.22.3, 0.9.3, 0.52.0, 0.53.0 | all 2026-06..12 | MIT/Apache | n/a | Active CI helpers. |
| `cargo-dist`, `release-plz` | yes | 0.34.0, 0.5.0 | 2026-11-02, 2026-12-03 | MIT OR Apache-2.0 | n/a | Release automation. |

**Name availability on crates.io (2026-12-07, API 404 = free):** `crabify`, `rea-crabify`, `rea_crabify`, `crabify-core`, `crabify-cli`, `crabify-capture`, `crabify-spec`, `crabify-verify`, `crabify-receipt`, `crabify-mcp`, `rea-crabify-core`, `rea-crabify-cli`, `rea-crabify-mcp` are all unclaimed. **Taken:** `rustify` (jmgilman, 0.7.0, a REST client library) and `rea` (kliberty, 0.7.3). Reserving names needs an API token and André's approval; I did not reserve anything.

---

## 4. Plugin and skills packaging

### 4.1 What is actually in the two repos

**rea** (all verbatim from the files at HEAD `79239dc`):

| File | Present | Content |
|---|---|---|
| `.claude-plugin/plugin.json` | yes | `name rea`, `version 7.0.0`, `description`, `author{name,url}`, `homepage`, `repository`, `license MIT`, `keywords[4]`, `skills "./skills"`, `mcpServers.rea = {command: node, args: [${CLAUDE_PLUGIN_ROOT}/scripts/plugin-mcp-launcher.mjs, "7.0.0"]}`, `icon ./assets/rea-plugin.png`. |
| `.claude-plugin/marketplace.json` | yes | `$schema https://anthropic.com/claude-code/marketplace.schema.json`, `name rea`, `owner`, `plugins[0].source = {source: npm, package: rea-agents, version: 7.0.0}`, `category development`. |
| `.codex-plugin/plugin.json` | yes | Same identity fields plus `skills "./skills"`, `mcpServers "./.codex-plugin/mcp.json"`, and `interface{displayName, shortDescription, longDescription, developerName, category "Developer Tools", capabilities [Interactive, Read, Write], websiteURL, defaultPrompt[3], composerIcon, logo}`. |
| `.codex-plugin/mcp.json` | yes | `mcpServers.rea = {command node, args [./scripts/plugin-mcp-launcher.mjs, 7.0.0], cwd ".", startup_timeout_sec 30}`. **No `type`, no `$schema`.** |
| `.agents/plugins/marketplace.json` | yes | Codex marketplace: `name rea`, `interface.displayName`, `plugins[0]` with `source {npm, rea-agents, 7.0.0}`, `policy {installation AVAILABLE, authentication ON_INSTALL}`, `category`. |
| `.cursor-plugin/plugin.json` | yes | Identity fields plus `skills ".cursor-plugin/skills"`, `logo assets/rea-plugin.png`. Skill copy is committed at `.cursor-plugin/skills/reverse-engineer-anything/` (generated by `scripts/generate-cursor-plugin-skill.mjs`). |
| `mcp.json` (root) | yes | `mcpServers.rea = {command npx, args [-y, rea-agents@7.0.0, mcp]}`. No `type`/`$schema`, so it does **not** conform to the Agent Plugins `mcp.schema.json` (which requires both). [inference] |
| `server.json` (root) | yes | `$schema https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json`, `name io.github.morluto/rea`, `title`, `description`, `websiteUrl`, `repository{url,source github}`, `version 7.0.0`, `packages[0] = {registryType npm, registryBaseUrl, identifier rea-agents, version 7.0.0, runtimeHint npx, transport{type stdio}, packageArguments[{type positional, value mcp}]}`. Matches `mcpName` in `package.json`. |
| Root `plugin.json` (Agent Plugins) | **not found** | rea does not ship the open-standard manifest. |
| `.agents/skills/*` | yes | 7 skills: `reverse-engineer-anything` plus six `rea-*` maintainer skills; four of them carry `agents/openai.yaml` (`interface{display_name, short_description, default_prompt}`). `AGENTS.md` says `skills/` is a generated, git-ignored output; edit `.agents/skills/reverse-engineer-anything/`. |

How rea ships to users: the plugin manifests all point at the **npm package** `rea-agents@7.0.0`, which contains `dist/`, `skills/`, and `scripts/plugin-mcp-launcher.mjs` (`package.json` `files`). The launcher checks the version pin and `dist/mcp/main.js`, then starts `rea mcp`. Plus the primary path `npx rea-agents setup`, which writes registrations for about 40 clients (table in `docs/getting-started/installation.md#supported-agents`: includes `claude_code`, `codex`, `cursor`, `opencode`, `antigravity`, `grok_build`).

**rustify** (HEAD `814777d`):

| File | Present | Content |
|---|---|---|
| `.claude-plugin/plugin.json` | yes | `name rustify`, `version 0.1.0`, `description`, `author{name Runchao Han}`, `homepage`, `repository`, `license Apache-2.0`, `keywords[4]`. No `skills`, `mcpServers` (default `skills/` discovery). |
| `.claude-plugin/marketplace.json` | yes | `name rustify`, `owner{name}`, `metadata.description`, `plugins[0] = {name rustify, source "./", description}`. |
| `.codex-plugin/`, `.cursor-plugin/`, `mcp.json`, `server.json`, root `plugin.json` | **not found** | rustify ships no Codex/Cursor/Antigravity/OpenCode manifest and no MCP server. |
| Other harnesses | via CLI | README: `npx skills add SebastianElvis/rustify --skill '*'` (vercel-labs Skills CLI) installs the 8 skills for "Claude Code, Codex, Cursor, and OpenCode". |
| Dependency | declared in skill frontmatter | `metadata: {dependencies: "rea", rea-source, rea-setup}`. |

### 4.2 Each harness's current official format (docs fetched 2026-12-07)

The ecosystem has converged on **Agent Skills** (`SKILL.md`) for portable instructions and on the new **Agent Plugins 1.0.0** open standard for bundles. Everything else is per-harness.

**Agent Skills** (https://agentskills.io/specification): a directory with `SKILL.md`; YAML frontmatter `name` (1-64 chars, lowercase letters/digits/hyphens, must match directory), `description` (1-1024 chars); optional `license`, `compatibility` (max 500), `metadata`, `allowed-tools` (experimental); optional `scripts/`, `references/`, `assets/`; keep `SKILL.md` under 500 lines.

**Agent Plugins 1.0.0** (https://agent-plugins.org; schemas fetched): root `plugin.json` with required `$schema` (const `https://agent-plugins.org/schemas/1.0.0/plugin.schema.json`) and `name` (pattern `^(?!.*(?:--|\.\.))[a-z0-9]...`, max 64); optional `version`, `description`, `author{name,email,url}`, `homepage`, `repository`, `license`, `keywords`, `extensions{reverse.domain: object}`; `additionalProperties: false`. Components at fixed paths: `skills/`, `mcp.json`. `mcp.json` requires `$schema` (`.../mcp.schema.json`) and `mcpServers`; each server is `{type: stdio, command, args, env, cwd}` or `{type: streamable-http | sse, url, headers}`; `cwd` may use `${PLUGIN_ROOT}` / `${PLUGIN_DATA}`. Technical Steering Committee: Amazon, Cursor, Microsoft, OpenAI, Vercel.

**Claude Code** (https://code.claude.com/docs/en/plugins-reference, /plugin-marketplaces):
- Manifest `.claude-plugin/plugin.json` is optional; `name` is the only required key (kebab-case). Fields: `displayName`, `version`, `description`, `author`, `homepage`, `repository`, `license`, `keywords`, `skills`, `commands`, `agents`, `hooks`, `mcpServers` (path, object or array; loaded together with `.mcp.json`), `lspServers`, `outputStyles`, `userConfig`, `engines{claude-code}`, `network.hosts`, `dependencies`. Unknown top-level keys are stripped with a warning.
- Standard layout: `skills/<name>/SKILL.md`, `agents/`, `hooks/hooks.json`, `.mcp.json`, `bin/` (files on the Bash tool's PATH while the plugin is enabled).
- Names starting `claude-`, `anthropic-` etc. are rejected, so `rea-crabify` is fine.
- Marketplace: `.claude-plugin/marketplace.json` with `name`, `owner`, `plugins[]` (`name`, `source`). Sources: relative path, `github`, `git-subdir`, `url`, `archive`, `npm`, `command`. Validate with `claude plugin validate`. Install: `/plugin marketplace add owner/repo`, `/plugin install name@marketplace`. `${CLAUDE_PLUGIN_ROOT}` in MCP configs.

**Codex** (https://developers.openai.com/codex/plugins/build, /codex/skills, /codex/mcp):
- Preferred format now: the **portable Agent Plugins layout** (root `plugin.json` + `mcp.json` + `skills/`), with OpenAI-specific data under `extensions.com.openai` (`interface{displayName, shortDescription, ..., composerIcon, logo}`, `apps`, `hooks`, `onboardingSkill`). Quote: "Existing `.codex-plugin/plugin.json` files remain supported as a compatibility fallback." The built-in `@plugin-creator` still scaffolds `.codex-plugin/plugin.json` (+ `.mcp.json`, `.app.json`, `skills/`, `hooks/`, `scripts/`, `assets/`).
- The portable MCP format needs a `type` per server ("Don't just rename `.mcp.json`").
- Skills: `SKILL.md` with `name` and `description`; optional `agents/openai.yaml` (`interface`, `policy.allow_implicit_invocation`, `dependencies.tools`). Discovery: `$REPO_ROOT/.agents/skills`, `~/.agents/skills`, `/etc/codex/skills`.
- Marketplaces: `$REPO_ROOT/.agents/plugins/marketplace.json` or `~/.agents/plugins/marketplace.json`; `codex plugin marketplace add owner/repo`.
- Direct MCP config: `~/.codex/config.toml` `[mcp_servers.<name>]`, or `codex mcp add <name> -- <stdio cmd>`.
- Lifecycle hooks in plugins are not eligible for the public directory.

**Cursor, now Grok Build** (https://cursor.com/docs/plugins, /docs/reference/plugins, https://cursor.com/changelog):
- **The rename is real.** `cursor.com/changelog` (fetched 2026-12-07) shows the banner "Cursor is now Grok Build →". Announcement dated 30 Nov 2026: https://grok.com/news/cursor-is-now-grok-build ("Cursor becomes the Grok Build desktop app ... The Grok Build TUI becomes its companion terminal product"). Mentions switch from `@Cursor` to `@Build` from 7 Dec; `agent` CLI/API calls unchanged. The docs now say "Grok Build" throughout, but file names and env vars still say `cursor`.
- Two formats: **Agent Plugins** (root `plugin.json`: skills + MCP only) and **Grok Build Plugins** (`.cursor-plugin/plugin.json`: skills, MCP, rules `.mdc`, agents, commands, hooks, variables). Required: `name` (lowercase kebab). Optional: `description`, `version`, `author{name,email}`, `homepage`, `repository`, `license`, `keywords`, `logo`, `rules`, `agents`, `skills`, `commands`, `hooks`, `mcpServers`, `variables`.
- `mcp.json` at plugin root, auto-discovered. Grok Build expands `${CURSOR_PLUGIN_ROOT}` and `${CLAUDE_PLUGIN_ROOT}` but **not** the standard's `${PLUGIN_ROOT}` / `${PLUGIN_DATA}`.
- Multi-plugin repos use `.cursor-plugin/marketplace.json`. Marketplace submission: manual review, must be open source, public Git repo, via cursor.com/marketplace/publish. Paths must be relative with no `..`.

**OpenCode v2** (https://opencode.ai/docs/plugins, /skills, /mcp-servers):
- **Plugins are JS/TS packages**, configured in `opencode.json(c)` `"plugins": [...]` (npm names, versions, local directories, `github:` specs); also loose `.ts`/`.js` in `.opencode/plugins/`. CLI: `opencode plugin add|list|check|update|remove`. [inference] A Rust-only repo cannot ship an OpenCode *plugin* without a TS/JS shim; use skills + MCP instead.
- **Skills:** `.opencode/skills/<id>/SKILL.md`, plus compatibility discovery of `.claude/skills` and `.agents/skills` (project and `~/`). Skill ID comes from the path; frontmatter `name` is only a display label; `metadata.opencode/autoinvoke: false` or `disable-model-invocation: true` hide it from the model. V2 accepts `license`/`compatibility` but does not interpret them. Extra sources via `"skills": [...]` (paths or HTTP catalogs with `index.json`).
- **MCP (V2 shape):** `mcp.servers.<name>` with `type: "local"` (`command` is an **array**, `cwd`, `environment` with `{env:NAME}`, `disabled`, `timeout`, `protocol`, `pool`) or `type: "remote"` (`url`). "V2 does not place server names directly under `mcp`." CLI: `opencode mcp add <name> -- <cmd>`.

**MCP Registry `server.json`** (https://modelcontextprotocol.io/registry/package-types, /quickstart): registry in preview. Schema URL used by the docs: `https://static.modelcontextprotocol.io/schemas/2025-12-11/server.schema.json` (registry repo `docs/reference/server-json/` also has a `draft/`; latest registry release `v1.8.23`, 2026-12-06). `description` max 100 chars. **A native Cargo package type exists:** `"registryType": "cargo"`, `identifier` = crate name, `transport.type stdio`, no `runtimeHint` (there is no `npx` equivalent; users `cargo install`). Ownership check: a visible `mcp-name: io.github.<user>/<server>` string in the crate README (crates.io strips HTML comments, so it must be visible text). Prebuilt-binary alternative: `registryType: mcpb` (GitHub/GitLab release URL, `fileSha256`, URL must contain "mcp"). rea uses `registryType: npm`.

### 4.3 What this means for rea-crabify [inference]

- One Rust workspace can emit all of these from data. Write the skills once (`skills/<name>/SKILL.md`, Agent Skills format) and generate per-harness manifests with an `xtask`.
- **Root `plugin.json` collision:** Agent Plugins (Codex, Grok Build) and Antigravity both read a root `plugin.json` but with different schemas. Antigravity solves it with `.antigravity-plugin/plugin.json`, which wins over the root file (section 5).
- `mcp.json` collision: Agent Plugins/Grok Build use `mcp.json` with `type`; Claude uses `.mcp.json`/inline `mcpServers`; Antigravity uses `mcp_config.json` (ignores `mcp.json`); OpenCode uses `mcp.servers` in its own config. Ship all four small files.
- A compiled Rust MCP server needs a distribution story per harness: `cargo install rea-crabify` plus `"command": "rea-crabify", "args": ["mcp"]` is the simplest cross-harness stanza (MCP Registry documents exactly this for Cargo). Claude plugins can also use `bin/`. Prebuilt binaries via `cargo-dist` + an `mcpb` registry entry avoid asking users for a Rust toolchain.

---

## 5. Antigravity (Google): current plugin and skills format

Sources (all fetched 2026-12-07; pages carry no per-page date, so I give the product release date): https://antigravity.google/docs/skills, /plugins, /build-plugins, /mcp, /customization-discovery, /changelog. The changelog lists Antigravity App **v2.38.0 "Latest", December 3, 2026**; the previous entry I saw was v2.17.0, September 22, 2026. I could not date when plugins first shipped from the docs I read ("not found").

**Skills** (/docs/skills):
- A skill is a directory with `SKILL.md`; frontmatter `description` required, `name` optional (defaults to folder name). Follows the Agent Skills open standard.
- Locations: workspace `<ws>/.agents/skills/<name>/` (parents up to the repo root are also read; legacy `.agent/skills` still works), global `~/.gemini/config/skills/<name>/`, plugin skills `~/.gemini/config/plugins/<plugin>/skills/`. CLI also reads `~/.gemini/antigravity-cli/skills/` and `~/.gemini/skills/`.
- Limits: per-read ceiling 800 lines or 46,080 bytes; preloaded body truncated at 24,000 bytes (plugin validation warns above that); shared 20,000-token customization budget (skills, subagents, workflows, MCP tools) with eviction of the largest items first; recommended `name` 64 chars, `description` 1,024 chars, body under 500 lines.
- Skills become slash commands (`/<skill-name>`) in the CLI; `/skills reload`.

**Plugins** (/docs/plugins, /docs/build-plugins):
- A plugin bundles skills, MCP servers, custom agents/subagents, rules, and lifecycle hooks. Manifest: `plugin.json` at the plugin root **or** `.antigravity-plugin/plugin.json` (the latter takes precedence; also `.gemini-plugin/` is recognised per /customization-discovery). Keep `skills/`, `agents/`, `rules/`, `scripts/`, `mcp_config.json`, `hooks.json` at the plugin root.
- Manifest fields (JSON Schema draft 2020-12, `additionalProperties: false`, `$id https://antigravity.google/schemas/v1/plugin.json`): `$schema`, `name` (required; `^[a-z0-9]+(-[a-z0-9]+)*$`), `displayName`, `description`, `version`, `disabled`, `logo`, `suggestedPrompts` (max 3), `skills` (extra skill dirs), `author` (string or `{name,url}`; `url` must be https), `homepage`, `repository`, `license`, `keywords`. Marketplace needs `name`, `displayName`, `description`, `version`, `logo`, `author`.
- MCP in plugins: `mcp_config.json` with `mcpServers` map; each entry has `command` (+ `args`, `env`) for stdio **or** `serverUrl`/`url` for Streamable HTTP, plus `headers`, `disabled`, `tools{eager}`, `variables`. Legacy SSE and `httpUrl`/`sseUrl` are unsupported. Path variables `${PLUGIN_ROOT}` and `${PLUGIN_DATA}` expand in `args`, `cwd`, `env`. Tools are namespaced `<plugin>_<server>`.
- Install: `agy plugin install <name>[@antigravity-plugins-official|@antigravity-plugins-partners]`, `agy plugin install https://github.com/<owner>/<repo>`, `agy plugin install ./path`; also `agy plugin list|enable|disable|uninstall|validate [--strict] [--json]`, and `agy plugin import [claude|gemini]`. Manual: `.agents/plugins/` (workspace) or `~/.gemini/config/plugins/` (global). Marketplace submission is by review.
- Multi-tool repos: `.mcp.json` and `mcp.json` are ignored ("MCP servers load from `mcp_config.json`"); a root `plugin.json` is shadowed when `.antigravity-plugin/plugin.json` exists; root `AGENTS.md` is ignored (use `rules/AGENTS.md`); root `hooks/hooks.json` and `commands/` are ignored with warnings (use `hooks.json`, `skills/`). `agy plugin validate` warns on these; run without `--strict`, or filter with `--json`, in CI.
- Workspace MCP: `<ws>/.agents/mcp_config.json`; user: `~/.gemini/config/mcp_config.json`; CLI: `agy mcp add`.
- rea's setup already knows Antigravity's MCP location (`~/.gemini/config/mcp_config.json`, workspace `.agents/mcp_config.json`; commits "support Antigravity workspace .agents/mcp_config.json (#15125)" and "stop treating Antigravity's .gemini storage as Gemini CLI"), but rea has no Antigravity **plugin** manifest. [from `docs/getting-started/client-configuration.md`, `docs/releases/*.json`]

**Implication [inference]:** for Antigravity ship `.antigravity-plugin/plugin.json` + `mcp_config.json` + the shared `skills/`; do not rely on the root `plugin.json` because it is also the Agent Plugins file with a different schema.

---

## 6. Gaps, risks, and recommended layout

### 6.1 Gaps (things neither repo gives you)

1. **No translator.** rea does not translate. rustify reconstructs from binary evidence with agents and has no source-to-Rust path. Step 3 for C (`c2rust`) and for source-in-another-language is new work.
2. **No human approval gate** in rustify (step 2). Add an explicit signed approval record (who, spec hash, date) before step 3.
3. **No library-level differential testing.** rustify's differential test is whole-process CLI comparison only; no `proptest`/`cargo-fuzz`/`bolero` generation, no per-function oracle.
4. **Receipts:** rea has Evidence IDs; rustify has project-wide YAML; superman's receipt schema is PR/gate-shaped with a closed `kind` enum. No per-unit receipt exists anywhere. rustify's gate states plainly that it verifies "declared evidence consistency" and `semantic_truth_verified` is always `false`.
5. **Platform:** rea Process Capture is Linux/macOS only; rustify's references and CI are macOS; Windows is unsupported on both. rea needs Node (22.23.4+/24.22.1+) and optional Java/Ghidra/Hopper/IDA.
6. **Both are one-person, fast-moving projects.** rustify has 5 stars, 14 commits, 0.1.0, and one evaluation trial that scored 0. rea has 492k stars but 45 of 50 visible commits come from one author, version 7.0.0 shipped within 8 months. Pin versions and expect churn.
7. **rea's non-portable manifests:** `mcp.json` lacks `type`/`$schema`; there is no root `plugin.json`. Do not copy those files as the Agent Plugins example.

### 6.2 Risks

- **Licence hygiene:** no `NOTICE` and no copyright holder in rustify's `LICENSE`; the GPL/LGPL material in rustify's `eval/` and rea's `licenses/`; submodule licences; `unicorn-engine` GPL-2.0; `libfuzzer-sys` carries an extra NCSA licence; `frida` is wxWindows. Run `cargo-deny` and `cargo-about` in CI from day one. superman (a reuse candidate) has no `LICENSE` file.
- **Responsible-use and legal exposure:** rea's `DISCLAIMER.md` rejects "copying proprietary software or reproducing its protected code and assets", DRM circumvention and licence-check bypass; rustify says "Use Rustify only on software that you have the right to analyze. Software licenses and local laws can limit reverse engineering." A tool that converts arbitrary existing software to Rust needs the same stance: a prominent responsible-use section, refusal of closed targets without declared authorisation, and a field in each receipt recording the authorisation basis. [inference]
- **Name and trademark:** `rea-crabify` embeds "rea"; "Rustify" is a different project's name and `rustify` on crates.io belongs to an unrelated REST client. Ask morluto and Runchao Han before using their names beyond accurate attribution. Reserve crate names early (needs André's approval).
- **"Fully Rust" claim vs external tools:** see section 3. If c2rust (LLVM 15+, CMake), Ghidra or rea are required for core function, "fully Rust" is only true of the code base, not the runtime. Make them optional and detected at runtime.
- **Harness churn:** Cursor's rebrand to Grok Build was announced 30 Nov 2026 and the Agents Window is in "open beta"; Agent Plugins 1.0.0 is new; MCP Registry is "in preview"; Antigravity's docs show a v2.x app only weeks old. Keep manifest generation in one `xtask` so format changes are one-file edits. [inference]
- **LLM-translation trust:** rustify's own benchmark warns that "A self-verified result overstates quality" and public tracks can be recalled from training data. The receipt must say what was and was not tested (unarmed gates), not just "pass".

### 6.3 Recommended Cargo workspace layout [inference]

```
rea-crabify/                      # repo r3dlex/rea-crabify, MIT
  Cargo.toml                      # [workspace], resolver = "3", shared [workspace.package] license = "MIT"
  LICENSE                         # MIT, André as holder
  NOTICE / THIRD_PARTY_NOTICES.md # credits: morluto/rea (MIT) and SebastianElvis/rustify (Apache-2.0), with commit SHAs
  LICENSES/Apache-2.0.txt         # only if any rustify file is copied
  deny.toml                       # cargo-deny: allow MIT, Apache-2.0, BSD-3-Clause, ...; deny GPL
  schemas/
    unit-receipt.v1.json          # crabify.unit-receipt/1, generated from Rust types (schemars)
  skills/                         # Agent Skills, written once
    crabify/SKILL.md              # orchestrator
    crabify-capture/ crabify-spec/ crabify-translate/ crabify-verify/ crabify-receipt/
  crates/
    rea-crabify-core/             # types: Unit, Scenario, Evidence, Spec (EARS), Receipt; no I/O
    rea-crabify-capture/          # step 1: process/PTY runs, golden files, traces; feature "frida"
    rea-crabify-spec/             # step 2: ledger, EARS lint, approval record
    rea-crabify-translate/        # step 3: Strategy trait: C2rust (subprocess), SpecDriven (prompt pack + tasks); no model SDK inside
    rea-crabify-verify/           # step 4: differential runner, proptest/bolero harness generation, cargo-fuzz targets
    rea-crabify-receipt/          # step 5: canonical JSON + sha256 + jsonschema validation; superman-compatible fields
    rea-crabify-mcp/              # rmcp server exposing the above as tools
    rea-crabify/                  # bin "crabify": clap CLI; `crabify mcp` starts the server
  xtask/                          # `cargo xtask plugins`: generates per-harness packaging from one source
  plugins/                        # generated, committed
    claude/.claude-plugin/{plugin,marketplace}.json  + .mcp.json
    agent-plugins/plugin.json + mcp.json             # for Codex and Grok Build (extensions.com.openai for Codex UI data)
    antigravity/.antigravity-plugin/plugin.json + mcp_config.json
    opencode/opencode.jsonc snippet (mcp.servers + skills path)
    server.json                   # MCP Registry, registryType "cargo", mcpName in README as visible text
  .github/workflows/ci.yml        # fmt, clippy, nextest, cargo-deny, cargo-semver-checks
  .github/workflows/release.yml   # crates.io Trusted Publishing (OIDC, rust-lang/crates-io-auth-action), cargo-dist binaries
```

Notes on the layout:
- **Receipt per unit (step 5):** `rea-crabify-core::Receipt` should carry: unit id, original identity (path + sha256 + tool version), spec hash and approval record, translation strategy and tool versions (c2rust/LLM model id), result of each gate (like superman's `results[]` with `status` in pass/n/a/unarmed/fail and `unarmed` reasons), seeds and iteration counts for proptest/fuzz, the Rust implementation digest, authorisation basis, and optionally the superman receipt hash for the landing PR. Reuse superman's field names where they fit so `superman merge-ready` can later check it. [inference]
- **crates.io publishing:** first publish of each crate needs a token; afterwards use Trusted Publishing (https://crates.io/docs/trusted-publishing: OIDC, 30-minute tokens, `rust-lang/crates-io-auth-action@v1`, "initial publish requires an API token"). Publish leaf crates first (workspace path dependencies must be on crates.io too). For the MCP Registry, `mcp-publisher` plus a visible `mcp-name:` line in the crate README.
- **Order of work [inference]:** (1) `core` + `receipt` + schema; (2) `capture` (POSIX) + `verify` (CLI differential, port of `compare.py`/`fuzz.py`); (3) `mcp` + `skills`; (4) `translate::C2rust`; (5) generated plugin packaging; (6) spec/approval gate; (7) library-level proptest/fuzz generation.

---

## 7. Source list

Repos (cloned on the box): https://github.com/morluto/rea at `79239dc34cd778ce10e559e73f963b3813a4f5f2`; https://github.com/SebastianElvis/rustify at `814777dd96f8c975441a06d950c8b9368e9046c2`; https://github.com/r3dlex/superman at `e50205f7cbe55884e9a2a7c579fa70415a61fbce` (files read via GitHub API: `schema/receipt.v1.json`, `src/merge-ready.ts`, `src/audit.ts`, `test/fixtures/receipt.golden.json`, issues 17 and 37).

Docs (fetched 2026-12-07): https://agentskills.io/specification; https://agent-plugins.org and its `schemas/1.0.0/{plugin,mcp}.schema.json`; https://code.claude.com/docs/en/plugins-reference and /plugin-marketplaces; https://developers.openai.com/codex/plugins/build, /codex/skills, /codex/mcp; https://cursor.com/docs/plugins, /docs/reference/plugins, https://cursor.com/changelog; https://grok.com/news/cursor-is-now-grok-build (30 Nov 2026); https://forum.cursor.com/t/cursor-is-now-grok-build/179623; https://opencode.ai/docs/plugins, /skills, /mcp-servers; https://modelcontextprotocol.io/registry/package-types and /registry/quickstart; https://crates.io/docs/trusted-publishing; https://antigravity.google/docs/skills, /plugins, /build-plugins, /mcp, /customization-discovery, /changelog; https://github.com/immunant/c2rust (README); https://github.com/modelcontextprotocol/rust-sdk (README); crates.io API for every crate in section 3.3 (raw JSON in `/workspace/rea-crabify-research/data/raw_*.json`).

Not done: I did not execute rea or rustify, did not install Frida/Ghidra/c2rust, did not read rea's full TypeScript source, and did not verify a Rust JCS (canonical JSON) crate or an Agent Plugins validator tool. I did not check Antigravity plugin release dates beyond the changelog.
