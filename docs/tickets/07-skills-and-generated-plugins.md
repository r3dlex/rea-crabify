# 07: Orchestrator and probe skills, generated plugins for five harnesses

**Milestone:** M3

**What to build:** `skills/crabify/SKILL.md` (orchestrator reading `crabify status`), `skills/crabify-probe/SKILL.md` (including the rea setup step), and `cargo xtask plugins [--check]` generating Claude Code, Codex/Agent Plugins, Grok Build, Antigravity, OpenCode packages and `server.json` from `skills/` + `plugins.toml`.

**Blocked by:** 03

**Status:** blocked

**Kind:** behavior

- [ ] Red first: xtask golden tests: given a fixture `skills/` and `plugins.toml`, the generated files equal committed snapshots for every harness.
- [ ] Red first: `--check` exits 1 when a generated file is edited by hand.
- [ ] Skill frontmatter validates against Agent Skills rules (name = dir, description ≤ 1024, body < 500 lines, < 24 KB).
- [ ] Agent Plugins `mcp.json` has `$schema` and `type: stdio`; Antigravity uses `mcp_config.json`; OpenCode snippet uses `mcp.servers.crabify` with an array `command`.
- [ ] `plugins/.generated` exists; CI runs `cargo xtask plugins --check` (CRB-007 goes active).
- [ ] Skill text is original (CRB-005).
