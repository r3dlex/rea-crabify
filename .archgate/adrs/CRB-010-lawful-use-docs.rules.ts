/// <reference path="../rules.d.ts" />

export default {
  rules: {
    "responsible-use-files": {
      description: "DISCLAIMER.md and SECURITY.md exist; README links DISCLAIMER and credits rea and rustify",
      async check(ctx) {
        for (const f of ["DISCLAIMER.md", "SECURITY.md"]) {
          if ((await ctx.glob(f)).length === 0) ctx.report.violation({ message: `${f} is missing`, file: f });
        }
        const readme = await ctx.readFile("README.md");
        if (!readme.includes("DISCLAIMER.md")) ctx.report.violation({ message: "README must link DISCLAIMER.md", file: "README.md" });
        if (!readme.includes("morluto/rea") || !readme.includes("SebastianElvis/rustify")) {
          ctx.report.violation({ message: "README must credit morluto/rea and SebastianElvis/rustify", file: "README.md" });
        }
      },
    },
  },
} satisfies RuleSet;
