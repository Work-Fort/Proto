import { createRegistry, fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  request_type?: string;
  request?: JsonValue;
  expect?: { response_type?: string; response?: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/worker_enrollment.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

// Every message this package exports: a type that is missing in index.ts fails.
const registry = createRegistry(
  ...Object.values(proto as Record<string, unknown>).filter(
    (v): v is DescMessage =>
      typeof v === "object" && v !== null && (v as { kind?: string }).kind === "message",
  ),
);

describe("worker enrollment vectors", () => {
  it.each(vectors)("$id", ({ steps }) => {
    for (const s of steps) {
      for (const [type, json] of [
        [s.request_type, s.request],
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

  it("reads a lease without active as inactive", () => {
    const lease = proto.fromWireJson(proto.WorkerAttemptLeaseSchema, { attempt_id: "att-a" });
    expect([lease.active, lease.leaseGeneration]).toEqual([false, 0n]);
  });

  it("refuses a negative lease generation", () => {
    expect(() =>
      proto.fromWireJson(proto.BeginWorkerAttemptEnrollmentRequestSchema, {
        lease_generation: "-1",
      }),
    ).toThrow();
  });
});
