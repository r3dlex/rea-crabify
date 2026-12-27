/// <reference path="../rules.d.ts" />

const USES = /^\s*-?\s*uses:\s*([^\s#]+)/gmu;
const REQUIRED = ["cargo fmt --all --check", "-D warnings", "cargo test", "cargo-deny", "trivy", "gitleaks", "cargo publish --dry-run"];

export default {
  rules: {
    "pinned-actions": {
      description: "Every action is pinned to a full commit SHA",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          for (const m of (await ctx.readFile(file)).matchAll(USES)) {
            const ref = m[1];
            if (ref.startsWith("./")) continue;
            if (!/@[0-9a-f]{40}$/u.test(ref)) {
              ctx.report.violation({ message: `Action not pinned by SHA: ${ref}`, file, fix: "Pin to the full commit SHA and keep the tag in a comment" });
            }
          }
        }
      },
    },
    "required-steps": {
      description: "ci.yml runs every required check",
      async check(ctx) {
        const text = await ctx.readFile(".github/workflows/ci.yml");
        for (const needle of REQUIRED) {
          if (!text.includes(needle)) ctx.report.violation({ message: `ci.yml is missing: ${needle}`, file: ".github/workflows/ci.yml" });
        }
      },
    },
    "forks-hosted": {
      description: "Self-hosted runners are only selected for same-repository events",
      async check(ctx) {
        const text = await ctx.readFile(".github/workflows/ci.yml");
        for (const line of text.split(/\r?\n/u)) {
          if (/runs-on:.*self-hosted/u.test(line) && !line.includes("github.event.pull_request.head.repo.full_name == github.repository")) {
            ctx.report.violation({ message: "self-hosted runner reachable from fork PRs", file: ".github/workflows/ci.yml", fix: "Use the same-repository condition with a hosted fallback" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
