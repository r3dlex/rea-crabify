# 15: `crabify mcp` server

**Milestone:** M3

**What to build:** an `rmcp` server exposing the helper tools (spec §9) over stdio, with optional Streamable HTTP bound to loopback, Host validation (403 on invalid Host, SEP-3609), Origin validation when present, and a per-session bearer token.

**Blocked by:** 06, 07

**Status:** blocked

**Kind:** behavior

- [ ] Red first: an HTTP request with `Host: evil.example` gets 403; with the right Host and no token gets 401; with both gets 200.
- [ ] Red first: the tool list contains no approve tool and no tool that writes a gate status directly.
- [ ] `--http 0.0.0.0:…` without `--allow-non-loopback` exits 2.
- [ ] stdio round-trip test calls `crabify_status` against a fixture project.
