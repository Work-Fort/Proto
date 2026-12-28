import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}
interface Request extends Vector {
  type: string;
  observe_only: boolean;
  accepted: boolean;
}

const { requests, vms, explicit_false } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_health_observe_only.json", import.meta.url), "utf8"),
) as {
  requests: Request[];
  vms: (Vector & { may_start: boolean })[];
  explicit_false: (Vector & { type: string; written: JsonValue })[];
};

/** Reads a request, checks what is written after a binary trip, returns its check. */
function request(type: string, body: JsonValue, written: JsonValue) {
  if (type === proto.CreateVmRequestSchema.typeName) {
    const schema = proto.CreateVmRequestSchema;
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, msg)).toEqual(written);
    return msg.healthCheck!;
  }
  const schema = proto.SetVmHealthCheckRequestSchema;
  expect(type).toBe(schema.typeName);
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg;
}

describe("observe-only health check vectors", () => {
  it.each(requests)("request $id", ({ type, body, observe_only, accepted }) => {
    const check = request(type, body, body);
    expect(check.observeOnly).toBe(observe_only);
    expect(!check.observeOnly || check.maxRestarts === 0).toBe(accepted);
  });

  it.each(vms)("vm $id", ({ body, may_start }) => {
    const vm = fromBinary(proto.VmSchema, toBinary(proto.VmSchema, fromJson(proto.VmSchema, body)));
    expect(proto.toWireJson(proto.VmSchema, vm)).toEqual(body);
    expect(vm.healthCheck?.observeOnly ?? false).toBe(may_start);
  });

  it.each(explicit_false)("omits false: $id", ({ type, body, written }) => {
    expect(request(type, body, written).observeOnly).toBe(false);
  });
});
