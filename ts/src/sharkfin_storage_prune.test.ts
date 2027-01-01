import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { timestampFromDate, type Timestamp } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const { AttachmentRetentionMode: Mode, AttachmentStorageErrorCode: Code, AttachmentStorageScopeKind: ScopeKind } = proto;

interface StoredAttachment {
  id: string;
  filename: string;
  content_type: string;
  media_kind: keyof typeof proto.AttachmentMediaKind;
  file: string;
  size_bytes: string;
  attached_at: string;
  pinned?: boolean;
  held?: boolean;
  shared?: boolean;
  removal?: { removed_at: string; reason: string };
}

interface StoredMessage {
  id: string;
  seq: string;
  channel_uuid: string;
  body: string;
  attachments: StoredAttachment[];
}

interface Store {
  channels: { uuid: string; name: string; type: string }[];
  messages: StoredMessage[];
  pending: { file: string }[];
}

interface Caller {
  read: string[];
  clean: string[];
  clean_fort: boolean;
  see_reference_effects: boolean;
  policy_admin: boolean;
}

interface Step {
  op: string;
  caller: string;
  request: JsonValue;
  response?: JsonValue;
  error?: string;
  attachment: string;
  refused: boolean;
  set: object;
  message: StoredMessage;
  now: string;
  deleted: string[];
  removed: string[];
}

interface Vectors {
  statuses: Record<string, number>;
  refused_bodies: { id: string; type: string; body: JsonValue }[];
  tombstones: {
    id: string;
    type: string;
    valid: boolean;
    attachments: string[];
    removed: string[];
    body: JsonObject;
  }[];
  callers: Record<string, Caller>;
  stores: Record<string, Store>;
  scenarios: { id: string; now: string; stores: string[]; max_attachments?: number; steps: Step[] }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_storage_prune.json", import.meta.url), "utf8"),
) as Vectors;

const schemas = new Map(
  (Object.values(proto) as unknown[])
    .filter((v): v is DescMessage => typeof v === "object" && v !== null && "kind" in v && v.kind === "message")
    .map((s) => [s.typeName, s]),
);

function schemaOf(type: string): DescMessage {
  const schema = schemas.get(type);
  if (!schema) throw new Error(`no schema ${type}`);
  return schema;
}

