import { createRegistry, fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  request_type?: string;
  request?: JsonValue;
  message_type?: string;
  message?: JsonValue;
  expect?: { response_type?: string; response?: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/push_relay.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

// Every message this package exports: a type that is missing in index.ts fails.
const registry = createRegistry(
  ...Object.values(proto as Record<string, unknown>).filter(
    (v): v is DescMessage =>
      typeof v === "object" && v !== null && (v as { kind?: string }).kind === "message",
  ),
);

describe("push relay vectors", () => {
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

  it("reads the string version of an FCM data message", () => {
    const wake = proto.fromWireJson(proto.WakeEnvelopeSchema, { v: "1", route: "reg_1" });
    expect(JSON.stringify(proto.toWireJson(proto.WakeEnvelopeSchema, wake))).toBe(
      '{"v":1,"route":"reg_1"}',
    );
  });

  it("tells the transports apart", () => {
    const { transport } = proto.fromWireJson(proto.RegisterPushEndpointRequestSchema, {
      unifiedpush: { endpoint_url: "https://unifiedpush.example.com/test" },
    });
    expect(transport.case).toBe("unifiedpush");
  });
});
