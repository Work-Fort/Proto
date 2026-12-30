import { fromBinary, toBinary, type DescMessage, type JsonObject, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  frame: JsonObject;
  accept?: boolean;
  open?: number[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_remote_device_lease.json", import.meta.url), "utf8"),
) as {
  now: string;
  requests: { id: string; type: string; body: JsonValue; mode?: string; expires_at?: string; error?: string }[];
  reports: { id: string; type: string; body: JsonValue; reads: string }[];
  extends: { id: string; lease: JsonValue; patch: JsonValue; error?: string; after: JsonValue }[];
  kinds_before_binding: string[];
  streams: { id: string; steps: Step[] }[];
};

const schemas: DescMessage[] = [
  proto.LeaseRemoteDeviceRequestSchema,
  proto.ExtendRemoteDeviceLeaseRequestSchema,
  proto.PeerExtendRemoteDeviceLeaseRequestSchema,
  proto.RemoteDeviceSelectorSchema,
  proto.PeerAttachRemoteDeviceRequestSchema,
  proto.RemoteDeviceLeaseSchema,
  proto.RemoteDeviceEndpointSchema,
  proto.CreateRemoteDevicePeerBridgeRequestSchema,
  proto.CreateRemoteDevicePeerBridgeResponseSchema,
  proto.UpdateRemoteDevicePeerBridgeRequestSchema,
  proto.UpdateRemoteDevicePeerBridgeResponseSchema,
  proto.PeerAttachRemoteDeviceResponseSchema,
  proto.ConfirmRemoteDevicePeerLeaseResponseSchema,
];

function schemaOf(type: string): DescMessage {
  const found = schemas.find((s) => s.typeName === type);
  if (!found) throw new Error(`no schema for ${type}`);
  return found;
}

/** Reads a body and checks that JSON and binary give it back unchanged. */
function read<D extends DescMessage>(schema: D, body: JsonValue): MessageShape<D> {
  const msg = proto.fromWireJsonString(schema, JSON.stringify(body));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  expect(proto.toWireJson(schema, fromBinary(schema, toBinary(schema, msg)))).toEqual(body);
  return msg;
}

interface Duration {
  ttl_sec?: number | string;
  expires_at?: string;
  until_revoked?: boolean;
}

const seconds = (time: string) => BigInt(Date.parse(time)) / 1000n;
const format = (at: bigint) => new Date(Number(at) * 1000).toISOString().replace(".000Z", "Z");
const now = seconds(vectors.now);
/** The last second that a google.protobuf.Timestamp can hold. */
const maxDeadline = seconds("9999-12-31T23:59:59Z");

/** The request rules of vm_api.proto, "Duration". */
function resolve(d: Duration, isPatch: boolean): { mode?: string; deadline?: bigint; error?: string } {
  const ttl = BigInt(d.ttl_sec ?? 0);
  const given = [ttl !== 0n, !!d.expires_at, !!d.until_revoked].filter(Boolean).length;
  if (given > 1) return { error: "conflict" };
  if (given === 0 && isPatch) return { error: "missing" };
  if (ttl < 0n) return { error: "negative" };
  if (ttl > maxDeadline - now) return { error: "range" };
  if (ttl > 0n) return { mode: "deadline", deadline: now + ttl };
  if (d.until_revoked) return { mode: "until_revoked" };
  if (!d.expires_at) return { mode: "default" };
  if (!/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?(Z|[+-]\d\d:\d\d)$/.test(d.expires_at)) return { error: "malformed" };
  const deadline = seconds(d.expires_at);
  return deadline > now ? { mode: "deadline", deadline } : { error: "past" };
}

describe("remote device lease duration", () => {
  it.each(vectors.requests)("request $id", ({ type, body, mode, expires_at, error }) => {
    const schema = schemaOf(type);
    let json: Duration;
    try {
      json = proto.toWireJson(schema, proto.fromWireJsonString(schema, JSON.stringify(body))) as Duration;
    } catch {
      expect(error).toBe("malformed");
      return;
    }
    const isPeerPatch = schema === proto.PeerExtendRemoteDeviceLeaseRequestSchema;
    // Forwarding a PATCH doesn't give it a duration.
    if (isPeerPatch) json = (json as { request?: Duration }).request ?? {};
    const got = resolve(json, isPeerPatch || schema === proto.ExtendRemoteDeviceLeaseRequestSchema);
    expect(got.error).toBe(error);
    expect(got.mode).toBe(mode);
    expect(got.deadline === undefined ? undefined : format(got.deadline)).toBe(expires_at);
  });

  it.each(vectors.reports)("report $id", ({ type, body, reads }) => {
    const schema = schemaOf(type);
    const d = proto.toWireJson(schema, read(schema, body)) as Duration;
    const got = !!d.until_revoked === !!d.expires_at ? "unknown" : d.until_revoked ? "until_revoked" : "deadline";
    expect(got).toBe(reads);
  });

  it.each(vectors.extends)("extend $id", ({ lease, patch, error, after }) => {
    const msg = read(proto.RemoteDeviceLeaseSchema, lease);
    const request = proto.fromWireJsonString(proto.ExtendRemoteDeviceLeaseRequestSchema, JSON.stringify(patch));
    const got = resolve(proto.toWireJson(proto.ExtendRemoteDeviceLeaseRequestSchema, request) as Duration, true);
    expect(got.error).toBe(error);
    if (!got.error) {
      msg.untilRevoked = got.mode === "until_revoked";
      msg.expiresAt = got.deadline === undefined ? "" : format(got.deadline);
    }
    expect(proto.toWireJson(proto.RemoteDeviceLeaseSchema, msg)).toEqual(after);
  });
});

/** The client's side of "Lease fence" and "Stream binding" in remote_device_tunnel.proto, for one connection. */
class StreamClient {
  private offered: proto.RemoteDeviceRegistration[] = []; // the last register
  private devices = new Map<string, proto.RegisteredRemoteDevice>(); // by device ID, as all below
  private leases = new Map<string, { lease: proto.RemoteDeviceLease; generation: bigint }>(); // 0n from an older Nexus
  private lastId = new Map<string, string>(); // last lease ID
  private highest = new Map<string, bigint>(); // generation
  private bound = false; // Nexus sends bindings
  private streams = new Map<number, string>(); // device ID, by stream ID

  get open(): number[] {
    return [...this.streams.keys()].sort((a, b) => a - b);
  }

  /** Ends the device's lease and its streams. */
  private endLease(deviceId: string) {
    this.leases.delete(deviceId);
    for (const [id, device] of this.streams) if (device === deviceId) this.streams.delete(id);
  }

  /** Drops the devices that the condition doesn't hold for. */
  private keep(still: (d: proto.RegisteredRemoteDevice) => boolean) {
    for (const [id, d] of this.devices) {
      if (still(d)) continue;
      this.devices.delete(id);
      this.endLease(id);
    }
  }

  private isOffered = (d: proto.RegisteredRemoteDevice) =>
    this.offered.some((o) => o.kind === d.kind && o.serial === d.serial);

  register(f: proto.RegisterRemoteDevicesFrame) {
    this.offered = f.devices;
    this.keep(this.isOffered);
  }

  registered(f: proto.RemoteDevicesRegisteredFrame) {
    this.keep((d) => f.devices.some((n) => n.id === d.id));
    for (const d of f.devices) if (this.isOffered(d)) this.devices.set(d.id, d);
  }

  leaseUpdated({ deviceId: id, leaseGeneration: generation, lease }: proto.RemoteDeviceLeaseUpdatedFrame) {
    if (lease && lease.deviceId !== id) return;
    if (generation !== 0n) this.bound = true;
    const current = this.leases.get(id);
    const highest = this.highest.get(id) ?? 0n;
    if (generation === 0n) {
      if (!lease) return this.endLease(id);
      if (this.bound) return;
    } else {
      if (generation < highest) return;
      if (!lease) {
        this.highest.set(id, generation);
        return this.endLease(id);
      }
      if (generation === highest) {
        const { leaseId, lessee, lentBy } = lease;
        const old = current?.lease;
        if (old && leaseId === old.leaseId && lessee === old.lessee && lentBy === old.lentBy) {
          this.leases.set(id, { lease, generation });
        }
        return;
      }
      if (lease.leaseId === this.lastId.get(id)) return;
      this.highest.set(id, generation);
    }
    if (!this.devices.has(id)) return;
    if (lease.leaseId !== current?.lease.leaseId) this.endLease(id);
    this.leases.set(id, { lease, generation });
    this.lastId.set(id, lease.leaseId);
  }

  streamOpen(f: proto.RemoteDeviceStreamOpenFrame): boolean {
    const set = [f.leaseId !== "", f.leaseGeneration !== 0n, f.kind !== "", f.recipient !== ""];
    const unbound = !set.includes(true);
    if (!unbound) this.bound = true;
    const device = this.devices.get(f.deviceId);
    const held = this.leases.get(f.deviceId);
    if (!device || !held) return false;
    const { lease, generation } = held;
    const ok = unbound
      ? !this.bound && vectors.kinds_before_binding.includes(device.kind)
      : !set.includes(false) &&
        f.kind === device.kind &&
        f.leaseId === lease.leaseId &&
        f.leaseGeneration === generation &&
        f.recipient === lease.lessee &&
        f.recipient !== lease.lentBy;
    if (ok) this.streams.set(f.streamId, f.deviceId);
    return ok;
  }
}

describe("remote device stream binding", () => {
  it.each(vectors.streams)("$id", ({ steps }) => {
    const client = new StreamClient();
    steps.forEach(({ frame, accept, open }, i) => {
      switch (frame.type) {
        case "register":
          client.register(read(proto.RegisterRemoteDevicesFrameSchema, frame));
          break;
        case "registered":
          client.registered(read(proto.RemoteDevicesRegisteredFrameSchema, frame));
          break;
        case "lease_updated":
          client.leaseUpdated(read(proto.RemoteDeviceLeaseUpdatedFrameSchema, frame));
          break;
        case "stream_open":
          expect(client.streamOpen(read(proto.RemoteDeviceStreamOpenFrameSchema, frame)), `step ${i}`).toBe(accept);
          return;
        default:
          throw new Error(`step ${i}: unknown frame`);
      }
      expect(client.open, `step ${i}`).toEqual(open);
    });
  });
});
