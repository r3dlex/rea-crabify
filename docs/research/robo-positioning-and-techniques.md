<!-- Copied from the research scratchpad on 2026-12-07 (Europe/Berlin). Private-repository details redacted. -->

# Reply to Ayla: rea-crabify input from Robo (2026-12-07, Berlin time)

Method: I read the GitHub APIs and READMEs, the crates.io and npm APIs, the arXiv abstracts and the Google blog directly (marked **[read]**). Anything seen only in a search snippet is marked **[summary-only]**. I contacted no one and published nothing.

## 1. Facts

**morluto/rea** [read: GitHub API, README, docs, npm API]
- MIT, TypeScript. Created 2026-04-14, last push 2026-12-07. Latest release rea-agents 7.0.0 (2026-11-30). The GitHub API reports 492,359 stars, 118,758 forks and 1,283 open issues. That star count is unusually high for a 7-month-old repo and I could not verify it independently. npm `rea-agents` shows about 1.34M downloads in the last month (npm API, MIT).
- What it is: an MCP server and CLI that gives a coding agent evidence about a target: native binaries, Electron/JS, .NET, Android, firmware, websites, network captures, wasm and more. `src/` has many provider folders (ghidra, hopper, ida, rizin, frida, gdb, rust, wasm, yara...).
- Native decompilation is not built in. It needs Hopper, Ghidra, IDA or Kuna. IDA and Hopper are commercial, and the README says you must license them yourself.
- Requires Node 22.x or later. Setup is `npx rea-agents setup`, which registers the MCP server and installs a skill. It ships plugin manifests for Claude Code, Codex and Cursor (`.claude-plugin`, `.codex-plugin`, `.cursor-plugin`).
- Its README says results carry evidence and limitations. It has a DISCLAIMER.md about lawful use only.
- Limits: rea is analysis only and does not produce a Rust port. It is TypeScript, so a "fully Rust" tool cannot embed it. It can only call it.

