import { equals, fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Caller {
  type: string;
  principal: string;
  capabilities: string[];
}
interface Lease {
  id: string;
  owner: string;
  kind: string;
  serial: string;
  recipient: string;
}
interface Step {
  do: string;
  event?: JsonValue;
  lease?: string;
  allowed?: boolean;
  status?: number | null;
  serving: string[];
  position?: string[];
  taken?: string[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_authz_invalidation.json", import.meta.url), "utf8"),
) as {
  owner_lend: {
    principals: { id: string; kind: string; access?: string; device_use: boolean }[];
    grants: { owner: string; kind: string; serial: string; agent: string }[];
    checks: { id: string; caller: Caller | null; body: JsonValue; status: number; answer?: JsonValue }[];
    reads: { id: string; body: JsonValue; use: boolean }[];
    lends: {
      id: string;
      requested_by: string;
      recipient: string;
      device: { type: string; kind: string; serial: string; owner: string };
      asks: JsonValue[];
      leased: boolean;
    }[];
  };
  feed: {
    id: string;
    epoch: string;
    dropped_through: string;
    current: string;
    events: JsonValue[];
    query: JsonValue;
    live: JsonValue[];
    delivers: JsonValue[];
  }[];
  consumer: { leases: Lease[]; sequences: { id: string; steps: Step[] }[] };
};

const Kind = proto.AuthzInvalidationKind;
const eventSchema = proto.AuthzInvalidationEventSchema;

/** Reads a body and checks that JSON and binary give it back unchanged. */
function read<D extends DescMessage>(schema: D, body: JsonValue): MessageShape<D> {
  const msg = proto.fromWireJsonString(schema, JSON.stringify(body));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  expect(equals(schema, fromBinary(schema, toBinary(schema, msg)), msg)).toBe(true);
  return msg;
}

interface Answer {
  status: number;
  allowed?: boolean;
  reason?: string;
}

/** The owner-lend check of agent_api.proto, and the standing check of a device where the two differ. */
function check(caller: Caller | null, req: proto.CheckAuthzRequest): Answer {
  const { principals, grants } = vectors.owner_lend;
  const res = req.resource;
  if (!caller) return { status: 401 };
  if (caller.type !== "service" || !caller.capabilities.includes("authz:check")) return { status: 403 };
  if (req.ownerLend) {
    const device = res?.type === "device" && res.kind && res.serial && res.owner;
    const self = !req.principal || req.principal === caller.principal;
    if (!device || self || req.capability !== "device:use") return { status: 422 };
  }
  const answer = (allowed: boolean, reason: string) => ({ status: 200, allowed, reason });
  const who = principals.find((p) => p.id === req.principal);
  if (!who) return answer(false, "unknown_principal");
  if (!who.device_use || (who.kind === "agent" && who.access !== "AGENT_ACCESS_STATE_ACTIVE")) {
    return answer(false, "missing_capability");
  }
  if (req.ownerLend) return answer(true, "owner_lend");
  const granted = grants.some(
    (g) => g.agent === who.id && g.owner === res?.owner && g.kind === res.kind && g.serial === res.serial,
  );
  return granted ? answer(true, "granted_agent") : answer(false, "not_granted");
}

const mayOwnerLend = (a: { allowed?: boolean; reason?: string }) => a.allowed === true && a.reason === "owner_lend";

describe("owner-lend check", () => {
  it.each(vectors.owner_lend.checks)("$id", ({ caller, body, status, answer }) => {
    const got = check(caller, read(proto.CheckAuthzRequestSchema, body));
    expect(got.status).toBe(status);
    if (answer === undefined) {
      expect(got.reason).toBeUndefined();
      return;
    }
    const want = read(proto.CheckAuthzResponseSchema, answer);
    expect([got.allowed, got.reason]).toEqual([want.allowed, want.reason]);
  });

  it.each(vectors.owner_lend.reads)("reads $id", ({ body, use }) => {
    expect(mayOwnerLend(read(proto.CheckAuthzResponseSchema, body))).toBe(use);
  });

  it.each(vectors.owner_lend.lends)("asks once: $id", ({ requested_by, recipient, device, asks, leased }) => {
    const ownerLend = requested_by === device.owner;
    const ask = { capability: "device:use", principal: recipient, resource: device, ...(ownerLend && { owner_lend: true }) };
    expect(asks).toEqual([ask]);
    const service = { type: "service", principal: "svc-nexus", capabilities: ["authz:check"] };
    const got = check(service, read(proto.CheckAuthzRequestSchema, ask));
    expect(ownerLend ? mayOwnerLend(got) : got.allowed).toBe(leased);
  });
});

describe("authorization invalidation feed", () => {
  it.each(vectors.feed)("$id", ({ epoch, dropped_through, current, events, query, live, delivers }) => {
    const q = read(proto.StreamAuthzInvalidationsRequestSchema, query);
    const gap = q.epoch !== epoch || q.afterSeq < BigInt(dropped_through) || q.afterSeq > BigInt(current);
    const sent = [...(gap ? [] : events.filter((e) => read(eventSchema, e).seq > q.afterSeq)), ...live];
    if (gap) {
      const [first, ...rest] = delivers;
      const e = read(eventSchema, first!);
      expect([e.kind, e.epoch, e.seq, e.highWaterSeq]).toEqual([Kind.GAP, epoch, 0n, BigInt(current)]);
      expect(e.occurredAt).toBeDefined();
      expect(rest).toEqual(sent);
    } else {
      expect(delivers).toEqual(sent);
    }
  });

  it("carries only opaque IDs", () => {
    expect(eventSchema.fields.map((f) => f.name)).toEqual([
      "epoch",
      "seq",
      "occurred_at",
      "kind",
      "owner",
      "device_kind",
      "device_serial",
      "agent_id",
      "team_id",
      "high_water_seq",
    ]);
  });
});

const fits = (selector: string, value: string) => selector === "" || selector === value;

/** The consumer rules of authz_invalidation.proto. */
class Consumer {
  connected = false;
  epoch = "";
  last = 0n;
  due = new Set<string>(); // needs a check that begins from now on
  asked = new Set<string>(); // a check is under way, and nothing voided it
  ended = new Set<string>();
  free = new Set<string>(); // ended, and the teardown is proven

  constructor(readonly leases: Lease[]) {
    this.suspend(() => true);
  }

  suspend(match: (l: Lease) => boolean) {
    for (const { id } of this.leases.filter(match)) {
      this.due.add(id);
      this.asked.delete(id);
    }
  }

  lose() {
    this.connected = false;
    this.suspend(() => true);
  }

  take(e: proto.AuthzInvalidationEvent) {
    if (e.kind === Kind.GAP) {
      this.epoch = e.epoch;
      this.last = e.highWaterSeq;
      return this.suspend(() => true);
    }
    if (e.epoch !== this.epoch || e.seq <= this.last) return this.lose();
    this.last = e.seq;
    switch (e.kind) {
      case Kind.DEVICE_GRANT:
        return this.suspend(
          (l) => fits(e.owner, l.owner) && fits(e.deviceKind, l.kind) && fits(e.deviceSerial, l.serial),
        );
      case Kind.AGENT_ACCESS:
      case Kind.TEAM_MEMBERSHIP:
        return this.suspend((l) => fits(e.agentId, l.recipient));
      default:
        return this.suspend(() => true);
    }
  }

  step({ do: what, event, lease = "", allowed, status }: Step) {
    switch (what) {
      case "open":
        this.connected = true;
        break;
      case "lost":
        this.lose();
        break;
      case "event":
        this.take(read(eventSchema, event!));
        break;
      case "ask":
        if (this.connected) this.asked.add(lease);
        break;
      case "answer":
        if (this.asked.delete(lease)) {
          this.due.delete(lease);
          if (!allowed) this.ended.add(lease);
        }
        break;
      case "failed":
        this.asked.delete(lease);
        break;
      case "bridge_delete":
        if (this.ended.has(lease) && status === 204) this.free.add(lease);
        break;
      default:
        throw new Error(`unknown step ${what}`);
    }
  }
}

describe("authorization invalidation consumer", () => {
  it.each(vectors.consumer.sequences)("$id", ({ steps }) => {
    const c = new Consumer(vectors.consumer.leases);
    const ids = c.leases.map((l) => l.id);
    steps.forEach((step, i) => {
      c.step(step);
      const at = `step ${i}, ${step.do}`;
      expect(ids.filter((id) => c.connected && !c.due.has(id) && !c.ended.has(id)), at).toEqual(step.serving);
      if (step.taken) expect(ids.filter((id) => !c.free.has(id)), at).toEqual(step.taken);
      if (step.position) expect([c.epoch, String(c.last)], at).toEqual(step.position);
    });
  });
});
