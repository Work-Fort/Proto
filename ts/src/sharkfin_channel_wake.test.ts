import { create, fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { timestampFromDate } from "@bufbuild/protobuf/wkt";
import { createHmac } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const MENTION = "offline_mention";
const CHANNEL = "offline_channel_message";

interface Identity {
  username: string;
  type: string;
  external: boolean;
  deactivated: boolean;
  online: boolean;
  hold_target: string;
  capabilities: string[];
  hidden_from: string[];
}
interface Channel {
  name: string;
  type: string;
  public: boolean;
  members: string[];
  denied: string[];
  archived: boolean;
}
interface Policy {
  active: boolean;
  callers: string[];
  targets: string[];
  subscribers: string[];
}
interface OptIn {
  channel: string;
  identity: string;
  created_at: string;
  /** Never used twice: opting out and in again makes a new one. */
  generation?: number;
}
interface Change {
  identities?: Record<string, Partial<Identity>>;
  channels?: Record<string, Partial<Channel>>;
  policy?: Partial<Policy>;
}
interface Post {
  message_id: string;
  seq: string;
  channel: string;
  from: string;
  from_type: string;
  body: string;
  direct: { target: string; handle: string }[];
}
interface Audit {
  actor: string;
  channel: string;
  identity: string;
  on: boolean;
}
interface Step {
  change?: Change;
  caller: string;
  method: string;
  path: string;
  use_cursor?: boolean;
  status: number;
  body?: JsonValue;
  more?: boolean;
  audit?: Audit;
}
interface SentEvent {
  event: string;
  target_id: string;
  resolved_handle?: string;
}
type CheckStep = { change?: Change } & (
  | { do: "post"; post: Post; events: SentEvent[] }
  | { do: "request"; caller: string; method: string; path: string; status: number }
  | { do: "prune"; message_id: string }
  | { do: "restart" }
  | {
      do: "check";
      caller: string;
      unavailable?: boolean;
      request: JsonValue;
      proof_of?: { subscriber: string; target_id: string; message_id: string };
      status: number;
      body?: JsonValue;
    }
);

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_channel_wake_v1.json", import.meta.url), "utf8"),
) as {
  cache_control: string;
  check_cache_control: string;
  now: string;
  frames: { id: string; event: string; data: JsonValue; accepted: boolean }[];
  state: { identities: Record<string, Identity>; channels: Record<string, Channel>; policy: Policy };
  posts: {
    id: string;
    change?: Change;
    opt_ins: OptIn[];
    post: Post;
    events: SentEvent[];
  }[];
  deduplication: { id: string; frames: { event: string; data: JsonValue; started: boolean }[] }[];
  live: { id: string; steps: { do: string; message_id?: string; received?: boolean }[] }[];
  opt_in_scenarios: { id: string; opt_ins: OptIn[]; steps: Step[] }[];
  check_target: { id: string; opt_ins: OptIn[]; steps: CheckStep[] }[];
};

const isWorkerName = (username: string) => /^(worker-wi-|local-worker-)/.test(username);
const isInternalAgent = (i: Identity) => i.type === "agent" && !i.external && !i.deactivated;
const isWorker = (i: Identity) => isWorkerName(i.username) || i.hold_target.startsWith("worker:");
const isUuid = (ref: string) => /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(ref);
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

/** What a subscriber checks before it acts on a frame; undefined when it drops or ignores it. */
function accept(event: string, data: JsonValue): proto.WakeEvent | undefined {
  let e: proto.WakeEvent;
  try {
    e = proto.fromWireJson(proto.WakeEventSchema, data);
  } catch {
    return undefined;
  }
  if (event !== CHANNEL && e.event !== CHANNEL) return event === MENTION ? e : undefined;
  const ok =
    e.event === event &&
    e.messageId > 0n &&
    e.seq > 0n &&
    e.target !== "" &&
    e.targetId !== "" &&
    e.channelUuid !== "" &&
    e.targetType === "agent" &&
    e.fromType === "user" &&
    e.channelType === "channel" &&
    !e.resolvedHandle &&
    e.body === "" &&
    e.targetProof !== "" &&
    !isWorkerName(e.target);
  return ok ? e : undefined;
}

interface Answer {
  status: number;
  body?: JsonValue;
  next?: string;
  audit?: Audit;
}

