import { createRegistry, fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as flow from "./gen/workfort/flow/v1/push_api_pb.js";
import * as sharkfin from "./gen/workfort/sharkfin/v1/push_api_pb.js";
import * as proto from "./index.js";

interface Step {
  request_type?: string;
  request?: JsonValue;
  message_type?: string;
  message?: JsonValue;
  expect?: { response_type?: string; response?: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_push_api.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

// Every message this package exports: a type that is missing in index.ts fails.
const registry = createRegistry(
  ...Object.values(proto as Record<string, unknown>).filter(
    (v): v is DescMessage =>
      typeof v === "object" && v !== null && (v as { kind?: string }).kind === "message",
  ),
);

describe("flow push vectors", () => {
  it.each(vectors)("$id", ({ steps }) => {
    for (const s of steps) {
      for (const [type, json] of [
        [s.request_type, s.request],
        [s.message_type, s.message],
        [s.expect?.response_type, s.expect?.response],
      ] as const) {
        if (!type) continue;
        const schema = registry.getMessage(type);
        if (!schema) throw new Error(`${type} is not exported`);
        // Without ignoring anything, and written back unchanged.
        expect(proto.toWireJson(schema, fromJson(schema, json!, { registry })), type).toEqual(json);
      }
    }
  });

  it("reads next_cursor as a bigint, from a string or a number", () => {
    const read = (json: JsonValue) =>
      proto.fromWireJson(proto.FlowGetNotificationsResponseSchema, json).nextCursor;
    expect(read({ next_cursor: "9007199254740993" })).toBe(9007199254740993n);
    expect(read({ next_cursor: 104 })).toBe(104n);
    expect(read({})).toBe(0n);
  });

  it("tells the transports apart", () => {
    const { transport } = proto.fromWireJson(proto.FlowRegisterPushEndpointRequestSchema, {
      relay: { registration_id: "reg_1", generation: 1, wake_token: "test-wake-token" },
    });
    expect(transport.case).toBe("relay");
  });
});

// Both packages have the same names: the plain ones stay Sharkfin's.
describe("push exports", () => {
  const index = proto as Record<string, unknown>;
  const names = Object.keys(flow).filter((name) => name in sharkfin);

  it("covers every name", () => {
    expect(names).toContain("PushTransport");
    expect(names).toHaveLength(9);
  });

  it.each(names)("%s", (name) => {
    expect(index[name]).toBe((sharkfin as Record<string, unknown>)[name]);
    expect(index[`Flow${name}`]).toBe((flow as Record<string, unknown>)[name]);
  });
});