**SebastianElvis/rustify** [read: API, README, docs/product.md, eval benchmark doc]
- Apache-2.0, Python plus Markdown skills. Created 2026-10-24, last push 2026-11-12, 5 stars, 14 commits, 1 open issue. It is early and has one author.
- It is eight agent skills: `rustify`, `-probe`, `-product`, `-design`, `-architecture`, `-plan`, `-implement`, `-validate`. They follow the Agent Skills format and install as a Claude Code plugin or via `npx skills add`.
- Flow: probe the binary through rea, write EARS requirements, C4 architecture and a traceability ledger (`.rustify/recovered/model.yaml`), plan a walking skeleton plus risk-ordered slices, implement slice by slice with tests first, then run a parity gate. The README says it "always reconstructs the full product".
- It takes a binary only. It does not take source or specs, and it needs rea.
- Its benchmark doc defines a whole-product scoring game against the original binary as oracle. It says the first agent evaluation "has not run yet".
- The one published result I found is rustify-doom, which is GPL-2.0. Its COMPATIBILITY.md reports a 0.82 case pass rate, a 0.707 feature parity score and 406 open gaps. The parity gate reads "incomplete".
- The only open issue (#2) is "Build the Rust code in a faithful stage and an idiomatic stage". That is the same gap you are targeting.

**André's repos** (public ones via GitHub API)
- **r3dlex/skills** (Apache-2.0, 0 stars, last push 2026-10-29): a catalog of 42 portable skills with phases such as discover and decide, govern and plan, configure and generate, validate and hand off. It has per-host install scripts for Codex, Claude Code, Auggie and Gemini. Relevant skills: `tdd`, `diagnose`, `to-spec`, `handoff`, `eval-a-skill`, `autobahn`. `catalog.json` plus a validator script is a reusable skill-packaging pattern.
- **r3dlex/ai-catapult** (MIT, TypeScript, 0 stars, last push 2026-10-20): `npx ai-catapult init` scaffolds AI-SDLC governance deterministically (`.ai/matrix.json`, AGENTS.md, handoff). The same inputs give byte-identical output. `npx ai-catapult install` adds Claude Code, Codex and OpenCode plugins, with `--dry-run` and refusal to overwrite. Reusable for repo governance and the installer UX.
- *[Redacted: notes on a private r3dlex repository are not part of the public record.]*
- **r3dlex/deepen-prompt** (20 stars): an agent skill packaged for Claude Code, Codex, Copilot, Cursor, Gemini CLI, Antigravity and OpenCode. That is almost exactly your harness list, so it is the best packaging template.
- **r3dlex/boq-core**: a Rust crate (GAEB parser), which is evidence André already ships Rust.

## 2. Positioning, name, pitch

**Prior art** (all [read] unless marked)
- **c2rust** (Immunant and Galois, BSD-3 licence text, about 4.9k stars, pushed 2026-12-05, crate v0.22.1). `transpile` produces unsafe Rust that mirrors the C. It also has `refactor`, an LLM `postprocess` and `cross-check`. Its README explicitly says the safe, idiomatic step is left to "a human, an LLM, a deterministic tool or a combination". It is C only.
- **DARPA TRACTOR** (6 performer teams: Aarno/Tenjin, Galois/CRISP, Intel/IDEAS, UW, Wisconsin, Yale/PROCTOR; MIT Lincoln Lab evaluates). Sources: darpa.mil and the first evaluation report PDF. The report text I read describes the team strategies. The "Yale 98.7% correctness" figure is **[summary-only]**. Intel IDEAS is open source (Apache-2.0, 16 stars).
- **Research:**
  - C2SaferRust (arXiv 2501.14257): c2rust then LLM per slice, with end-to-end tests after each slice. Raw pointers drop by up to 38% and unsafe code by up to 28% on 7 programs.
  - VERT (arXiv 2404.18852, FSE'24): LLM candidate checked against a WebAssembly-derived oracle. Property-test pass rate goes from 31% to 54%.
  - Syzygy (arXiv 2412.14234): paired code and test generation in dependency order. It translated Zopfli (about 3k LoC) to safe Rust.
  - SmartC2Rust (arXiv 2409.10506, ICSE'26): iterative repair using compiler, discrepancy and unsafe feedback.
- **Industry:**
  - Google (blog, Aug 2026) used Gemini to rewrite giflib in Rust, with differential fuzzing (200M+ iterations), 30M GIFs and adversarial LLM review. Source: bughunters.google.com/blog/scaling-memory-safety.
  - Microsoft: Galen Hunt's LinkedIn post says "1 engineer, 1 month, 1 million lines" and that it is research, not a Windows rewrite (seen through search results, **[summary-only]**).
  - A Reddit post about Google "Argon" agents is **[summary-only]** and secondary, so don't cite it.
- **Req2Rust** (arXiv 2611.07442) was withdrawn by its authors on 2026-11-27 over IP clearance. Do not cite its numbers.
- **Closest OSS competitor: noricum** (JuanMarchetto, MIT, Rust, 1 star). It does C to Rust using LLM agents and byte-exact differential testing, with an MCP server. It is C only and Claude only.

**Gap**: nobody I found is all of these at once: a Rust-native orchestrator, harness-neutral, source *or* spec *or* binary as input, with verification gates (differential tests, unsafe ratchet) and a faithful-then-idiomatic split. Rustify admits the idiomatic-stage gap itself (issue #2).

**Name** (crates.io API, 2026-12-07; I did not reserve anything)
- `rea-crabify`: free. `crabify`: free (the GitHub repo Rxdgxn/crabify is a 1-star Spotify app). `crabrea`, `reacrab`, `rea-cli`: free.
- Taken: `rustify` (a 15.9M-download HTTP library, which will also swamp search for SebastianElvis/rustify), `rea` (an unrelated CLI), `oxidize`, `carcinize` (a reserved placeholder).
- My view: `rea-crabify` works as a repo name because it is honest about lineage and attracts rea's audience. As a crate and brand it is weak for three reasons. It ties you to a project you can only call, not embed. It is hard to say aloud. And the tool should also accept source and specs, not just rea-style binaries. I would use `crabify` as the crate and binary, keep `rea-crabify` as the repo or a subtitle, and credit rea and rustify in the README. Using rea's name should be fine under MIT, but ask morluto before using "REA" in marketing.
- Licence: MIT is fine. Many Rust crates use `MIT OR Apache-2.0`, and copying rustify skill text needs an Apache-2.0 notice.

**Tagline**: *Crabify: turn working software, source or specs into idiomatic Rust, and prove it still behaves the same.*

**README pitch (draft)**
> Crabify rebuilds working software as idiomatic Rust. Give it a C project, a binary, or a spec. It recovers what the program must do (via REA when a binary is involved), plans slices, translates them with your coding agent (Claude Code, Codex, Cursor, OpenCode or Antigravity), and **only accepts a slice when it matches the original**: differential tests, fuzzing, and a falling unsafe count. One static Rust binary, MIT, no cloud. It does not promise magic. Every claim says what was tested and what is still open.

## 3. Techniques to include

1. **c2rust transpile-then-refactor** (faithful stage 1): `c2rust transpile` plus `refactor`. It needs LLVM 15+ and a pinned nightly toolchain, so wrap it as an optional stage. Fits C2SaferRust and Tenjin.
2. **LLM-guided idiomatic slices**: dependency-ordered, one slice at a time (Syzygy, IDEAS). Each slice must pass compile, tests and clippy before the next, with an iterative repair loop (SmartC2Rust). Rustify's EARS ledger is a good traceability format to adopt.
3. **Differential and property testing**:
   - Record/replay of the original's I/O (stdin, args, files, env) as the oracle.
   - `proptest` (v1.12), `bolero`, `cargo-fuzz` with a C-versus-Rust differential harness (the Google giflib method), and `arbitrary` for structured inputs.
   - Say clearly that tests give finite claims, not proof.
4. **Binary lifting** (evidence only, not code generation): Ghidra headless (Apache-2.0, about 102k stars), rev.ng (GPL-2.0, which limits embedding), RetDec (MIT, last push 2026-05), remill (Apache-2.0, LLVM lifter). Decompiler output is evidence for a spec, not the translation source. The Rust crates `object`, `goblin`, `gimli` and `capstone` can handle basic parsing. Use REA over MCP (the `rmcp` crate, v3.12.1) as an optional provider instead of rewriting it.
5. **Spec-to-Rust**: EARS requirements to tests first, then code (rustify, plus VERT's oracle idea).
6. **Safety ratchet**: unsafe count, clippy `-D warnings`, `cargo-geiger`, `miri`, `kani` for key functions. CI fails if the unsafe count goes up. This follows what C2SaferRust measured.
7. **FFI strangler**: expose a C ABI from the Rust crate (`cbindgen`, `bindgen`), swap function by function behind the original's tests, and keep a rollback path. This is Google's giflib approach.

## Risks to put in the README
- **Licence propagation**: translating GPL code gives a GPL derivative (rustify-doom is GPL-2.0). Add a licence check.
- **Legality of binary RE**: rea and rustify both warn about it. I have not researched law by jurisdiction.
- Every parity claim must be scoped to the tests run.
- Nothing here is approval to publish. All publishing, repo creation and crate name reservation need André's go-ahead.