function answer<Desc extends DescMessage>(schema: Desc, message: MessageShape<Desc>, rest: Partial<Answer> = {}): Answer {
  expect(fromBinary(schema, toBinary(schema, message))).toEqual(message);
  return { status: 200, body: proto.toWireJson(schema, message), ...rest };
}

/** What a subscriber sends before it acts on an event. */
const checkRequest = ({ channelUuid, targetId, target, messageId, targetProof }: proto.WakeEvent) =>
  create(proto.CheckWakeTargetRequestSchema, { channelUuid, targetId, target, messageId, targetProof });

/** A small model of the rules in wake.proto and wake_channel_api.proto. */
class Server {
  private state = structuredClone(vectors.state);
  optIns: OptIn[];
  // Stored, like the state: the key of the proofs, the last generation of an
  // opt-in, and the generation by which a message woke a target.
  private key = "synthetic key";
  private generation = 0;
  private deliveries = new Map<string, number>();

  constructor(optIns: OptIn[]) {
    this.optIns = optIns.map((o) => ({ ...o, generation: ++this.generation }));
  }

  /** A new server with what this one has stored. */
  restart(): Server {
    const next = new Server([]);
    next.state = structuredClone(this.state);
    next.optIns = structuredClone(this.optIns);
    next.key = this.key;
    next.generation = this.generation;
    next.deliveries = new Map(this.deliveries);
    return next;
  }

  get subscribers() {
    return this.state.policy.subscribers;
  }

  prune(messageId: string) {
    for (const key of this.deliveries.keys()) if (key.startsWith(`${messageId} `)) this.deliveries.delete(key);
  }

  /** The target_proof for one subscriber. The real format is Sharkfin's. */
  private proof(subscriber: string, r: proto.CheckWakeTargetRequest, generation: number) {
    const bound = [subscriber, CHANNEL, r.channelUuid, r.targetId, r.target, String(r.messageId), generation];
    return createHmac("sha256", this.key).update(JSON.stringify(bound)).digest("base64url");
  }

  private optIn(channel: string, identity: string) {
    return this.optIns.find((o) => o.channel === channel && o.identity === identity);
  }

  /** Records what a post wakes and returns the events for each subscriber. */
  send(post: Post): Map<string, proto.WakeEvent[]> {
    const sent = new Map<string, proto.WakeEvent[]>(this.subscribers.map((s) => [s, []]));
    for (const e of this.events(post)) {
      const generation = e.event === CHANNEL ? this.optIn(post.channel, e.targetId)!.generation! : 0;
      if (e.event === CHANNEL) this.deliveries.set(`${e.messageId} ${e.targetId}`, generation);
      for (const [subscriber, events] of sent) {
        const targetProof = e.event === CHANNEL ? this.proof(subscriber, checkRequest(e), generation) : "";
        events.push(create(proto.WakeEventSchema, { ...e, targetProof }));
      }
    }
    return sent;
  }

  /** Answers POST /api/v1/wake/check-target. */
  checkTarget(caller: string, body: JsonValue, unavailable: boolean): Answer {
    const { identities, channels, policy } = this.state;
    if (!identities[caller]) return { status: 401 };
    if (!policy.subscribers.includes(caller)) return { status: 403 };
    let r: proto.CheckWakeTargetRequest;
    try {
      r = proto.fromWireJson(proto.CheckWakeTargetRequestSchema, body);
    } catch {
      return { status: 400 };
    }
    if (!r.channelUuid || !r.targetId || !r.target || r.messageId <= 0n) return { status: 400 };
    if (unavailable) return { status: 503 };
    const generation = this.deliveries.get(`${r.messageId} ${r.targetId}`);
    const eligible =
      generation !== undefined &&
      this.optIn(r.channelUuid, r.targetId)?.generation === generation &&
      r.targetProof === this.proof(caller, r, generation) &&
      identities[r.targetId]?.username === r.target &&
      this.eligible(r.targetId, r.channelUuid) &&
      channels[r.channelUuid]?.archived === false &&
      policy.active &&
      (policy.targets.length === 0 || policy.targets.includes(r.targetId));
    return answer(proto.CheckWakeTargetResponseSchema, create(proto.CheckWakeTargetResponseSchema, { eligible }));
  }

