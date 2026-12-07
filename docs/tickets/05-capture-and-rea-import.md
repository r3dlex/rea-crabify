# 05: Scenario capture and rea capture import

**Milestone:** M2

**What to build:** `capture run <scenario.toml>` runs the original in the sandbox (temp dir, env allowlist, rlimits, timeout, no-network namespace when available) and records argv, stdin, files, exit code, stdout, stderr. `capture import-rea <evidence-id>` fetches a rea process capture / evidence bundle and converts it to scenarios plus evidence refs.

**Blocked by:** 03, 04

**Status:** blocked

**Kind:** behavior

- [ ] Red first: capturing a fixture program (built in the test from a tiny Rust source) records the expected stdout/exit and a stable digest.
- [ ] Red first: an inherited secret env var is absent inside the run; a CPU-bound fixture is killed at the timeout and recorded as `timeout`.
- [ ] Receipt sandbox field is `namespaced`, `degraded` or `rlimits-only` according to the host, tested with a fake capability probe.
- [ ] Import from a fake rea MCP server turns one capture into a scenario and an evidence ref with the rea evidence id and digest.
- [ ] Refuses to run as root without `--i-know-this-runs-as-root`.
