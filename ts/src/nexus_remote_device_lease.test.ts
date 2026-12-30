import { fromBinary, toBinary, type DescMessage, type JsonObject, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  frame: JsonObject;
  accept?: boolean;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_remote_device_lease.json", import.meta.url), "utf8"),
) as {
  now: string;
  default_sec: number;
  requests: { id: string; type: string; body: JsonValue; mode?: string; expires_at?: string; error?: string }[];
  reports: { id: string; type: string; body: JsonValue; reads: string }[];
  extends: { id: string; lease: JsonValue; patch: JsonValue; after: JsonValue }[];
  kinds_before_binding: string[];
  streams: { id: string; steps: Step[] }[];
};

const schemas: DescMessage[] = [
  proto.LeaseRemoteDeviceRequestSchema,
  proto.ExtendRemoteDeviceLeaseRequestSchema,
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
function resolve(d: Duration): { mode?: string; deadline?: bigint; error?: string } {
  const ttl = BigInt(d.ttl_sec ?? 0);
  if ([ttl !== 0n, !!d.expires_at, !!d.until_revoked].filter(Boolean).length > 1) return { error: "conflict" };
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
    const got = resolve(json);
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

  it.each(vectors.extends)("extend $id", ({ lease, patch, after }) => {
    const msg = read(proto.RemoteDeviceLeaseSchema, lease);
    const request = read(proto.ExtendRemoteDeviceLeaseRequestSchema, patch);
    const got = resolve(proto.toWireJson(proto.ExtendRemoteDeviceLeaseRequestSchema, request) as Duration);
    if (!got.error) {
      msg.untilRevoked = got.mode === "until_revoked";
      msg.expiresAt = msg.untilRevoked ? "" : format(got.deadline ?? now + BigInt(vectors.default_sec));
    }
    expect(proto.toWireJson(proto.RemoteDeviceLeaseSchema, msg)).toEqual(after);
  });
});

/** The client's side of "Stream binding" in remote_device_tunnel.proto, for one connection. */
class StreamClient {
  kinds = new Map<string, string>();
  leases = new Map<string, proto.RemoteDeviceLease | undefined>();
  private generations = new Map<string, bigint>(); // by lease ID
  private highest = new Map<string, bigint>(); // by device ID

  accepts(f: proto.RemoteDeviceStreamOpenFrame): boolean {
    const kind = this.kinds.get(f.deviceId);
    const lease = this.leases.get(f.deviceId);
    if (!kind || !lease) return false;
    const set = [f.leaseId !== "", f.leaseGeneration !== 0n, f.kind !== "", f.recipient !== ""];
    if (!set.includes(true)) return vectors.kinds_before_binding.includes(kind);
    if (set.includes(false) || f.kind !== kind || f.leaseId !== lease.leaseId) return false;
    if (f.recipient !== lease.lessee || f.recipient === lease.lentBy) return false;
    const seen = this.generations.get(f.leaseId);
    if (seen !== undefined) return f.leaseGeneration === seen;
    if (f.leaseGeneration <= (this.highest.get(f.deviceId) ?? 0n)) return false;
    this.generations.set(f.leaseId, f.leaseGeneration);
    this.highest.set(f.deviceId, f.leaseGeneration);
    return true;
  }
}

describe("remote device stream binding", () => {
  it.each(vectors.streams)("$id", ({ steps }) => {
    const client = new StreamClient();
    steps.forEach(({ frame, accept }, i) => {
      switch (frame.type) {
        case "registered":
          for (const d of read(proto.RemoteDevicesRegisteredFrameSchema, frame).devices) client.kinds.set(d.id, d.kind);
          break;
        case "lease_updated": {
          const f = read(proto.RemoteDeviceLeaseUpdatedFrameSchema, frame);
          client.leases.set(f.deviceId, f.lease);
          break;
        }
        case "stream_open":
          expect(client.accepts(read(proto.RemoteDeviceStreamOpenFrameSchema, frame)), `step ${i}`).toBe(accept);
          break;
        default:
          throw new Error(`step ${i}: unknown frame`);
      }
    });
  });
});