  apply({ identities = {}, channels = {}, policy = {} }: Change = {}) {
    for (const [id, patch] of Object.entries(identities)) Object.assign(this.state.identities[id]!, patch);
    for (const [id, patch] of Object.entries(channels)) Object.assign(this.state.channels[id]!, patch);
    Object.assign(this.state.policy, policy);
  }

  private canRead(id: string, channel: string) {
    const ch = this.state.channels[channel];
    return ch !== undefined && !ch.denied.includes(id) && (ch.public || ch.members.includes(id));
  }

  private eligible(id: string, channel: string) {
    const i = this.state.identities[id];
    return i !== undefined && isInternalAgent(i) && !isWorker(i) && this.canRead(id, channel);
  }

  /** What Sharkfin sends for a post, by target ID. */
  events(post: Post) {
    const { identities, channels, policy } = this.state;
    const sender = identities[post.from];
    const ch = channels[post.channel];
    if (!policy.active || !ch || ch.archived || !policy.callers.includes(post.from)) return [];
    const out = new Map<string, proto.WakeEvent>();
    const add = (event: string, id: string, handle: string, body: string) => {
      const target = identities[id];
      if (!target || out.has(id) || id === post.from || target.deactivated || target.online) return;
      if (!this.canRead(id, post.channel)) return;
      if (policy.targets.length > 0 && !policy.targets.includes(id)) return;
      out.set(
        id,
        create(proto.WakeEventSchema, {
          event,
          target: target.username,
          targetId: id,
          targetType: target.type,
          ...(handle ? { resolvedHandle: handle } : {}),
          from: sender?.username ?? "",
          fromType: post.from_type,
          channel: ch.name,
          channelUuid: post.channel,
          channelType: ch.type,
          seq: BigInt(post.seq),
          messageId: BigInt(post.message_id),
          body,
          sentAt: vectors.now,
        }),
      );
    };
    for (const { target, handle } of post.direct) add(MENTION, target, handle, post.body);
    if (ch.type === "dm") {
      for (const id of ch.members) add(MENTION, id, "", post.body);
    } else if (sender?.type === "user" && post.from_type === "user" && !sender.external && !sender.deactivated) {
      for (const { channel, identity } of this.optIns) {
        if (channel === post.channel && this.eligible(identity, channel)) add(CHANNEL, identity, "", "");
      }
    }
    return [...out.entries()].sort(([a], [b]) => compare(a, b)).map(([, event]) => event);
  }

  private turnOn(actor: string, channel: string, identity: string): [OptIn, Audit?] {
    const old = this.optIn(channel, identity);
    if (old) return [old];
    const optIn = { channel, identity, created_at: vectors.now, generation: ++this.generation };
    this.optIns.push(optIn);
    return [optIn, { actor, channel, identity, on: true }];
  }

  private turnOff(actor: string, channel: string, identity: string | undefined): Answer {
    const i = this.optIns.findIndex((o) => o.channel === channel && o.identity === identity);
    if (i < 0 || identity === undefined) return { status: 204 };
    this.optIns.splice(i, 1);
    return { status: 204, audit: { actor, channel, identity, on: false } };
  }

  private wakeChannel(o: OptIn) {
    const { name, archived } = this.state.channels[o.channel]!;
    const createdAt = timestampFromDate(new Date(o.created_at));
    return create(proto.WakeChannelSchema, { channelUuid: o.channel, channel: name, archived, createdAt });
  }

  private wakeAgent(o: OptIn) {
    return create(proto.WakeAgentSchema, {
      identityId: o.identity,
      username: this.state.identities[o.identity]!.username,
      eligible: this.eligible(o.identity, o.channel),
      createdAt: timestampFromDate(new Date(o.created_at)),
    });
  }

  /** One page of the opt-ins that `show` keeps; undefined for a bad query. */
  private page(scope: string, query: URLSearchParams, id: (o: OptIn) => string, show: (o: OptIn) => boolean) {
    if ([...query.keys()].some((name) => name !== "limit" && name !== "cursor")) return undefined;
    const limit = Number(query.get("limit") ?? "0");
    if (!Number.isInteger(limit) || limit < 0 || limit > 200) return undefined;
    const cursor = query.get("cursor") ?? "";
    if (cursor && !cursor.startsWith(`${scope} `)) return undefined;
    const after = cursor.slice(scope.length + 1);
    const key = (o: OptIn) => `${o.created_at} ${id(o)}`;
    const all = this.optIns.filter((o) => show(o) && key(o) > after).sort((a, b) => compare(key(a), key(b)));
    const list = all.slice(0, limit || 50);
    return { list, next: list.length < all.length ? `${scope} ${key(list.at(-1)!)}` : "" };
  }

