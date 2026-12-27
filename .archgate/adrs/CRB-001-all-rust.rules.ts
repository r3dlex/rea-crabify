/// <reference path="../rules.d.ts" />

const FOREIGN = /\.(?:sh|bash|zsh|py|js|mjs|cjs|ts|mts|cts|tsx|jsx)$/u;
const VENDORED = /(?:^|\/)(?:third_party|vendor|node_modules)\//u;

export default {
  rules: {
    "rust-only-sources": {
      description: "No shell, Python, JS or TS source outside .archgate/ (ADR 0001)",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (file.startsWith(".archgate/")) continue;
          if (FOREIGN.test(file) || file.endsWith("package.json")) {
            ctx.report.violation({ message: "Non-Rust source file is not allowed", file, fix: "Write it in Rust (a crabify subcommand or an xtask task)" });
          }
        }
      },
    },
    "no-vendored-tools": {
      description: "External tools are called, never vendored (ADR 0001, 0004)",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (VENDORED.test(file)) {
            ctx.report.violation({ message: "Vendored third-party tree is not allowed", file, fix: "Detect the tool at runtime and document how to install it" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
