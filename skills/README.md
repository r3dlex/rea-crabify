# Skills (single source)

Agent Skills for crabify live here, one directory per skill with a `SKILL.md`. They are written once and packaged for every harness by `cargo xtask plugins` (ADR 0007). Nothing here is hand-copied into `plugins/`.

Planned v0 skills (spec §5 and §10):

| Skill | Phase | Ticket |
|---|---|---|
| `crabify` | orchestrator: reads `crabify status`, picks the next phase, never skips one | 07 |
| `crabify-probe` | identify target, licence and authorisation; install/check rea; capture scenarios and rea evidence | 07 |
| `crabify-spec` | EARS requirements linked to evidence; stops for human approval | 08 |
| `crabify-design` | crate layout, API, error model, FFI boundary | 09 |
| `crabify-plan` | dependency- and risk-ordered units, walking skeleton first | 09 |
| `crabify-faithful` | stage 1: c2rust (C) or the behavioural-capture faithful stage (other v0 source languages, ADR 0017), tests first | 10, 19–26 |
| `crabify-idiomatic` | stage 2: idiomatic slices with a bounded repair loop | 11 |
| `crabify-validate` | run gates V1–V11 and build the unit receipt | 14 |

All skill text is original to crabify (ADR 0006).
