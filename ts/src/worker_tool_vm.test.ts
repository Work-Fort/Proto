import type { DescMessage } from "@bufbuild/protobuf";
import { timestampDate } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateWorkerToolVmRequestSchema,
  CreateWorkerToolVmResponseSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("worker tool VM", () => {
  it("round-trips the request", () => {
    const req = read(CreateWorkerToolVmRequestSchema, "create_worker_tool_vm_request.json");
    expect(req.spawnAttemptId).toBe("attempt_1");
  });

  it("round-trips the answer", () => {
    const res = read(CreateWorkerToolVmResponseSchema, "create_worker_tool_vm_response.json");
    expect([res.vmId, res.vmName, res.node, res.execToken]).toEqual([
      "vm_1",
      "tool-vm-1",
      "https://nexus.example:8443",
      "nxe_example",
    ]);
    expect(res.execTokenExpiresAt && timestampDate(res.execTokenExpiresAt).toISOString()).toBe(
      "2026-12-31T13:00:00.000Z",
    );
  });

  it("marks only the exec token as a secret", () => {
    const redacted = [CreateWorkerToolVmRequestSchema, CreateWorkerToolVmResponseSchema]
      .flatMap((s) => s.fields)
      .filter((f) => f.proto.options?.debugRedact)
      .map((f) => f.name);
    expect(redacted).toEqual(["exec_token"]);
  });
});
