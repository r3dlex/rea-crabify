/// <reference path="../rules.d.ts" />

export default {
  rules: {
    "no-apache-headers": {
      description: "No Apache-2.0 SPDX header or rustify copyright line in crabify's own files",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          const text = await ctx.readFile(file);
          if (/SPDX-License-Identifier:\s*Apache-2\.0/u.test(text) || /Runchao Han/u.test(text)) {
            ctx.report.violation({ message: "Looks like a copied rustify file", file, fix: "Rewrite in your own words and code (ADR 0006)" });
          }
        }
      },
    },
    "no-rustify-skills": {
      description: "No skill directory named rustify*",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (/(?:^|\/)skills\/rustify/u.test(file)) {
            ctx.report.violation({ message: "rustify skill copied", file, fix: "Use crabify-* skills written for this project" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