  serve(caller: string, method: string, target: string): Answer {
    const { identities, channels } = this.state;
    const url = new URL(target, "http://sharkfin.invalid");
    const who = identities[caller];
    if (!who) return { status: 401 };
    const parts = url.pathname.replace("/api/v1/", "").split("/");
    const readable = (ref: string) =>
      Object.keys(channels).find(
        (id) => (id === ref || (!isUuid(ref) && channels[id]!.name === ref)) && this.canRead(caller, id),
      );
    const cannotWake = (id: string) => channels[id]!.type === "dm" || channels[id]!.archived;

    if (parts[0] === "me") {
      const ref = parts[2];
      if (ref === undefined) {
        if (!isInternalAgent(who)) return { status: 403 };
        const mine = (o: OptIn) => o.identity === caller && this.canRead(caller, o.channel);
        const page = this.page(`me ${caller}`, url.searchParams, (o) => o.channel, mine);
        if (!page) return { status: 400 };
        const list = page.list.map((o) => this.wakeChannel(o));
        return answer(proto.ListWakeChannelsResponseSchema, create(proto.ListWakeChannelsResponseSchema, { channels: list }), {
          next: page.next,
        });
      }
      const channel = readable(ref);
      if (method === "DELETE") {
        const id = isUuid(ref) ? ref : channel;
        return id === undefined ? { status: 404 } : this.turnOff(caller, id, caller);
      }
      if (!isInternalAgent(who) || isWorker(who)) return { status: 403 };
      if (channel === undefined) return { status: 404 };
      if (cannotWake(channel)) return { status: 400 };
      const [optIn, audit] = this.turnOn(caller, channel, caller);
      return answer(proto.WakeChannelSchema, this.wakeChannel(optIn), { audit });
    }

    const channel = readable(parts[1]!);
    if (channel === undefined) return { status: 404 };
    if (!["sharkfin:policy:delegate", "manage_roles"].some((c) => who.capabilities.includes(c))) return { status: 403 };
    const username = parts[3];
    if (username === undefined) {
      const page = this.page(
        `channel ${channel} ${caller}`,
        url.searchParams,
        (o) => o.identity,
        (o) => o.channel === channel && !identities[o.identity]!.hidden_from.includes(caller),
      );
      if (!page) return { status: 400 };
      const agents = page.list.map((o) => this.wakeAgent(o));
      return answer(proto.ListWakeAgentsResponseSchema, create(proto.ListWakeAgentsResponseSchema, { agents }), {
        next: page.next,
      });
    }
    const id = Object.keys(identities).find((key) => identities[key]!.username === username);
    if (method === "DELETE") return this.turnOff(caller, channel, id);
    if (cannotWake(channel)) return { status: 400 };
    if (id === undefined || identities[id]!.hidden_from.includes(caller)) return { status: 404 };
    if (!this.eligible(id, channel)) return { status: 400 };
    const [optIn, audit] = this.turnOn(caller, channel, id);
    return answer(proto.WakeAgentSchema, this.wakeAgent(optIn), { audit });
  }
}

/** Compares the events that one subscriber gets for a post. */
function expectSent(sent: proto.WakeEvent[] = [], post: Post, events: SentEvent[]) {
  expect(
    sent.map((e) => ({
      event: e.event,
      target_id: e.targetId,
      ...(e.resolvedHandle ? { resolved_handle: e.resolvedHandle } : {}),
    })),
  ).toEqual(events);
  for (const e of sent) {
    expect(e.body).toBe(e.event === CHANNEL ? "" : post.body);
    const data = proto.toWireJson(proto.WakeEventSchema, e);
    if (e.event === CHANNEL) {
      expect(data).not.toHaveProperty("body");
      expect(data).not.toHaveProperty("resolved_handle");
      expect(data).toHaveProperty("target_proof");
    } else {
      expect(data).not.toHaveProperty("target_proof");
    }
    expect(accept(e.event, data)).toEqual(e);
  }
}

