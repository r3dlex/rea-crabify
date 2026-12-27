/// <reference path="../rules.d.ts" />

export default {
  rules: {
    "crabify-name": {
      description: "crates/crabify/Cargo.toml names the crate crabify",
      async check(ctx) {
        const text = await ctx.readFile("crates/crabify/Cargo.toml");
        if (!/^name\s*=\s*"crabify"\s*$/mu.test(text)) {
          ctx.report.violation({ message: "Crate must be named crabify (ADR 0003)", file: "crates/crabify/Cargo.toml" });
        }
      },
    },
    "workspace-mit": {
      description: "The workspace licence is MIT",
      async check(ctx) {
        if (!/^license\s*=\s*"MIT"\s*$/mu.test(await ctx.readFile("Cargo.toml"))) {
          ctx.report.violation({ message: "Workspace licence must be MIT (ADR 0006)", file: "Cargo.toml" });
        }
      },
    },
    "others-unpublished": {
      description: "Every member other than crabify sets publish = false",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (file === "Cargo.toml" || file === "crates/crabify/Cargo.toml") continue;
          if (!/^publish\s*=\s*false\s*$/mu.test(await ctx.readFile(file))) {
            ctx.report.violation({ message: "Only crabify is published in v0", file, fix: "Add publish = false" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
