import { create, equals, fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Caller {
  type: string;
  principal: string;
  capabilities: string[];
}

const load = (path: string) => JSON.parse(readFileSync(new URL(`../../${path}`, import.meta.url), "utf8"));

const vectors = load("contract-tests/hive_session_device_grants.json") as {
  principals: { id: string; kind: string; access?: string; teams: string[] }[];
  grants: { owner: string; kind: string; serial: string; agent?: string; team?: string }[];
  checks: { id: string; caller: Caller | null; body: JsonValue; status: number; answer?: JsonValue }[];
  reads: { id: string; body: JsonValue; use: boolean }[];
};

/** Reads a body and checks that JSON and binary give it back unchanged. */
function read<D extends DescMessage>(schema: D, body: JsonValue): MessageShape<D> {
  const msg = proto.fromWireJsonString(schema, JSON.stringify(body));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  expect(equals(schema, fromBinary(schema, toBinary(schema, msg)), msg)).toBe(true);
  return msg;
}

const sample = <D extends DescMessage>(schema: D, name: string) => read(schema, load(`samples/nexus/v1/${name}.json`));

interface Answer {
  status: number;
  allowed?: boolean;
  reason?: string;
}

/** The session-grant check of agent_api.proto, and the standing check of a device where the two differ. */
function check(caller: Caller | null, req: proto.CheckAuthzRequest): Answer {
  const { resource: res, sessionGrants: session } = req;
  if (!caller) return { status: 401 };
  if (caller.type !== "service" || !caller.capabilities.includes("authz:check")) return { status: 403 };
  if (session) {
    const device = res?.type === "device" && res.serial;
    const self = !req.principal || req.principal === caller.principal;
    if (!device || self || req.capability !== "device:use" || req.ownerLend) return { status: 422 };
  }
  const answer = (allowed: boolean, reason: string) => ({ status: 200, allowed, reason });
  const who = vectors.principals.find((p) => p.id === req.principal);
  if (!who) return answer(false, "unknown_principal");
  // Being listed is enough: the policy (device_use) is not checked.
  if (who.kind === "agent" && who.access !== "AGENT_ACCESS_STATE_ACTIVE") {
    return answer(false, "missing_capability");
  }
  if (session) {
    if (session.agentIds.includes(who.id)) return answer(true, "session_agent");
    if (who.teams.some((t) => session.teamIds.includes(t))) return answer(true, "session_team");
    return answer(false, "not_granted");
  }
  const stored = vectors.grants.filter((g) => g.owner === res?.owner && g.kind === res.kind && g.serial === res.serial);
  if (stored.some((g) => g.agent === who.id)) return answer(true, "granted_agent");
  if (stored.some((g) => g.team && who.teams.includes(g.team))) return answer(true, "granted_team");
  return answer(false, "not_granted");
}

const mayUseSession = (a: { allowed?: boolean; reason?: string }) =>
  a.allowed === true && (a.reason === "session_agent" || a.reason === "session_team");

describe("session-grant check", () => {
  it.each(vectors.checks)("$id", ({ caller, body, status, answer }) => {
    const got = check(caller, read(proto.CheckAuthzRequestSchema, body));
    expect(got.status).toBe(status);
    if (answer === undefined) {
      expect(got.reason).toBeUndefined();
      return;
    }
    const want = read(proto.CheckAuthzResponseSchema, answer);
    expect([got.allowed, got.reason]).toEqual([want.allowed, want.reason]);
  });

  it.each(vectors.reads)("reads $id", ({ body, use }) => {
    expect(mayUseSession(read(proto.CheckAuthzResponseSchema, body))).toBe(use);
  });

  it("uses no answer of an older Hive, which drops session_grants", () => {
    const answers = vectors.checks
      .map(({ caller, body }) => ({ caller, req: read(proto.CheckAuthzRequestSchema, body) }))
      .filter(({ req }) => req.sessionGrants)
      .map(({ caller, req }) => check(caller, { ...req, sessionGrants: undefined }));
    expect(answers.some((a) => a.allowed)).toBe(true);
    expect(answers.filter(mayUseSession)).toEqual([]);
  });

  it("keeps empty session_grants apart from absent ones", () => {
    const schema = proto.CheckAuthzRequestSchema;
    const absent = create(schema);
    const empty = create(schema, { sessionGrants: {} });
    expect(proto.toWireJsonString(schema, absent)).toBe("{}");
    expect(proto.toWireJsonString(schema, empty)).toBe('{"session_grants":{}}');
    expect([...toBinary(schema, absent)]).toEqual([]);
    expect([...toBinary(schema, empty)]).toEqual([(5 << 3) | 2, 0]);
    expect(read(schema, {}).sessionGrants).toBeUndefined();
    expect(read(schema, { session_grants: {} }).sessionGrants).toBeDefined();
    expect(fromBinary(schema, toBinary(schema, absent)).sessionGrants).toBeUndefined();
    expect(fromBinary(schema, toBinary(schema, empty)).sessionGrants).toBeDefined();
  });
});

describe("session-only devices", () => {
  it("round-trips the registration and the device", () => {
    const { devices } = sample(proto.RegisterRemoteDevicesFrameSchema, "remote_device_register_session_only");
    expect(devices.map((d) => d.sessionOnly)).toEqual([true]);
    expect(sample(proto.RemoteDeviceSchema, "remote_device_session").sessionOnly).toBe(true);
    expect(read(proto.RemoteDeviceSchema, { id: "rdev_1" }).sessionOnly).toBe(false);
  });

  it("round-trips the session grants", () => {
    const want = [["agent", "agt_1"], ["team", "tm_1"]];
    const pairs = (grants: { kind: string; id: string }[]) => grants.map((g) => [g.kind, g.id]);
    expect(pairs(sample(proto.RemoteDeviceSessionGrantsSchema, "remote_device_session_grants").grants)).toEqual(want);
    expect(sample(proto.RemoteDeviceSessionGrantsSchema, "remote_device_session_grants_empty").grants).toEqual([]);
    const put = sample(proto.PutRemoteDeviceSessionGrantsRequestSchema, "put_remote_device_session_grants_request");
    expect(pairs(put.grants)).toEqual(want);
  });

  it("round-trips the calls between nodes", () => {
    const get = sample(proto.PeerGetRemoteDeviceSessionGrantsRequestSchema, "remote_device_peer_session_grants_get_request");
    expect([get.caller?.subject, get.expectedRegistrationEpoch]).toEqual(["u-1", 3n]);
    const schema = proto.PeerPutRemoteDeviceSessionGrantsRequestSchema;
    const put = sample(schema, "remote_device_peer_session_grants_put_request");
    expect([put.request?.grants.length, put.expectedRegistrationEpoch]).toEqual([2, 3n]);
    expect(sample(schema, "remote_device_peer_session_grants_put_request_clear").request?.grants).toEqual([]);
    expect(read(schema, {}).request).toBeUndefined();
  });

  it("round-trips the local query, the claim and the cluster row", () => {
    const { devices } = sample(proto.QueryLocalRemoteDevicesResponseSchema, "remote_device_peer_query_response_session");
    expect(devices.map((d) => d.device?.sessionOnly)).toEqual([true, true]);
    expect(devices.map((d) => d.sessionGrants?.grants.length)).toEqual([2, 0]);
    const record = proto.LocalRemoteDeviceRecordSchema;
    expect(read(record, { session_grants: {} }).sessionGrants).toBeDefined();
    expect(read(record, {}).sessionGrants).toBeUndefined();
    const claim = proto.ClaimRemoteDeviceOwnershipRequestSchema;
    expect(sample(claim, "remote_device_peer_ownership_claim_request_session").sessionOnly).toBe(true);
    expect(sample(claim, "remote_device_peer_ownership_claim_request").sessionOnly).toBe(false);
    const snapshot = sample(proto.ClusterStateSnapshotSchema, "cluster_state_snapshot_remote_device_session");
    expect(snapshot.remoteDevices.map((d) => d.sessionOnly)).toEqual([true]);
  });

  it("has no limit on the number of grants", () => {
    const grants = Array.from({ length: 1000 }, (_, i) => ({ kind: "agent", id: `agt_${i}` }));
    const ids = grants.map((g) => g.id);
    expect(read(proto.PutDeviceGrantsRequestSchema, { grants }).grants).toHaveLength(1000);
    expect(read(proto.PutRemoteDeviceSessionGrantsRequestSchema, { grants }).grants).toHaveLength(1000);
    const { sessionGrants } = read(proto.CheckAuthzRequestSchema, { session_grants: { agent_ids: ids, team_ids: ids } });
    expect([sessionGrants?.agentIds.length, sessionGrants?.teamIds.length]).toEqual([1000, 1000]);
  });
});