/** Reads strictly, and checks that both encodings keep the message. */
function read<Desc extends DescMessage>(schema: Desc, body: JsonValue) {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Full value name of an enum number, as in JSON. */
const enumName = (schema: { values: { number: number; name: string }[] }, n: number) =>
  schema.values.find((v) => v.number === n)!.name;
const kindNumber = (a: StoredAttachment) =>
  proto.AttachmentMediaKindSchema.values.find((v) => v.name === a.media_kind)!.number;

/** Nanoseconds since the epoch, which a Date can't hold. */
const nanos = (t: Timestamp) => t.seconds * 1_000_000_000n + BigInt(t.nanos);
const stamp = (ms: number) => new Date(ms).toISOString().replace(".000Z", "Z");
const ms = (text: string) => Date.parse(text);

/** The object without what the wire leaves out. */
function wire(o: Record<string, unknown>): JsonObject {
  return Object.fromEntries(
    Object.entries(o).filter(([, v]) => v !== undefined && v !== false && v !== "" && !(Array.isArray(v) && !v.length)),
  ) as JsonObject;
}
const count = (n: number) => (n ? String(n) : undefined);

class Refusal extends Error {
  constructor(readonly code: proto.AttachmentStorageErrorCode) {
    super(Code[code]);
  }
}
function refuseIf(condition: boolean, code: proto.AttachmentStorageErrorCode) {
  if (condition) throw new Refusal(code);
}

type Placed = StoredAttachment & { channel: string };
type Scope = proto.AttachmentStorageScope;
interface Policy {
  mode: proto.AttachmentRetentionMode;
  ttl: bigint;
  revision: number;
  updatedAt?: string;
}

const isProtected = (a: StoredAttachment) => !!(a.pinned || a.held || a.shared);
const byAge = (a: StoredAttachment, b: StoredAttachment) =>
  ms(a.attached_at) - ms(b.attached_at) || (a.id < b.id ? -1 : 1);
/** Known to this build and not UNSPECIFIED. Decoding keeps unknown numbers. */
const knownEnum = (schema: { values: { number: number }[] }, n: number) =>
  n !== 0 && schema.values.some((v) => v.number === n);
const knownKinds = (kinds: number[]) => kinds.every((k) => knownEnum(proto.AttachmentMediaKindSchema, k));
/** 100 years of 365 days. */
const maxTtlSeconds = 100n * 365n * 24n * 60n * 60n;
const validScope = (s?: Scope): s is Scope =>
  (s?.kind === ScopeKind.FORT && !s.channelUuid) || (s?.kind === ScopeKind.CHANNEL && !!s.channelUuid);
const scopeJson = (s: { kind: number; channelUuid: string }) =>
  wire({ kind: enumName(proto.AttachmentStorageScopeKindSchema, s.kind), channel_uuid: s.channelUuid });

const ruleJson = (r: { mode: number; ttl: bigint }) => ({
  mode: enumName(proto.AttachmentRetentionModeSchema, r.mode),
  ttl_seconds: r.ttl ? String(r.ttl) : undefined,
});

function distinctBytes(set: StoredAttachment[]): bigint {
  return [...new Map(set.map((a) => [a.file, BigInt(a.size_bytes)])).values()].reduce((x, y) => x + y, 0n);
}

/** A reference server for the rules of storage_prune_api.proto. Answers in wire JSON. */
class Server {
  private previews = new Map<
    string,
    { caller: string; scope: Scope; set: Placed[]; revisions: string; expires: number }
  >();
  private runs = new Map<string, { token: string; scope: Scope; channels: string[]; response: JsonObject }>();
  private policies = new Map<string, Policy>();
  private unswept = new Set<string>();
  readonly attachments: Placed[] = [];

  constructor(
    public now: number,
    private max: number,
    private store: Store,
    readonly callers: Record<string, Caller>,
  ) {
    for (const m of store.messages) this.place(m);
  }

  private place(m: StoredMessage) {
    // Same objects as in the message, so that a removal shows in both.
    for (const a of m.attachments) this.attachments.push(Object.assign(a, { channel: m.channel_uuid }));
  }

  post(m: StoredMessage) {
    this.store.messages.push(m);
    this.place(m);
  }

  find(id: string): Placed {
    return this.attachments.find((a) => a.id === id)!;
  }

  private mayClean(c: Caller, channel: string) {
    return c.read.includes(channel) && c.clean.includes(channel);
  }

  private used(file: string, without: Placed[] = []) {
    return (
      this.store.pending.some((p) => p.file === file) ||
      this.attachments.some((a) => a.file === file && !a.removal && !without.includes(a))
    );
  }

  /** Absent by permission alone, before any reference is looked at. */
  private estimate(c: Caller, set: Placed[]) {
    if (!c.see_reference_effects) return undefined;
    return String(distinctBytes(set.filter((a) => !this.used(a.file, set))));
  }

  list(name: string, q: proto.ListAttachmentStorageRequest): JsonObject {
    const c = this.callers[name];
    refuseIf(q.pageSize < 0 || !knownKinds(q.mediaKinds), Code.INVALID_REQUEST);
    refuseIf(q.channelUuid !== "" && !c.read.includes(q.channelUuid), Code.NOT_FOUND);
    const sums = (set: Placed[]) => {
      const sorted = [...set].sort(byAge);
      return {
        attachment_count: String(set.length),
        live_bytes: String(distinctBytes(set)),
        oldest_attached_at: sorted[0].attached_at,
        newest_attached_at: sorted.at(-1)!.attached_at,
      };
    };
    const byKind = (set: Placed[]) =>
      [...new Set(set.map(kindNumber))]
        .sort((a, b) => a - b)
        .map((k) => ({
          media_kind: enumName(proto.AttachmentMediaKindSchema, k),
          ...sums(set.filter((a) => kindNumber(a) === k)),
        }))
        .sort((a, b) => Number(BigInt(b.live_bytes) - BigInt(a.live_bytes)));
    const channels = this.store.channels.filter(
      (ch) => c.read.includes(ch.uuid) && (!q.channelUuid || q.channelUuid === ch.uuid),
    );
    // Of every kind, for the totals.
    const all = this.attachments.filter((a) => !a.removal && channels.some((ch) => ch.uuid === a.channel));
    let rows = channels
      .flatMap((ch) => {
        const set = all.filter(
          (a) => a.channel === ch.uuid && (!q.mediaKinds.length || q.mediaKinds.includes(kindNumber(a))),
        );
        if (!set.length) return [];
        return [
          {
            channel_uuid: ch.uuid,
            channel: ch.name,
            channel_type: ch.type,
            ...sums(set),
            media_kinds: byKind(set),
            can_prune: this.mayClean(c, ch.uuid),
            effective_retention: this.effectiveJson(ch.uuid),
          },
        ];
      })
      .sort(
        (a, b) =>
          Number(BigInt(b.live_bytes) - BigInt(a.live_bytes)) || (a.channel_uuid < b.channel_uuid ? -1 : 1),
      );
    if (q.pageToken) {
      const i = rows.findIndex((r) => `after:${r.channel_uuid}` === q.pageToken);
      refuseIf(i < 0, Code.INVALID_REQUEST);
      rows = rows.slice(i + 1);
    }
    const page = q.pageSize ? rows.slice(0, q.pageSize) : rows;
    return wire({
      channels: page.map(wire),
      next_page_token: page.length < rows.length ? `after:${page.at(-1)!.channel_uuid}` : "",
      total_attachment_count: count(all.length),
      total_live_bytes: String(distinctBytes(all)),
      total_media_kinds: byKind(all),
      can_prune_fort: c.clean_fort,
      fort_effective_retention: this.effectiveJson(""),
    });
  }

  private checkPrune(c: Caller, s: Scope) {
    if (s.kind === ScopeKind.FORT) return refuseIf(!c.clean_fort, Code.PERMISSION_DENIED);
    refuseIf(!c.read.includes(s.channelUuid), Code.NOT_FOUND);
    refuseIf(!this.mayClean(c, s.channelUuid), Code.PERMISSION_DENIED);
  }

  private revisions(set: Placed[]) {
    const channels = [...new Set(set.map((a) => a.channel))].sort();
    return JSON.stringify(channels.map((ch) => [ch, this.policy("").revision, this.policy(ch).revision]));
  }

  preview(name: string, q: proto.PreviewAttachmentPruneRequest): JsonObject {
    const c = this.callers[name];
    const { scope, filter: f } = q;
    const kinds = [...new Set(f?.mediaKinds)].sort((a, b) => a - b);
    const minSize = f?.minSizeBytes ?? 0n;
    if (!validScope(scope) || minSize < 0n || !knownKinds(kinds)) throw new Refusal(Code.INVALID_REQUEST);
    this.checkPrune(c, scope);
    const matching = this.attachments.filter(
      (a) =>
        !a.removal &&
        this.mayClean(c, a.channel) &&
        (scope.kind === ScopeKind.FORT || a.channel === scope.channelUuid) &&
        (!f?.olderThan || nanos(timestampFromDate(new Date(a.attached_at))) < nanos(f.olderThan)) &&
        BigInt(a.size_bytes) >= minSize &&
        (!kinds.length || kinds.includes(kindNumber(a))),
    );
    const candidates = matching.filter((a) => !isProtected(a)).sort(byAge);
    const set = candidates.slice(0, this.max);
    let token = "";
    const expires = this.now + 15 * 60_000;
    if (set.length) {
      token = `preview-${this.previews.size + 1}`;
      this.previews.set(token, { caller: name, scope, set, revisions: this.revisions(set), expires });
    }
    const filter = f && (proto.toWireJson(proto.AttachmentPruneFilterSchema, { ...f, mediaKinds: kinds }) as JsonObject);
    return wire({
      scope: scopeJson(scope),
      filter: filter && Object.keys(filter).length ? filter : undefined,
      matching_count: count(set.length),
      excluded_count: count(matching.length - candidates.length),
      estimated_reclaimable_bytes: this.estimate(c, set),
      limited: set.length < candidates.length,
      preview_token: token,
      expires_at: token && stamp(expires),
    });
  }

  private remove(set: Placed[], reason: string) {
    for (const a of set) {
      a.removal = { removed_at: stamp(this.now), reason: `ATTACHMENT_REMOVAL_REASON_${reason}` };
      this.unswept.add(a.file);
    }
  }

  execute(name: string, q: proto.ExecuteAttachmentPruneRequest): JsonObject {
    const c = this.callers[name];
    const keyBytes = new TextEncoder().encode(q.idempotencyKey).length;
    refuseIf(!q.previewToken || keyBytes < 1 || keyBytes > 255, Code.INVALID_REQUEST);
    refuseIf(!q.confirm, Code.CONFIRMATION_REQUIRED);
    const key = JSON.stringify([name, q.idempotencyKey]);
    const noAccess = (channel: string) => !this.mayClean(c, channel);
    const run = this.runs.get(key);
    if (run) {
      refuseIf(run.token !== q.previewToken, Code.IDEMPOTENCY_CONFLICT);
      this.checkPrune(c, run.scope);
      refuseIf(run.channels.some(noAccess), Code.PREVIEW_STALE);
      const { estimated_reclaimable_bytes, ...rest } = run.response;
      return c.see_reference_effects && estimated_reclaimable_bytes !== undefined ? run.response : rest;
    }
    const p = this.previews.get(q.previewToken);
    if (!p || p.caller !== name) throw new Refusal(Code.PREVIEW_STALE);
    this.checkPrune(c, p.scope);
    const channels = [...new Set(p.set.map((a) => a.channel))];
    refuseIf(
      channels.some(noAccess) ||
        this.now >= p.expires ||
        p.revisions !== this.revisions(p.set) ||
        p.set.some((a) => a.removal || isProtected(a)),
      Code.PREVIEW_STALE,
    );
    const response = wire({
      removed_count: count(p.set.length),
      estimated_reclaimable_bytes: this.estimate(c, p.set),
      removed_at: stamp(this.now),
    });
    this.remove(p.set, "PRUNE");
    this.runs.set(key, { token: q.previewToken, scope: p.scope, channels, response });
    return response;
  }

  /** The stored policy of a channel, or of the Fort for "". */
  private policy(channel: string): Policy {
    return this.policies.get(channel) ?? { mode: channel ? Mode.INHERIT : Mode.DISABLED, ttl: 0n, revision: 0 };
  }

  private effective(channel: string) {
    const own = this.policy(channel);
    const inherits = own.mode === Mode.INHERIT;
    return { ...(inherits ? this.policy("") : own), source: channel && !inherits ? ScopeKind.CHANNEL : ScopeKind.FORT };
  }

  private effectiveJson(channel: string): JsonObject {
    const e = this.effective(channel);
    return wire({ ...ruleJson(e), source: enumName(proto.AttachmentStorageScopeKindSchema, e.source) });
  }

  private policyAnswer(channel: string): JsonObject {
    const stored = (of: string) => {
      const p = this.policy(of);
      return wire({
        scope: scopeJson({ kind: of ? ScopeKind.CHANNEL : ScopeKind.FORT, channelUuid: of }),
        ...ruleJson(p),
        revision: String(p.revision),
        updated_at: p.updatedAt,
      });
    };
    return wire({
      policy: stored(channel),
      effective: this.effectiveJson(channel),
      fort_policy: channel ? stored("") : undefined,
    });
  }

  private checkPolicy(c: Caller, channel: string) {
    refuseIf(!c.policy_admin, Code.PERMISSION_DENIED);
    refuseIf(channel !== "" && !c.read.includes(channel), Code.NOT_FOUND);
  }

  getPolicy(name: string, q: proto.GetAttachmentRetentionPolicyRequest): JsonObject {
    refuseIf(!validScope({ kind: q.scopeKind, channelUuid: q.channelUuid } as Scope), Code.INVALID_REQUEST);
    this.checkPolicy(this.callers[name], q.channelUuid);
    return this.policyAnswer(q.channelUuid);
  }

  updatePolicy(name: string, q: proto.UpdateAttachmentRetentionPolicyRequest): JsonObject {
    if (
      !validScope(q.scope) ||
      !knownEnum(proto.AttachmentRetentionModeSchema, q.mode) ||
      q.expectedRevision === undefined ||
      (q.mode === Mode.INHERIT && q.scope.kind === ScopeKind.FORT) ||
      (q.mode === Mode.INHERIT) !== (q.expectedFortRevision !== undefined) ||
      (q.mode === Mode.TTL ? q.ttlSeconds <= 0n || q.ttlSeconds > maxTtlSeconds : q.ttlSeconds !== 0n)
    )
      throw new Refusal(Code.INVALID_REQUEST);
    const channel = q.scope.channelUuid;
    this.checkPolicy(this.callers[name], channel);
    const { revision } = this.policy(channel);
    refuseIf(
      q.expectedRevision !== BigInt(revision) ||
        (q.expectedFortRevision !== undefined && q.expectedFortRevision !== BigInt(this.policy("").revision)),
      Code.REVISION_CONFLICT,
    );
    this.policies.set(channel, { mode: q.mode, ttl: q.ttlSeconds, revision: revision + 1, updatedAt: stamp(this.now) });
    return this.policyAnswer(channel);
  }

  retention(): string[] {
    const set = this.attachments.filter((a) => {
      const e = this.effective(a.channel);
      return (
        e.mode === Mode.TTL && !a.removal && !isProtected(a) && ms(a.attached_at) < this.now - Number(e.ttl) * 1000
      );
    });
    this.remove(set, "RETENTION");
    return set.map((a) => a.id);
  }

  /** Deletes the queued files that nothing uses now. */
  collect(): string[] {
    const files = [...this.unswept].filter((f) => !this.used(f)).sort();
    this.unswept.clear();
    return files;
  }

  private urlOf(a: StoredAttachment) {
    return { url: `https://files.example/${a.id}`, url_expires_at: stamp(this.now + 3_600_000) };
  }

  private attachment(a: StoredAttachment): JsonObject {
    const { id, filename, content_type, size_bytes, removal } = a;
    const live = removal ? {} : { inline: /^(image|video|audio)\//.test(content_type), ...this.urlOf(a) };
    return wire({ id, filename, content_type, size_bytes, removal, ...live });
  }

  messages(_: string, q: proto.ListMessagesRequest): JsonObject {
    const uuid = this.store.channels.find((ch) => ch.name === q.channel)!.uuid;
    const messages = this.store.messages
      .filter((m) => m.channel_uuid === uuid)
      .map(({ id, seq, body, attachments }) => ({ id, seq, body, attachments: attachments.map((a) => this.attachment(a)) }));
    return { channel: q.channel, messages };
  }

  urls(_: string, q: proto.CreateAttachmentUrlsRequest): JsonObject {
    const live = q.ids.map((id) => this.find(id)).filter((a) => !a.removal);
    return live.length ? { urls: Object.fromEntries(live.map((a) => [a.id, this.urlOf(a)])) } : {};
  }

  details(id: string): JsonObject {
    const a = this.find(id);
    const channel = this.store.channels.find((ch) => ch.uuid === a.channel)!;
    const status = a.removal ? "removed" : "attached";
    return { ...this.attachment(a), status, channel: channel.name, channel_uuid: channel.uuid };
  }
}

function call(s: Server, v: Step): { schema: DescMessage; answer: () => JsonObject } {
  switch (v.op) {
    case "list": {
      const q = read(proto.ListAttachmentStorageRequestSchema, v.request);
      return { schema: proto.ListAttachmentStorageResponseSchema, answer: () => s.list(v.caller, q) };
    }
    case "preview": {
      const q = read(proto.PreviewAttachmentPruneRequestSchema, v.request);
      return { schema: proto.PreviewAttachmentPruneResponseSchema, answer: () => s.preview(v.caller, q) };
    }
    case "execute": {
      const q = read(proto.ExecuteAttachmentPruneRequestSchema, v.request);
      return { schema: proto.ExecuteAttachmentPruneResponseSchema, answer: () => s.execute(v.caller, q) };
    }
    case "get_policy": {
      const q = read(proto.GetAttachmentRetentionPolicyRequestSchema, v.request);
      return { schema: proto.GetAttachmentRetentionPolicyResponseSchema, answer: () => s.getPolicy(v.caller, q) };
    }
    case "update_policy": {
      const q = read(proto.UpdateAttachmentRetentionPolicyRequestSchema, v.request);
      return { schema: proto.UpdateAttachmentRetentionPolicyResponseSchema, answer: () => s.updatePolicy(v.caller, q) };
    }
    case "messages": {
      const q = read(proto.ListMessagesRequestSchema, v.request);
      return { schema: proto.ListMessagesResponseSchema, answer: () => s.messages(v.caller, q) };
    }
    case "urls": {
      const q = read(proto.CreateAttachmentUrlsRequestSchema, v.request);
      return { schema: proto.CreateAttachmentUrlsResponseSchema, answer: () => s.urls(v.caller, q) };
    }
    case "details":
      return { schema: proto.AttachmentDetailsSchema, answer: () => s.details(v.attachment) };
    default:
      throw new Error(`op ${v.op}`);
  }
}

function runStep(s: Server, v: Step, label: string) {
  switch (v.op) {
    case "share": {
      const a = s.find(v.attachment);
      expect(a.removal !== undefined, label).toBe(v.refused);
      if (!a.removal) a.shared = true;
      return;
    }
    case "protect":
      Object.assign(s.find(v.attachment), v.set);
      return;
    case "post":
      s.post(structuredClone(v.message));
      return;
    case "advance":
      s.now = ms(v.now);
      return;
    case "permissions":
      Object.assign(s.callers[v.caller], v.set);
      return;
    case "collect":
      expect(s.collect(), label).toEqual(v.deleted);
      return;
    case "retention":
      expect(s.retention(), label).toEqual(v.removed);
      return;
  }
  const { schema, answer } = call(s, v);
  let got: JsonObject | undefined;
  let error: string | undefined;
  try {
    got = answer();
  } catch (e) {
    if (!(e instanceof Refusal)) throw e;
    error = enumName(proto.AttachmentStorageErrorCodeSchema, e.code);
  }
  expect(error, label).toBe(v.error);
  if (v.response !== undefined) read(schema, v.response);
  expect(got, label).toEqual(v.response);
}

/** The attachments in a wire body, in order, and whether each keeps the rules of attachment_removal.proto. */
function tombstones(type: string, body: JsonObject) {
  const list = (body.attachments as JsonObject[] | undefined) ?? [body];
  const removed = list.filter((a) => a.removal !== undefined);
  return {
    attachments: list.map((a) => a.id),
    removed: removed.map((a) => a.id),
    valid:
      removed.every((a) => !a.url && !a.url_expires_at && !a.inline) &&
      (!type.endsWith(".AttachmentDetails") || (body.status === "removed") === (body.removal !== undefined)),
  };
}

describe("sharkfin storage prune vectors", () => {
  it("has a status for every error code", () => {
    const codes = proto.AttachmentStorageErrorCodeSchema.values.filter((v) => v.number !== 0).map((v) => v.name);
    expect(Object.keys(vectors.statuses).sort()).toEqual(codes.sort());
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(() => fromJson(schema, body)).toThrow();
  });

  it.each(vectors.tombstones)("tombstone $id", ({ type, body, attachments, removed, valid }) => {
    const schema = schemaOf(type);
    const msg = read(schema, body);
    expect(tombstones(type, proto.toWireJson(schema, msg) as JsonObject)).toEqual({ attachments, removed, valid });
  });

  const runs = vectors.scenarios.flatMap((sc) => sc.stores.map((store) => ({ ...sc, store })));
  it.each(runs)("scenario $id with $store", ({ now, store, max_attachments, steps }) => {
    const s = new Server(
      ms(now),
      max_attachments ?? Infinity,
      structuredClone(vectors.stores[store]),
      structuredClone(vectors.callers),
    );
    expect(steps.length).toBeGreaterThan(0);
    steps.forEach((step, i) => runStep(s, step, `step ${i + 1}, ${step.op}`));
  });
});
