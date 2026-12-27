/// <reference path="../rules.d.ts" />

export default {
  rules: {
    "ticket-fields": {
      description: "Tickets carry Status, Blocked by, Kind and a Red first item (tests before implementation)",
      async check(ctx) {
        for (const file of ctx.scopedFiles) {
          const text = await ctx.readFile(file);
          for (const field of ["**Status:**", "**Blocked by:**", "**Kind:**"]) {
            if (!text.includes(field)) ctx.report.violation({ message: `Ticket is missing ${field}`, file });
          }
          if (!/^- \[[ x]\] Red first/mu.test(text)) {
            ctx.report.violation({ message: "Ticket has no `Red first` acceptance item", file, fix: "Start with the failing test the tdd step writes" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
