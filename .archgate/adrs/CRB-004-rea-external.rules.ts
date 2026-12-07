/// <reference path="../rules.d.ts" />

const NODE_MANIFEST = /(?:^|\/)(?:package\.json|package-lock\.json|pnpm-lock\.yaml|yarn\.lock)$/u;
const REA_COPY = /(?:^|\/)rea\//u;

export default {
  rules: {
    "no-rea-copy": {
      description: "No vendored rea and no Node manifests (ADR 0004)",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (file.startsWith("docs/")) continue;
          if (NODE_MANIFEST.test(file) || REA_COPY.test(file)) {
            ctx.report.violation({ message: "rea must stay external", file, fix: "Call rea over MCP or its CLI; document `npx rea-agents setup`" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
