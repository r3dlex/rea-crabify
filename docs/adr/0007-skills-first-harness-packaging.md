---
Status: accepted (spec PR)
---

# One skills source, generated packages for every harness

The product is a set of Agent Skills plus the `crabify` helper binary, like rustify. Skills are written once in `skills/<name>/SKILL.md`. `cargo xtask plugins` reads `skills/` and `plugins.toml` and generates committed packages under `plugins/` for Claude Code, Codex (Agent Plugins 1.0.0), Grok Build (formerly Cursor), Antigravity (`.antigravity-plugin/`, `mcp_config.json`), OpenCode (skills + `mcp.servers` snippet) and an MCP Registry `server.json` with `registryType: cargo`. Every package registers the same MCP stanza `crabify mcp`. `--check` fails CI on drift.

## Considered Options

- Hand-maintained manifests per harness (rea's approach): rejected, harness formats are churning (Grok Build rename 2026-11-30, Agent Plugins 1.0.0, Antigravity v2.x).

## Consequences

- A format change is a one-file edit in xtask.
- Enforced by CRB-007 (once `plugins/` exists, it carries `plugins/.generated` written by xtask and CI runs `cargo xtask plugins --check`).
