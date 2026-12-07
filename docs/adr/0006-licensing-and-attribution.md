---
Status: accepted (spec PR)
---

# MIT, clean reimplementation, credit rea and rustify, no GPL

crabify is MIT, © André Burgstahler (r3dlex). It reimplements ideas from rustify (Apache-2.0, Runchao Han) and rea (MIT, © 2026 morluto) in new Rust code and new skill text; **no file is copied from either**, so no Apache-2.0 file-level duties arise. Both are credited in the README and THIRD_PARTY_NOTICES as courtesy. No GPL/LGPL/AGPL crate (e.g. `unicorn-engine`) and no GPL test data (e.g. rustify's base64/doom eval tracks) enter the repo; `cargo-deny` enforces a permissive licence allowlist. Not legal advice; a lawyer review before 0.1.0 is recommended.

## Considered Options

- Copy rustify's skills and adapt them: rejected, brings Apache-2.0 per-file bookkeeping and close paraphrase risk.
- `MIT OR Apache-2.0`: open question Q3.

## Consequences

- Enforced by CRB-002 (deny.toml allowlist has no GPL-family licence; no Cargo.toml names `unicorn-engine`) and CRB-005 (no `SPDX-License-Identifier: Apache-2.0` header or rustify-derived file in `crates/`, `skills/`, `xtask/`).
