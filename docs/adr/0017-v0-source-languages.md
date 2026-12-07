---
Status: accepted (spec PR; languages decided by André on 2026-12-07)
---

# v0 source languages and the per-language faithful stage

v0 accepts source inputs in **TypeScript, JavaScript, Python, C, C++, Go, Java, C#, Ruby, Shell script (POSIX sh and Bash) and PowerShell**, plus **binaries** of any language through rea. **Elixir and Erlang** (both on the BEAM) are candidates for after v0, not v0 scope. Every language goes through the same pipeline and the same gates V1–V11 (ADR 0009, 0011); only stage 1 (faithful) differs:

- **C:** mechanical faithful translation with the optional, user-installed `c2rust transpile` (BSD-3-Clause); fallback to agent-written faithful Rust (ticket 10).
- **All other v0 source languages:** a **behavioural-capture faithful stage**. No mechanical transpiler is required or bundled for them. The baseline is behaviour: golden I/O scenarios recorded by running the original (crabify capture, or rea process capture), plus the original project's own test suite, run with the language's native test runner and converted into characterisation scenarios and characterisation tests. The agent then writes Rust that passes that baseline, tests first. This Rust is the faithful unit: faithful to observed behaviour, not necessarily line-by-line. Its unsafe count is the ratchet baseline, and the idiomatic slices refactor it under the same tests.
- TypeScript and JavaScript share one strategy and one ticket (19); Shell script and PowerShell share one strategy and one ticket (26), recording the interpreter that ran each scenario (`sh`, `bash` or `pwsh`).
- **C++:** c2rust has no C++ support. Candidate optional external tool: [Cpp2Rust](https://github.com/Cpp2Rust/cpp2rust) (MIT), user-installed, never bundled, not adopted for v0; adopting it needs its own decision.

The original language toolchain (for example `node`, `python`, `go`, a JDK, the .NET SDK, `ruby`, `bash`, `pwsh`, a C/C++ compiler) builds and runs the original. It is user-installed and optional: without it, the original cannot be run, so V4 and V6 are `unarmed` with the reason, never `pass` (ADR 0005).

## Considered Options

- Mechanical transpilers per language: rejected for v0. Beyond c2rust (C) there is no mature, licence-compatible transpiler to Rust for these languages that crabify would depend on; the behavioural baseline gives the same guarantee the gates check (equal observable behaviour).
- Restrict v0 to C sources, binaries and specs: rejected by André's language list (open question Q8, resolved 2026-12-07).
- One ticket per language: not needed where languages share a runtime and strategy (TypeScript/JavaScript; Shell script/PowerShell).

## Consequences

- The receipt's `translation.stages[].strategy` stays `c2rust|agent|spec-driven`; the behavioural-capture path records `agent`, and `tool` names any external tool used. The source language is recorded in `.crabify/config.toml`.
- Examples per language are written for this repo under a permissive licence (the `examples/toy-wc` pattern, ticket 06); no third-party test data.
- Enforced by CRB-012: the spec's v0 language list, this ADR and the language tickets name every v0 language and keep Elixir and Erlang out of the v0 list.
