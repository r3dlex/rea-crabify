# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- v0 spec, ADRs with Archgate rules, tickets and research notes.
- v0 source languages decided by André (2026-12-07): TypeScript, JavaScript, Python, C,
  C++, Go, Java, C#, Ruby, Shell script (POSIX sh and Bash) and PowerShell, plus binaries
  via rea; Elixir and Erlang are candidates after v0 (spec §4.1, ADR 0017, tickets 19–26).
- rea is a required runtime dependency for every input kind, together with Node 22+
  (ADR 0004; decision relayed through another agent, to be confirmed by André).
- Dedicated self-hosted runner `ned-box-runner-crabify-1` approved and registered.
- Skeleton `crabify` crate answering `--version` and `--help`.
- CI and release workflows, community files.
