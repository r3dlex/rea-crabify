---
Status: accepted (spec PR)
---

# A named human approves the extracted spec at an exact hash

rustify has no human checkpoint between recovered requirements and code. crabify requires `crabify approve`: interactive TTY only, shows the spec sha256 and a summary, records name, time and statement in `.crabify/spec/approval.json`. Any later edit to the spec invalidates the approval (gate V1). The MCP server never exposes `approve`, and the command refuses non-TTY stdin.

## Consequences

- An agent cannot approve its own spec through crabify.
- Not enforceable by Archgate; enforced by tests in ticket 08.
