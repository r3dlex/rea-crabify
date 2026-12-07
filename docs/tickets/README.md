# v0 tickets

Vertical slices in build order. Each ticket follows superman's format: Milestone, What to build, Blocked by, Status, Kind, and acceptance items that start with the **Red first** test the `tdd` step writes before `implement`.

| # | Ticket | Milestone | Blocked by |
|---|---|---|---|
| 01 | [CI green and first publish](01-ci-green-and-first-publish.md) | M1 | spec PR, repo, runner, token |
| 02 | [CLI frame and `init`](02-cli-and-project-init.md) | M2 | 01 |
| 03 | [doctor and rea engine adapter](03-doctor-and-rea-engine.md) | M2 | 02 |
| 04 | [receipt schema and verdict](04-receipt-schema-and-verdict.md) | M2 | 02 |
| 05 | [capture and rea import](05-capture-and-rea-import.md) | M2 | 03, 04 |
| 06 | [compare and tracer bullet](06-compare-and-tracer-bullet.md) | M2 | 05 |
| 07 | [skills and generated plugins](07-skills-and-generated-plugins.md) | M3 | 03 |
| 08 | [spec lint and approval gate](08-spec-lint-and-approval.md) | M4 | 06, 07 |
| 09 | [ledger and plan](09-ledger-and-plan.md) | M4 | 08 |
| 10 | [c2rust faithful adapter](10-c2rust-faithful-adapter.md) | M5 | 09 |
| 11 | [idiomatic slices and repair loop](11-idiomatic-slices-and-repair-loop.md) | M5 | 10 |
| 12 | [unsafe ratchet](12-unsafe-ratchet.md) | M5 | 04 |
| 13 | [proptest and differential fuzz](13-proptest-and-differential-fuzz.md) | M6 | 06, 09 |
| 14 | [parity and licence gates](14-parity-gate.md) | M6 | 09, 13 |
| 15 | [MCP server](15-mcp-server.md) | M3 | 06, 07 |
| 16 | [optional miri and kani](16-optional-miri-kani.md) | M6 | 14 |
| 17 | [user manual](17-user-manual.md) | M7 | 06, 07 |
| 18 | [release 0.1.0](18-release-0-1-0.md) | M7 | 01–17 |
