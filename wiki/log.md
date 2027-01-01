# Wiki Update Log

Record newest-first `YYYY-MM-DD` headings with one PR-number-keyed entry per PR before review.

## 2026-12-31

* [#4](https://github.com/r3dlex/rea-crabify/pull/4): adds the CI tool-assets manifest, extends `identity.agent.app.repos` to the App installation coverage, and bootstraps the runner preflight and the checksum-locked pinned deno into `superman.yml` so `superman doctor` and `gate ci` can run on every leg.
  Extends the same PR with the Rust gate posture: `gates.mutation` declares Rust and the TypeScript archgate rule files unmeasured with their behavior gates named, `.superman/ci/mutation-delegations.json` declares the G4/G5/G8/G9 n/a and G12 unarmed verdicts per stage and leg and delegates G11 to the linux-x64 leg, `.superman/ci/mutation-dispositions.json` starts the reviewed disposition inventory, `biome.json` arms G10 with the reviewed advisory ceilings, `gates.comments.sources.rust` is declared n/a until a ticket resolves the skeleton's documentation comments (the rustc-based external source is ready to drop in), and the six YAML prose comments the first CI receipt named are removed. Verified with superman 0.1.0 at the runner pin c326803: G1, G2, G4, G5, G6, G8, G9, G10, G12 and G13 pass; G3 (knip provisioning), G7 (the skills directory collides with the crabify product-skills plan in ticket 07) and G11 (the dependency scan requires pnpm-lock.yaml) remain owner decisions.
