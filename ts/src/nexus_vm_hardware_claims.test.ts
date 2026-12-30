import {
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonValue,
  type MessageShape,
} from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}
interface Create extends Vector {
  path: string;
  status: number;
  answer_type?: string;
  answer?: JsonValue;
}
interface Replay {
  id: string;
  first: JsonValue;
  again: JsonValue;
  status: number;
  may_conditional_delete: boolean;
  answer_type: string;
  answer: JsonValue;
}
interface Capability {
  id: string;
  target: string;
  node_status: JsonValue;
  request: JsonValue;
  sent: JsonValue[];
}
interface HostDevice extends Vector {
  shared: boolean;
  accepted: boolean;
  answer?: JsonValue;
}

const { creates, projections, path_fields, replays, capabilities, host_devices } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_vm_hardware_claims.json", import.meta.url), "utf8"),
) as {
  creates: Create[];
  projections: Vector[];
  path_fields: Vector[];
  replays: Replay[];
  capabilities: Capability[];
  host_devices: HostDevice[];
};

const requestSchema = proto.CreateVmRequestSchema;

/** Reads a body strictly, checks what is written after a binary trip, returns it. */
function read<D extends DescMessage>(schema: D, body: JsonValue): MessageShape<D> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** The rules of CreateVmRequest.device_classes; undefined when refused. */
function normalize(classes: string[]): string[] | undefined {
  return classes.every((c) => ["gpu", "npu", "rdma"].includes(c)) ? [...new Set(classes)] : undefined;
}

/** Checks what VmHardware says about when its fields are set. */
function checkHardware({ hardware, state }: proto.Vm) {
  if (!hardware) return;
  const { deviceClasses, resolved, devices } = hardware;
  expect(deviceClasses.length + devices.length).toBeGreaterThan(0);
  expect(normalize(deviceClasses)).toEqual(deviceClasses);
  if (state !== "running") expect(resolved).toEqual([]);
  for (const r of resolved) expect(deviceClasses).toContain(r.class);
  for (const d of devices) {
    expect(d.id).not.toBe("");
    expect(["gpu", "npu", "rdma", "device"]).toContain(d.class);
  }
}

/** What a caller sends to target, given its node status if it answered. */
function createsToSend(req: proto.CreateVmRequest, target: string, status?: proto.NodeStatus) {
  const supported = status?.name === target && status.supportsVmDeviceClasses;
  return req.deviceClasses.length > 0 && !supported ? [] : [req];
}

describe("VM hardware claim vectors", () => {
  it.each(creates)("create $id", ({ path, body, status, answer_type, answer }) => {
    const req = read(requestSchema, body);
    const keyed = path === "/v1/keyed/vms";
    expect(req.idempotencyKey !== "").toBe(keyed);
    const want = normalize(req.deviceClasses);
    expect(status).toBe(want ? 201 : 400);
    if (!want) {
      expect(answer).toBeUndefined();
      return;
    }
    expect(answer_type).toBe((keyed ? proto.CreateVmResponseSchema : proto.VmSchema).typeName);
    const vm = keyed ? read(proto.CreateVmResponseSchema, answer!).vm! : read(proto.VmSchema, answer!);
    checkHardware(vm);
    expect(vm.hardware?.deviceClasses ?? []).toEqual(want);
  });

  it.each(projections)("projection $id", ({ id, body }) => {
    const vm = read(proto.VmSchema, body);
    checkHardware(vm);
    expect(vm.hardware === undefined).toBe(id === "stopped-empty" || id === "running-empty");
  });

  it("pins the fields of the hardware messages", () => {
    const names = (schema: DescMessage) => schema.fields.map((f) => f.name);
    expect(names(proto.VmHardwareSchema)).toEqual(["device_classes", "resolved", "devices"]);
    expect(names(proto.VmResolvedDeviceSchema)).toEqual(["class", "shared"]);
    expect(names(proto.VmHardwareDeviceSchema)).toEqual(["id", "name", "class", "shared"]);
  });

  it.each(path_fields)("has no field for $id", ({ body }) => {
    expect(() => fromJson(proto.VmSchema, body)).toThrow();
  });

  it.each(replays)("replay $id", ({ first, again, status, may_conditional_delete, answer_type, answer }) => {
    const [a, b] = [first, again].map((body) => {
      const req = read(requestSchema, body);
      return { ...req, deviceClasses: normalize(req.deviceClasses)! };
    }) as [proto.CreateVmRequest, proto.CreateVmRequest];
    expect(b.idempotencyKey).toBe(a.idempotencyKey);
    const same = equals(requestSchema, a, b);
    expect(status).toBe(same ? 201 : 409);
    // Only an answer with the VM and its revision allows a cleanup.
    expect(may_conditional_delete).toBe(same);
    if (same) {
      expect(answer_type).toBe(proto.CreateVmResponseSchema.typeName);
      const { vm, revision } = read(proto.CreateVmResponseSchema, answer);
      expect(vm?.hardware?.deviceClasses).toEqual(a.deviceClasses);
      expect(revision).not.toBe(0n);
    } else {
      expect(answer_type).toBe(proto.ProvisioningErrorSchema.typeName);
      const { code } = read(proto.ProvisioningErrorSchema, answer);
      expect(code).toBe(proto.ProvisioningErrorCode.IDEMPOTENCY_CONFLICT);
    }
  });

  it.each(capabilities)("capability $id", ({ target, node_status, request, sent }) => {
    const status = node_status === null ? undefined : fromJson(proto.NodeStatusSchema, node_status);
    const got = createsToSend(read(requestSchema, request), target, status);
    expect(got.map((req) => proto.toWireJson(requestSchema, req))).toEqual(sent);
  });

  it.each(host_devices)("host device $id", ({ body, shared, accepted, answer }) => {
    const schema = proto.CreateHostDeviceRequestSchema;
    if (!accepted) {
      expect(() => fromJson(schema, body)).toThrow();
      return;
    }
    expect(fromJson(schema, body).shared).toBe(shared);
    const dev = read(proto.HostDeviceSchema, answer!);
    expect(dev.shared).toBe(shared);
    expect(dev.class).not.toBe("");
  });

  it("has no class in CreateHostDeviceRequest", () => {
    expect(proto.CreateHostDeviceRequestSchema.fields.map((f) => f.name)).not.toContain("class");
  });
});
