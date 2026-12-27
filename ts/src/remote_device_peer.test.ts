import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ConfirmRemoteDevicePeerLeaseRequestSchema,
  ConfirmRemoteDevicePeerLeaseResponseSchema,
  CreateRemoteDevicePeerBridgeRequestSchema,
  CreateRemoteDevicePeerBridgeResponseSchema,
  DeleteRemoteDevicePeerBridgeRequestSchema,
  NotifyRemoteDevicePeerLeaseEndedRequestSchema,
  PeerExtendRemoteDeviceLeaseRequestSchema,
  PeerLeaseRemoteDeviceRequestSchema,
  PeerUnleaseRemoteDeviceRequestSchema,
  QueryLocalRemoteDevicesRequestSchema,
  QueryLocalRemoteDevicesResponseSchema,
  RemoteDevicePeerErrorCode,
  RemoteDevicePeerErrorSchema,
  RemoteDevicePeerStreamCloseFrameSchema,
  RemoteDevicePeerStreamOpenRequestSchema,
  RemoteDevicePeerStreamOpenResponseSchema,
  ResolveRemoteDevicePeerVmRequestSchema,
  ResolveRemoteDevicePeerVmResponseSchema,
  UpdateRemoteDevicePeerBridgeRequestSchema,
  UpdateRemoteDevicePeerBridgeResponseSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const url = new URL(`../../samples/nexus/v1/remote_device_peer_${name}.json`, import.meta.url);
  const raw = readFileSync(url, "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("remote device peer messages", () => {
  it("round-trips the local query", () => {
    const request = read(QueryLocalRemoteDevicesRequestSchema, "query_request");
    expect(request.caller?.credentialScopes).toEqual(["device:use"]);
    const { devices } = read(QueryLocalRemoteDevicesResponseSchema, "query_response");
    expect(devices.map((d) => d.activeLeaseGeneration)).toEqual([7n, 0n]);
  });

  it("round-trips the lease calls", () => {
    expect(read(PeerLeaseRemoteDeviceRequestSchema, "lease_request").caller?.originNodeId).toBe("node-c");
    expect(read(PeerExtendRemoteDeviceLeaseRequestSchema, "extend_request").expectedLeaseGeneration).toBe(7n);
    expect(read(PeerUnleaseRemoteDeviceRequestSchema, "unlease_request").leaseGeneration).toBe(7n);
  });

  it("round-trips VM resolution and bridges", () => {
    expect(read(ResolveRemoteDevicePeerVmRequestSchema, "resolve_vm_request").vmRef).toBe("build-vm");
    expect(read(ResolveRemoteDevicePeerVmResponseSchema, "resolve_vm_response").vmInstanceId).toBe("run-1");
    expect(read(CreateRemoteDevicePeerBridgeRequestSchema, "bridge_create_request").vmInstanceId).toBe("run-1");
    expect(read(CreateRemoteDevicePeerBridgeResponseSchema, "bridge_create_response").endpoint).toBe("10.0.0.1:5555");
    expect(read(UpdateRemoteDevicePeerBridgeRequestSchema, "bridge_update_request").caller?.subject).toBe("u-1");
    expect(read(UpdateRemoteDevicePeerBridgeResponseSchema, "bridge_update_response").leaseGeneration).toBe(7n);
    expect(read(DeleteRemoteDevicePeerBridgeRequestSchema, "bridge_delete_request").reason).toBe("released");
  });

  it("round-trips lease confirmation and end", () => {
    expect(read(ConfirmRemoteDevicePeerLeaseRequestSchema, "confirm_request").vmNodeId).toBe("node-b");
    expect(read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response").active).toBe(true);
    const stale = read(ConfirmRemoteDevicePeerLeaseResponseSchema, "confirm_response_stale");
    expect(stale.active).toBe(false);
    expect(stale.error?.code).toBe(RemoteDevicePeerErrorCode.STALE_GENERATION);
    expect(read(NotifyRemoteDevicePeerLeaseEndedRequestSchema, "lease_ended_request").reason).toBe("vm stopped");
  });

  it("round-trips the stream frames and the error", () => {
    expect(read(RemoteDevicePeerStreamOpenRequestSchema, "stream_open_request").leaseGeneration).toBe(7n);
    expect(read(RemoteDevicePeerStreamOpenResponseSchema, "stream_open_response").ok).toBe(true);
    expect(read(RemoteDevicePeerStreamOpenResponseSchema, "stream_open_response_refused").ok).toBe(false);
    expect(read(RemoteDevicePeerStreamCloseFrameSchema, "stream_close").side).toBe("tcp");
    expect(read(RemoteDevicePeerErrorSchema, "error").code).toBe(RemoteDevicePeerErrorCode.VM_INSTANCE_MISMATCH);
  });
});