describe("wake stream", () => {
  it.each(vectors.frames)("frame $id", ({ event, data, accepted }) => {
    const e = accept(event, data);
    expect(e !== undefined).toBe(accepted);
    if (e) expect(fromBinary(proto.WakeEventSchema, toBinary(proto.WakeEventSchema, e))).toEqual(e);
  });

  it.each(vectors.posts)("post $id", ({ change, opt_ins, post, events }) => {
    const server = new Server(opt_ins);
    server.apply(change);
    expectSent(server.send(post).get("id-flow"), post, events);
  });

  it.each(vectors.deduplication)("deduplication $id", ({ frames }) => {
    const seen = new Set<string>();
    for (const { event, data, started } of frames) {
      const e = accept(event, data);
      const key = e && `${e.messageId} ${e.targetId}`;
      expect(key !== undefined && !seen.has(key)).toBe(started);
      if (key !== undefined) seen.add(key);
    }
  });

  it.each(vectors.live)("live $id", ({ steps }) => {
    let connected = false;
    for (const step of steps) {
      // last_event_id brings nothing back.
      if (step.do === "post") expect(connected, step.message_id).toBe(step.received);
      else connected = step.do === "connect";
    }
  });
});

describe("wake opt-ins", () => {
  it("are never cached", () => expect(vectors.cache_control).toBe("private, no-store"));

  it.each(vectors.opt_in_scenarios)("$id", ({ opt_ins, steps }) => {
    const server = new Server(opt_ins);
    let cursor = "";
    steps.forEach((step, i) => {
      server.apply(step.change);
      const before = structuredClone(server.optIns);
      const suffix = step.use_cursor
        ? `${step.path.includes("?") ? "&" : "?"}cursor=${encodeURIComponent(cursor)}`
        : "";
      const { status, body, next, audit } = server.serve(step.caller, step.method, step.path + suffix);
      const why = `step ${i + 1}`;
      expect(status, why).toBe(step.status);
      expect(body, why).toEqual(step.body);
      expect(Boolean(next), why).toBe(step.more ?? false);
      expect(audit, why).toEqual(step.audit);
      if (!audit) expect(server.optIns, why).toEqual(before);
      if (next) cursor = next;
    });
  });
});

describe("wake target check", () => {
  it("is never cached", () => expect(vectors.check_cache_control).toBe("no-store"));

  it.each(vectors.check_target)("$id", ({ opt_ins, steps }) => {
    let server = new Server(opt_ins);
    const sent: { subscriber: string; e: proto.WakeEvent }[] = [];
    steps.forEach((step, i) => {
      const why = `step ${i + 1}`;
      server.apply(step.change);
      switch (step.do) {
        case "post":
          for (const [subscriber, events] of server.send(step.post)) {
            expectSent(events, step.post, step.events);
            sent.push(...events.map((e) => ({ subscriber, e })));
          }
          break;
        case "request":
          expect(server.serve(step.caller, step.method, step.path).status, why).toBe(step.status);
          break;
        case "prune":
          server.prune(step.message_id);
          break;
        case "restart":
          server = server.restart();
          break;
        case "check": {
          let request = step.request;
          const of = step.proof_of;
          if (of) {
            const proof = sent.find(
              ({ subscriber, e }) =>
                subscriber === of.subscriber && e.targetId === of.target_id && String(e.messageId) === of.message_id,
            )?.e.targetProof;
            expect(proof, why).toBeTruthy();
            request = { ...(request as Record<string, JsonValue>), target_proof: proof! };
          }
          const before = server.restart();
          const { status, body } = server.checkTarget(step.caller, request, step.unavailable ?? false);
          expect(status, why).toBe(step.status);
          expect(body, why).toEqual(step.body);
          expect(server, why).toEqual(before);
          break;
        }
        default:
          throw new Error(`${why}: unknown step`);
      }
    });
  });

  it("writes false, and a missing eligible is no yes", () => {
    const schema = proto.CheckWakeTargetResponseSchema;
    for (const eligible of [true, false]) {
      expect(proto.toWireJson(schema, create(schema, { eligible }))).toEqual({ eligible });
    }
    expect(proto.fromWireJson(schema, {}).eligible).toBeUndefined();
  });
});
