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
    "rea-required-docs": {
      description: "Spec §3.1, ADR 0004, the CLI contract and README say rea is required for every input kind (ADR 0004)",
      async check(ctx) {
        const required = "required runtime dependency for every input kind";
        for (const file of ["docs/spec/spec.md", "docs/adr/0004-rea-default-engine.md", "README.md"]) {
          if (!(await ctx.readFile(file)).includes(required)) {
            ctx.report.violation({ message: `${file} must state that rea is a ${required}`, file });
          }
        }
        if (!(await ctx.readFile("docs/spec/cli.md")).includes("rea and Node 22+ are required")) {
          ctx.report.violation({ message: "cli.md must state that rea and Node 22+ are required", file: "docs/spec/cli.md" });
        }
        for (const file of ["docs/spec/spec.md", "docs/adr/0004-rea-default-engine.md", "docs/spec/cli.md", "README.md", "docs/tickets/03-doctor-and-rea-engine.md"]) {
          const text = await ctx.readFile(file);
          for (const stale of ["required for binary inputs", "required only for binaries", "Source and spec inputs work without rea", "recommended; required for binaries"]) {
            if (text.includes(stale)) {
              ctx.report.violation({ message: `Stale wording "${stale}": rea is required for every input kind`, file });
            }
          }
        }
      },
    },
  },
} satisfies RuleSet;
