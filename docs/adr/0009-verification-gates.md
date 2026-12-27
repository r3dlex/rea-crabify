---
Status: accepted (spec PR)
---

# Gates V1–V11, honest "unarmed", no waivers

A unit passes only when no gate fails and no required gate is unarmed (spec §8). Required: spec approved, build, fmt+clippy `-D warnings`, differential replay of captured scenarios (including rea captures), property tests, differential fuzz when the original is executable, unsafe ratchet, parity/traceability, licence. Optional: miri, kani. Gate status can only be written by crabify helpers. Tests give finite evidence; the receipt's `limitations` say what was not tested.

## Considered Options

- Self-reported success by the agent (rustify's gate checks "declared evidence consistency"): rejected.
- Waivers: rejected, as in superman.

## Consequences

- Not enforceable by Archgate (runtime behaviour); enforced by the verdict-policy tests in ticket 04 and by the MCP server never exposing a "set gate" tool.
