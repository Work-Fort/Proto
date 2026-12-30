import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { RemoteDeviceEndpointSnapshotSchema, fromWireJsonString, toWireJson } from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = (name: string) => {
  const url = new URL(`../../samples/nexus/v1/${name}.json`, import.meta.url);
  const raw = readFileSync(url, "utf8");
  const msg = fromWireJsonString(RemoteDeviceEndpointSnapshotSchema, raw);
  expect(toWireJson(RemoteDeviceEndpointSnapshotSchema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("remote device endpoint snapshot", () => {
  it("round-trips the empty snapshot written before boot", () => {
    const empty = read("remote_device_endpoints_empty");
    expect(empty.revision).toBe(1n);
    expect(empty.endpoints).toEqual([]);
  });

  it("round-trips a snapshot with leases", () => {
    const { vmInstanceId, revision, endpoints } = read("remote_device_endpoints");
    expect(vmInstanceId).toBe("run-1");
    expect(revision).toBe(2n);
    expect(endpoints.map((e) => e.endpoint)).toEqual(["10.0.0.1:5555", "10.0.0.1:5556"]);
    expect(endpoints.map((e) => e.untilRevoked)).toEqual([false, true]);
    expect(endpoints[1]?.expiresAt).toBe("");
  });

  it("reads a missing revision as 0", () => {
    const msg = fromWireJsonString(RemoteDeviceEndpointSnapshotSchema, `{"vm_instance_id":"run-1"}`);
    expect(msg.revision).toBe(0n);
  });
});
