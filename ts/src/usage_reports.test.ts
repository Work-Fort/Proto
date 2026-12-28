import { createRegistry, fromJson, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  request_type: string;
  request: JsonValue;
  expect: { response_type: string; response: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/usage_reports.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

const registry = createRegistry(
  proto.UsageReportRequestSchema,
  proto.UsageReportResponseSchema,
  proto.QuotaErrorSchema,
);

/** Reads a body without ignoring anything and checks that it is written back unchanged. */
const check = (type: string, json: JsonValue) => {
  const schema = registry.getMessage(type);
  if (!schema) throw new Error(`${type} is missing in this test`);
  expect(proto.toWireJson(schema, fromJson(schema, json)), type).toEqual(json);
};

const report = (id: string, step = 0) =>
  proto.fromWireJson(
    proto.UsageReportResponseSchema,
    vectors.find((v) => v.id === id)!.steps[step].expect.response,
  );

describe("usage report vectors", () => {
  it.each(vectors)("$id", ({ steps }) => {
    for (const s of steps) {
      check(s.request_type, s.request);
      check(s.expect.response_type, s.expect.response);
    }
  });

  it("tells unknown from 0", () => {
    const native = report("native-paired").totals!;
    expect(native).toMatchObject({ total: 3050n, turnCount: 1n, responseCount: 2n, errorTurnCount: 0n });
    expect(native.cacheWrite5m).toBeUndefined();
    expect(native.cacheWrite1h).toBeUndefined();
    expect(native.reasoning).toBeUndefined();
    const limited = report("limit-first").totals!;
    expect(limited).toMatchObject({ turnCount: 1n, errorTurnCount: 1n });
    expect(limited.total).toBeUndefined();
    expect(report("missing-and-zero").rows[0].metrics!.cacheWrite5m).toBe(0n);
  });

  it("reads typed keys", () => {
    const keys = report("account-collision").rows.map((r) => r.key!.value);
    expect(keys).toMatchObject([
      { case: "account", value: { provider: "claude", account: "sub-a" } },
      { case: "account", value: { provider: "openai-chatgpt", account: "sub-a" } },
    ]);
    expect(report("two-teams").rows.at(-1)!.key!.value).toEqual({ case: "unattributed", value: true });
  });
});
