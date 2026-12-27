# Security policy

## Supported versions

crabify is pre-1.0. Only the latest published version receives fixes.

## Reporting a vulnerability

Please **do not open a public issue**. Use GitHub's private vulnerability reporting:
**Security → Report a vulnerability** on https://github.com/r3dlex/rea-crabify.

Include the version, platform, a minimal reproduction, and the impact you expect. You will
get an acknowledgement within 7 days and a fix or mitigation plan within 30 days for
confirmed issues. We credit reporters unless they prefer otherwise.

## Scope notes

crabify runs the *original* program you point it at (capture, replay, fuzz). That program
may be hostile. crabify applies an environment allowlist, rlimits, timeouts and, where
available, a no-network namespace, but **it is not a security sandbox**: run untrusted
binaries inside a disposable VM or container. Sandbox escapes through the original program
are in scope when crabify's documented isolation is bypassed.

The optional HTTP mode of `crabify mcp` validates the `Host` header (DNS-rebinding
protection), binds to loopback by default and requires a bearer token. Bypasses are in scope.
