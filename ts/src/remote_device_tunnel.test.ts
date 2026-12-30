import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  RegisterRemoteDevicesFrameSchema,
  RemoteDeviceLeaseUpdatedFrameSchema,
  RemoteDeviceStreamCloseFrameSchema,
  RemoteDeviceStreamOpenFrameSchema,
  RemoteDeviceStreamReadyFrameSchema,
  RemoteDeviceTunnelErrorFrameSchema,
  RemoteDevicesRegisteredFrameSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/nexus/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("remote device tunnel frames", () => {
  it("round-trips register and registered", () => {
    const register = read(RegisterRemoteDevicesFrameSchema, "remote_device_register.json");
    expect(register.type).toBe("register");
    expect(register.devices.map((d) => d.busy)).toEqual([true, false]);
    const registered = read(RemoteDevicesRegisteredFrameSchema, "remote_device_registered.json");
    expect(registered.type).toBe("registered");
    expect(registered.devices.map((d) => d.id)).toEqual(["rdev_1", "rdev_2"]);
  });

  it("round-trips a granted and an ended lease", () => {
    const granted = read(RemoteDeviceLeaseUpdatedFrameSchema, "remote_device_lease_updated.json");
    expect(granted.lease?.lentBy).toBe("u-1");
    expect(granted.lease?.lastStreamClose?.reason).toBe("busy");
    expect(granted.leaseGeneration).toBe(7n);
    const ended = read(RemoteDeviceLeaseUpdatedFrameSchema, "remote_device_lease_ended.json");
    expect([ended.lease, ended.leaseGeneration]).toEqual([undefined, 7n]);
  });

  it("reads Nexus's null lease as ended", () => {
    const raw = '{"type":"lease_updated","device_id":"rdev_1","lease":null}';
    expect(fromWireJsonString(RemoteDeviceLeaseUpdatedFrameSchema, raw).lease).toBeUndefined();
  });

  it("round-trips the stream frames", () => {
    const open = read(RemoteDeviceStreamOpenFrameSchema, "remote_device_stream_open.json");
    expect([open.streamId, open.deviceId]).toEqual([1, "rdev_1"]);
    expect([open.leaseId, open.leaseGeneration, open.kind, open.recipient]).toEqual(["l1", 7n, "adb", "agent-1"]);
    expect(read(RemoteDeviceStreamReadyFrameSchema, "remote_device_stream_ready.json").streamId).toBe(1);
    const close = read(RemoteDeviceStreamCloseFrameSchema, "remote_device_stream_close.json");
    expect([close.streamId, close.reason]).toEqual([1, "busy"]);
  });

  it("round-trips the error", () => {
    expect(read(RemoteDeviceTunnelErrorFrameSchema, "remote_device_tunnel_error.json").code).toBe("frame_too_large");
  });
});
