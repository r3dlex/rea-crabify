/// <reference path="../rules.d.ts" />

const GPL = /\b(?:A|L)?GPL-/u;

export default {
  rules: {
    "deny-allowlist-permissive": {
      description: "deny.toml exists and its licence allowlist has no GPL-family entry",
      async check(ctx) {
        if ((await ctx.glob("deny.toml")).length === 0) {
          ctx.report.violation({ message: "deny.toml is missing", file: "deny.toml", fix: "Restore the cargo-deny configuration" });
          return;
        }
        const text = await ctx.readFile("deny.toml");
        const allow = /allow\s*=\s*\[([\s\S]*?)\]/u.exec(text)?.[1] ?? "";
        if (allow.trim() === "") {
          ctx.report.violation({ message: "deny.toml has no [licenses] allow list", file: "deny.toml", fix: "List the permitted SPDX identifiers" });
        }
        if (GPL.test(allow)) {
          ctx.report.violation({ message: "GPL-family licence in the allowlist", file: "deny.toml", fix: "Remove it; GPL code may only be an external tool (ADR 0006)" });
        }
      },
    },
    "no-unicorn": {
      description: "No crate depends on unicorn-engine (GPL-2.0)",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          if (!file.endsWith("Cargo.toml")) continue;
          if (/unicorn-engine/u.test(await ctx.readFile(file))) {
            ctx.report.violation({ message: "unicorn-engine is GPL-2.0", file, fix: "Use it only as a user-installed external tool, if at all" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
