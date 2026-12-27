/// <reference path="../rules.d.ts" />

const REVIEWED = "docs/spec/unit-receipt.v1.schema.json";
const GENERATED = "schemas/unit-receipt.v1.json";

type Schema = { title?: string; additionalProperties?: unknown; required?: string[]; properties?: Record<string, unknown> };

export default {
  rules: {
    "reviewed-schema-closed": {
      description: "The reviewed schema is crabify.unit-receipt/1 and closed",
      async check(ctx) {
        const schema = JSON.parse(await ctx.readFile(REVIEWED)) as Schema;
        if (schema.title !== "crabify.unit-receipt/1" || schema.additionalProperties !== false) {
          ctx.report.violation({ message: "Reviewed schema must be titled crabify.unit-receipt/1 with additionalProperties false", file: REVIEWED });
        }
      },
    },
    "generated-matches-reviewed": {
      description: "The generated schema has the same top-level properties and required list",
      async check(ctx) {
        if ((await ctx.glob(GENERATED)).length === 0) return;
        const a = JSON.parse(await ctx.readFile(REVIEWED)) as Schema;
        const b = JSON.parse(await ctx.readFile(GENERATED)) as Schema;
        const keys = (s: Schema) => Object.keys(s.properties ?? {}).sort().join(",");
        const req = (s: Schema) => [...(s.required ?? [])].sort().join(",");
        if (keys(a) !== keys(b) || req(a) !== req(b)) {
          ctx.report.violation({ message: "Generated receipt schema drifted from the reviewed contract", file: GENERATED, fix: "Change the spec first (spec PR), then the Rust types" });
        }
      },
    },
  },
} satisfies RuleSet;
