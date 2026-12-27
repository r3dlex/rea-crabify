---
id: CRB-012
title: "The spec, ADR 0017 and tickets agree on the v0 source languages"
domain: crabify
rules: true
files: ["docs/spec/spec.md", "docs/adr/0017-v0-source-languages.md", "docs/tickets/*.md"]
---

Source: docs/adr/0017-v0-source-languages.md

## Decision

The v0 source languages are TypeScript, JavaScript, Python, C, C++, Go, Java, C#, Ruby, Shell script (POSIX sh and Bash) and PowerShell, plus binaries via rea. Elixir and Erlang are candidates after v0. The "v0 source languages" paragraph of spec §4.1 and the decision paragraph of ADR 0017 name every v0 language and no other; each v0 language is covered by a faithful-stage ticket (10 for C, 19–26 for the others).

## Compliance and Enforcement

Rule `v0-language-list`: in the spec §4.1 sentence starting "André decided the v0 source languages" and in ADR 0017's decision paragraph, every v0 language appears before "plus **binaries**", and Elixir and Erlang appear only after it. Rule `language-tickets`: ticket 10 and tickets 19–26 exist and together name every v0 language in their titles.

## References

- docs/adr/0017-v0-source-languages.md
- docs/spec/spec.md
