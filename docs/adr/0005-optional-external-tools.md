---
Status: accepted (spec PR)
---

# Optional external tools are adapters that fail honestly

c2rust, Ghidra/IDA/Hopper (via rea), cargo-fuzz, miri, kani and cargo-geiger are optional. Each sits behind a Rust trait with a subprocess or MCP implementation and a test fake. crabify never downloads or installs them; it finds them on PATH or configured paths and records the exact path and version in the receipt. A missing optional tool makes its gate `unarmed` with a reason, never `pass`; a missing tool needed by a required gate makes the verdict fail (exit 4).

## Consequences

- Users can start with only Rust installed for spec inputs.
- Not enforceable by Archgate beyond CRB-001; enforced by tests of the verdict policy (ticket 04).
