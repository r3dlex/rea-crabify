# 18: Release 0.1.0, prebuilt binaries and MCP Registry entry

**Milestone:** M7

**What to build:** `crabify 0.1.0` with the full v0 pipeline; prebuilt binaries via `cargo-dist` on GitHub releases; `server.json` published to the MCP Registry (`registryType: cargo`, visible `mcp-name: io.github.r3dlex/crabify` in the crate README); switch the release to crates.io Trusted Publishing and revoke the token (Q5).

**Blocked by:** 01–17, 19–26

**Status:** blocked

**Kind:** infra

- [ ] Red first: a release dry-run job fails when `server.json`'s version differs from the crate version or the README lacks the `mcp-name:` line.
- [ ] A clean-machine smoke test installs the prebuilt binary and runs `crabify doctor`.
- [ ] CHANGELOG and GitHub release notes list what is and is not verified.
