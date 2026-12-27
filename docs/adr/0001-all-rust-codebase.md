---
Status: accepted (spec PR)
---

# Every line of crabify is Rust; external engines are called, never bundled

André asked for the whole project to be written in Rust "to not defeat the purpose". crabify's crates, xtask and build logic are Rust; skills are Markdown data; manifests are generated JSON/TOML. Heavy engines that are not Rust (rea on Node, Ghidra on Java, c2rust's LLVM, miri, kani) are optional, user-installed tools that crabify detects at runtime and invokes by MCP or subprocess. The repo tracks no shell, Python, JS or TS source except Archgate rule files, which are development governance and not shipped in the crate (open question Q2).

## Considered Options

- Port the needed parts of rea to Rust: rejected, rea is ~1.6M lines of TypeScript orchestrating Java/Python/Swift bridges; and André wants crabify to build on rea, not replace it (ADR 0004).
- Ship a JS/TS OpenCode plugin: rejected; OpenCode gets skills + MCP config instead.

## Consequences

- "Fully Rust" is a claim about the code base, stated precisely in the README.
- Enforced by CRB-001 (no tracked `*.sh`, `*.py`, `*.js`, `*.ts`, `package.json` outside `.archgate/`; no vendored third-party tool trees).
