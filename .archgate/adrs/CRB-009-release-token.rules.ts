/// <reference path="../rules.d.ts" />

const RELEASE = ".github/workflows/release.yml";

export default {
  rules: {
    "token-only-in-release": {
      description: "Only release.yml references the crates.io token",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (file === RELEASE) continue;
          if ((await ctx.readFile(file)).includes("CARGO_REGISTRY_TOKEN")) {
            ctx.report.violation({ message: "crates.io token referenced outside release.yml", file });
          }
        }
      },
    },
    "release-shape": {
      description: "release.yml runs on v* tags and publishes from the release environment",
      async check(ctx) {
        const text = await ctx.readFile(RELEASE);
        if (!/tags:\s*\[\s*["']v\*["']\s*\]/u.test(text)) ctx.report.violation({ message: "release.yml must trigger on v* tags only", file: RELEASE });
        if (!/environment:\s*release\b/u.test(text)) ctx.report.violation({ message: "publish job must use environment: release", file: RELEASE });
        if (/workflow_dispatch|pull_request/u.test(text)) ctx.report.violation({ message: "release.yml must not run on dispatch or PRs", file: RELEASE });
      },
    },
    "no-allow-dirty": {
      description: "No workflow publishes a dirty tree",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if ((await ctx.readFile(file)).includes("--allow-dirty")) ctx.report.violation({ message: "--allow-dirty is not allowed", file });
        }
      },
    },
  },
} satisfies RuleSet;
