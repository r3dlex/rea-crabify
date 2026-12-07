# 08: EARS spec lint and the human approval gate

**Milestone:** M4

**What to build:** `crabify-spec` skill; `spec lint` (EARS patterns, `REQ-NNN` ids, each requirement linked to evidence or marked `unknown`); `approve` (TTY only, shows sha256, records name/time/statement); gate V1.

**Blocked by:** 06, 07

**Status:** blocked

**Kind:** behavior

- [ ] Red first: lint rejects a requirement without a trigger/response shape and one without evidence or `unknown`.
- [ ] Red first: `approve` with non-TTY stdin exits 2 and writes nothing.
- [ ] Editing one byte of `requirements.md` after approval turns V1 to `fail`.
- [ ] The MCP tool list (when ticket 15 lands) contains no approve tool; a test pins this.
