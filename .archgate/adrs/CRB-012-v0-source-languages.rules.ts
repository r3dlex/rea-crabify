/// <reference path="../rules.d.ts" />

const V0 = ["TypeScript", "JavaScript", "Python", "C", "C++", "Go", "Java", "C#", "Ruby", "Shell script", "PowerShell"];
const AFTER_V0 = ["Elixir", "Erlang"];

function hasWord(text: string, word: string): boolean {
  const escaped = word.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
  return new RegExp(`(?<![\\w+#])${escaped}(?![\\w+#])`, "u").test(text);
}

function splitAtBinaries(paragraph: string): [string, string] | undefined {
  const idx = paragraph.search(/plus\s+\*{0,2}binaries\*{0,2}/u);
  if (idx < 0) return undefined;
  return [paragraph.slice(0, idx), paragraph.slice(idx)];
}

export default {
  rules: {
    "v0-language-list": {
      description: "Spec §4.1 and ADR 0017 list exactly the v0 source languages; Elixir and Erlang only as after-v0 candidates",
      async check(ctx) {
        const spec = await ctx.readFile("docs/spec/spec.md");
        const specStart = spec.indexOf("André decided the v0 source languages");
        const adr = await ctx.readFile("docs/adr/0017-v0-source-languages.md");
        const adrStart = adr.indexOf("v0 accepts source inputs in");
        const targets: [string, string][] = [
          ["docs/spec/spec.md", specStart < 0 ? "" : spec.slice(specStart, spec.indexOf("\n\n", specStart))],
          ["docs/adr/0017-v0-source-languages.md", adrStart < 0 ? "" : adr.slice(adrStart, adr.indexOf("\n\n", adrStart))],
        ];
        for (const [file, paragraph] of targets) {
          const parts = paragraph === "" ? undefined : splitAtBinaries(paragraph);
          if (!parts) {
            ctx.report.violation({ message: "Missing the v0 source-language paragraph ('… plus binaries …')", file, fix: "Restore the §4.1 / ADR 0017 language paragraph" });
            continue;
          }
          const [v0Part, afterPart] = parts;
          for (const lang of V0) {
            if (!hasWord(v0Part, lang)) ctx.report.violation({ message: `v0 source language missing from the list: ${lang}`, file });
          }
          for (const lang of AFTER_V0) {
            if (hasWord(v0Part, lang)) ctx.report.violation({ message: `${lang} is a candidate after v0 but is listed as a v0 source language`, file });
            if (!hasWord(afterPart, lang)) ctx.report.violation({ message: `${lang} should be named as a candidate after v0`, file });
          }
        }
      },
    },
    "language-tickets": {
      description: "Ticket 10 and tickets 19–26 together cover every v0 source language",
      async check(ctx) {
        const files = (await ctx.glob("docs/tickets/*.md")).filter((f) => /\/(?:10|19|2[0-6])-/u.test(f));
        let titles = "";
        for (const f of files) titles += (await ctx.readFile(f)).split(/\r?\n/u)[0] + "\n";
        for (const lang of V0) {
          if (!hasWord(titles, lang)) {
            ctx.report.violation({ message: `No faithful-stage ticket (10, 19–26) is titled for v0 source language: ${lang}`, file: "docs/tickets/README.md" });
          }
        }
      },
    },
  },
} satisfies RuleSet;
