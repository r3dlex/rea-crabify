# crabify v0 spec

This folder is the reviewed contract for crabify v0. It changes only in spec PRs.

| File | What it holds |
|---|---|
| [spec.md](spec.md) | The full v0 spec: problem, users, product shape, pipeline, gates, CLI, MCP, packaging, security, milestones, open questions |
| [unit-receipt.v1.schema.json](unit-receipt.v1.schema.json) | The reviewed JSON Schema for `crabify.unit-receipt/1`. Ticket 04 generates `schemas/unit-receipt.v1.json` from Rust types and must match it |
| [cli.md](cli.md) | The CLI surface, exit codes and output contract |
| [flow.md](flow.md) | How crabify itself is built: superman + Matt Pocock skills, tests first |

Decisions behind the spec are in [docs/adr/](../adr/) (the "why") and
[.archgate/adrs/](../../.archgate/adrs/) (the enforced rules). Work items are in
[docs/tickets/](../tickets/). Research that informed the spec is in
[docs/research/](../research/).
