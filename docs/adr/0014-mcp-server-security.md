---
Status: accepted (spec PR)
---

# The MCP server is stdio by default and validates Host on HTTP

`crabify mcp` serves over stdio by default. The optional Streamable HTTP mode binds loopback only unless `--allow-non-loopback`, validates the `Host` header on every request and answers 403 when it is not an allowed host (SEP-3609, DNS-rebinding protection), validates `Origin` when present, and requires a per-session bearer token. It never exposes `approve` or any tool that writes gate status directly.

## Consequences

- Not enforceable by Archgate until code exists; ticket 15 carries tests for each rule.
