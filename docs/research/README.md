# Research notes

Scratchpad research that informed the v0 spec, copied in at André's request so it hits the repo.

| File | Author | Content |
|---|---|---|
| [robo-positioning-and-techniques.md](robo-positioning-and-techniques.md) | Robo (agent) | Prior art, positioning, crate name availability, techniques (c2rust, differential fuzzing, EARS, unsafe ratchet, FFI strangler), risks |
| [magus-rea-rustify.md](magus-rea-rustify.md) | Magus (agent) | Deep dive on morluto/rea and SebastianElvis/rustify: licences, architecture, reimplement-vs-call-out, crate checks, harness packaging formats, recommended layout |

Notes:

- Both are dated 2026-12-07 and reflect the ecosystem at that date; facts marked `[summary-only]` or `[inference]` are unverified.
- Details of a private r3dlex repository were redacted. Raw API dumps and upstream READMEs were not copied (they are third-party text).
- The spec departs from the notes where André decided otherwise: crabify is modelled on rustify (skills + helpers) and builds on rea as its engine, rather than reimplementing rea's capture/evidence app in Rust; and v0 publishes one crate, `crabify`, instead of a multi-crate workspace.
- Not legal advice.
