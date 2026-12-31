import { clone, create, equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { reflect } from "@bufbuild/protobuf/reflect";
import { FeatureSet_FieldPresence, TimestampSchema, type Timestamp } from "@bufbuild/protobuf/wkt";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";
import { file_workfort_uplink_v1_admin } from "./gen/workfort/uplink/v1/admin_pb.js";
import { file_workfort_uplink_v1_inbox_import } from "./gen/workfort/uplink/v1/inbox_import_pb.js";
import { file_workfort_uplink_v1_mail } from "./gen/workfort/uplink/v1/mail_pb.js";

const {
  InboundDeliveryProvenance: Provenance,
  InboxImportProtocol: Protocol,
  InboxImportReaderKind: Kind,
  InboxImportRevocationReason: Reason,
  InboxImportState: State,
  MailboxClass,
  MailDirection,
} = proto;

interface Body {
  id: string;
  type: string;
  body: JsonValue;
}
interface Checked {
  id: string;
  valid: boolean;
  body: JsonValue;
}

interface Caller {
  actor: JsonValue;
  provider: boolean;
  manages: string[];
  reads: string[];
}

interface World {
  connection_id: string;
  connection_revision: string;
  source: JsonValue;
  policy_revision: string;
  bundles_version: string;
  mailboxes: Record<
    string,
    { name: string; mailbox_class: string; sensitive?: boolean; revision: string; readers: string[] }
  >;
  mail: Record<string, string[]>;
}

interface Change {
  folder?: string;
  username?: string;
  account_fingerprint?: string;
  readers?: Record<string, string[]>;
  sensitive?: Record<string, boolean>;
  mail?: Record<string, string[]>;
  directory_stale?: boolean;
  provider_down?: boolean;
}

interface Pages {
  error?: string;
  readers?: string[];
  next_page?: boolean;
}

type Step =
  | (Pages & { op: "preview"; caller: string; mailbox_id: string; import_mode: string; page_size: number; as: string })
  | (Pages & { op: "page"; caller: string; of: string })
  | { op: "set"; caller: string; preview: string; error?: string; revision?: string }
  | { op: "revoke"; caller: string; expected_revision: string; error?: string; revision?: string }
  | {
      op: "get";
      caller: string;
      error?: string;
      revision?: string;
      state?: string;
      reason?: string;
      mailbox_name?: string;
    }
  | ({ op: "change" } & Change)
  | { op: "arrive"; folder: string; messages: string[] }
  | { op: "fetch"; as: string }
  | { op: "store"; fetch: string; imported: string[] };

interface Vectors {
  messages: Body[];
  refused_bodies: Body[];
  absent_fields: Record<string, string[]>;
  requests: (Body & { error?: string })[];
  previews: Checked[];
  reader_pages: {
    page_size: number;
    people: number;
    before_people: JsonValue[];
    page_lengths: number[];
    preview: JsonValue;
  };
  bindings: Checked[];
  sets: {
    id: string;
    adapter_kind: string;
    caller: JsonValue;
    preview: JsonValue;
    last_revision: string;
    now: string;
    new_id: string;
    request: JsonValue;
    error?: string;
    binding?: JsonValue;
    previous?: JsonValue;
  }[];
  revokes: {
    id: string;
    caller: JsonValue;
    now: string;
    before?: JsonValue;
    request: JsonValue;
    after?: JsonValue;
    error?: string;
  }[];
  runs: { callers: Record<string, Caller>; state: World; cases: { id: string; steps: Step[] }[] };
  deliveries: (Checked & { envelope_verified: boolean })[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/uplink_inbox_import_v1.json", import.meta.url), "utf8"),
) as Vectors;

const schemas = new Map<string, DescMessage>(
  [file_workfort_uplink_v1_admin, file_workfort_uplink_v1_mail, file_workfort_uplink_v1_inbox_import].flatMap((file) =>
    file.messages.map((m) => [m.typeName, m] as const),
  ),
);

function schemaOf(type: string): DescMessage {
  const schema = schemas.get(type);
  if (!schema) throw new Error(`no ${type}`);
  return schema;
}

/** Reads a body strictly. It must not change on the wire, also after a binary trip. */
function read<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

const HASH = /^[0-9a-f]{64}$/;

/** Every enum that is sent, or has no presence, is a known value and not UNSPECIFIED. */
function enumsValid(schema: DescMessage, message: MessageShape<DescMessage>) {
  const msg = reflect(schema, message);
  return schema.fields.every((f) => {
    if (f.fieldKind !== "enum" || (f.presence !== FeatureSet_FieldPresence.IMPLICIT && !msg.isSet(f))) return true;
    const n = msg.get(f) as number;
    return n !== 0 && f.enum.values.some((v) => v.number === n);
  });
}

/** A hash that may be left out. */
const optionalHash = (s: string) => s === "" || HASH.test(s);

function setError(r: proto.SetInboxImportRequest) {
  const ok =
    enumsValid(proto.SetInboxImportRequestSchema, r) &&
    r.mailboxId !== "" &&
    r.expectedConnectionRevision >= 0n &&
    r.expectedMailboxRevision >= 0n &&
    (r.expectedBindingRevision === undefined || r.expectedBindingRevision > 0n) &&
    optionalHash(r.expectedAccountFingerprint) &&
    optionalHash(r.expectedConsentDigest);
  return ok ? undefined : "invalid_request";
}

/** What a request says by itself. */
function requestError(type: string, body: JsonValue): string | undefined {
  switch (type) {
    case proto.PreviewInboxImportRequestSchema.typeName: {
      const r = fromJson(proto.PreviewInboxImportRequestSchema, body);
      const ok = enumsValid(proto.PreviewInboxImportRequestSchema, r) && r.mailboxId !== "" && r.readersPageSize >= 0;
      return ok ? undefined : "invalid_request";
    }
    case proto.SetInboxImportRequestSchema.typeName:
      return setError(fromJson(proto.SetInboxImportRequestSchema, body));
    case proto.RevokeInboxImportRequestSchema.typeName:
      return fromJson(proto.RevokeInboxImportRequestSchema, body).expectedRevision > 0n ? undefined : "invalid_request";
    default:
      throw new Error(`no request ${type}`);
  }
}

describe("inbox import bodies", () => {
  it.each(vectors.messages)("message $id", ({ type, body }) => {
    read(schemaOf(type), body);
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it.each(Object.entries(vectors.absent_fields))("%s has no such fields", (type, names) => {
    const have = schemaOf(type).fields.map((f) => f.name);
    expect(have.filter((name) => names.includes(name))).toEqual([]);
  });

  it.each(vectors.requests)("request $id", ({ type, body, error }) => {
    if (!error) read(schemaOf(type), body);
    expect(requestError(type, body)).toBe(error);
  });
});

function sourceValid(s?: proto.InboxImportSource) {
  if (!s || s.host === "" || s.port < 1 || s.port > 65535 || s.username === "" || !HASH.test(s.accountFingerprint)) return false;
  return s.protocol === Protocol.IMAP ? s.folder !== "" : s.protocol === Protocol.POP3 && s.folder === "";
}

function kindOf(principal: string) {
  if (principal === "*") return Kind.EVERYONE;
  const [, kind] = /^(user|agent|group|team):./.exec(principal) ?? [];
  return { user: Kind.USER, agent: Kind.AGENT, group: Kind.GROUP, team: Kind.TEAM }[kind ?? ""];
}

/** Compares bytes of UTF-8; `<` on strings compares UTF-16 units. */
const before = (a: string, b: string) => Buffer.compare(Buffer.from(a), Buffer.from(b)) < 0;

/** Checks a preview with the readers of all its pages. */
function previewValid(p: proto.PreviewInboxImportResponse, readers: proto.InboxImportReader[]) {
  const some = (...kinds: proto.InboxImportReaderKind[]) => readers.some((r) => kinds.includes(r.kind));
  const b = p.existingBinding;
  return (
    readers.every((r, i) => r.kind === kindOf(r.principal) && (i === 0 || before(readers[i - 1]!.principal, r.principal))) &&
    p.connectionId !== "" &&
    p.connectionRevision > 0n &&
    sourceValid(p.source) &&
    p.mailboxId !== "" &&
    p.mailboxRevision > 0n &&
    enumsValid(proto.PreviewInboxImportResponseSchema, p) &&
    p.effectiveReadersTotal === readers.length &&
    p.includesAgents === some(Kind.AGENT) &&
    p.includesGroups === some(Kind.GROUP, Kind.TEAM) &&
    p.includesEveryone === some(Kind.EVERYONE) &&
    (p.mailboxClass === MailboxClass.HUMAN || readers.filter((r) => r.kind === Kind.AGENT).length <= 1) &&
    p.includesForwardsAliasesBcc === true &&
    p.verifiesDomainOrSending === false &&
    HASH.test(p.consentDigest) &&
    (!b || (bindingValid(b) && b.state === State.ACTIVE && b.connectionId === p.connectionId))
  );
}

function bindingValid(b: proto.InboxImportBinding) {
  const ok =
    b.id !== "" &&
    b.connectionId !== "" &&
    b.mailboxId !== "" &&
    b.revision > 0n &&
    sourceValid(b.source) &&
    [MailboxClass.HUMAN, MailboxClass.AGENT].includes(b.mailboxClass) &&
    [proto.InboxImportMode.NEW_ONLY, proto.InboxImportMode.INCLUDE_EXISTING].includes(b.importMode) &&
    HASH.test(b.consentDigest) &&
    b.authorizedBy?.kind === "user" &&
    b.authorizedAt !== undefined;
  if (!ok) return false;
  if (b.state === State.ACTIVE) return !b.revokedBy && !b.revokedAt && b.revocationReason === Reason.UNSPECIFIED;
  if (b.state !== State.REVOKED || !b.revokedAt) return false;
  switch (b.revocationReason) {
    case Reason.USER_REVOKED:
    case Reason.REMAPPED:
      return b.revokedBy !== undefined;
    case Reason.ACCOUNT_CHANGED:
      return b.revokedBy === undefined;
    case Reason.CONNECTION_DELETED:
    case Reason.MAILBOX_DELETED:
      return true;
    default:
      return false;
  }
}

describe("inbox import previews", () => {
  it.each(vectors.previews)("$id", ({ body, valid }) => {
    const p = read(proto.PreviewInboxImportResponseSchema, body);
    expect(previewValid(p, p.effectiveReaders)).toBe(valid);
  });

  it("pages of many readers", () => {
    const v = vectors.reader_pages;
    const all = v.before_people.map((r) => read(proto.InboxImportReaderSchema, r));
    for (let i = 0; i < v.people; i++) {
      const principal = `user:sub_${String(i).padStart(4, "0")}`;
      all.push(create(proto.InboxImportReaderSchema, { principal, kind: Kind.USER }));
    }
    const p = read(proto.PreviewInboxImportResponseSchema, v.preview);
    const seen: proto.InboxImportReader[] = [];
    for (const length of v.page_lengths) {
      const page = all.slice(seen.length, seen.length + v.page_size);
      expect(page).toHaveLength(length);
      // One page alone never passes for the whole set.
      expect(previewValid(p, page)).toBe(false);
      seen.push(...page);
    }
    expect(previewValid(p, seen)).toBe(true);
  });
});

function revoke(
  b: proto.InboxImportBinding,
  revocationReason: proto.InboxImportRevocationReason,
  revokedBy: proto.ActorRef | undefined,
  now: Timestamp,
) {
  const revision = b.revision + 1n;
  const change = { state: State.REVOKED, revision, revocationReason, revokedBy, revokedAt: now, updatedAt: now };
  return Object.assign(clone(proto.InboxImportBindingSchema, b), change);
}

/** Why a set is refused; `p` is what a preview says now. What the request leaves out isn't checked. */
function setRefusal(p: proto.PreviewInboxImportResponse, adapterKind: string, r: proto.SetInboxImportRequest) {
  const code = setError(r);
  if (code) return code;
  if (adapterKind !== "PROVIDER_ADAPTER_KIND_IMAP_SMTP") return "state_conflict";
  const checksBinding = r.expectedBindingRevision !== undefined || r.expectedConsentDigest !== "";
  if (
    (r.expectedConnectionRevision && r.expectedConnectionRevision !== p.connectionRevision) ||
    (r.expectedMailboxRevision && r.expectedMailboxRevision !== p.mailboxRevision) ||
    (checksBinding && r.expectedBindingRevision !== p.existingBinding?.revision)
  )
    return "revision_conflict";
  if (
    (r.expectedAccountFingerprint && r.expectedAccountFingerprint !== p.source?.accountFingerprint) ||
    (r.expectedConsentDigest && r.expectedConsentDigest !== p.consentDigest)
  )
    return "consent_conflict";
  return undefined;
}

/** The binding that a set makes, and the one that it replaces. `last` is the last import revision. */
function bind(p: proto.PreviewInboxImportResponse, last: bigint, id: string, by: proto.ActorRef, now: Timestamp) {
  const previous = p.existingBinding && revoke(p.existingBinding, Reason.REMAPPED, by, now);
  const binding = create(proto.InboxImportBindingSchema, {
    id,
    connectionId: p.connectionId,
    mailboxId: p.mailboxId,
    mailboxName: p.mailboxName,
    mailboxClass: p.mailboxClass,
    state: State.ACTIVE,
    importMode: p.importMode,
    source: p.source,
    revision: (previous?.revision ?? last) + 1n,
    consentDigest: p.consentDigest,
    policyRevision: p.policyRevision,
    bundlesVersion: p.bundlesVersion,
    authorizedBy: by,
    authorizedAt: now,
    createdAt: now,
    updatedAt: now,
  });
  expect(bindingValid(binding)).toBe(true);
  return { binding, previous };
}

function revokeRefusal(b: proto.InboxImportBinding | undefined, expected: bigint) {
  if (expected < 1n) return "invalid_request";
  if (!b) return "not_found";
  if (expected !== b.revision) return "revision_conflict";
  return b.state === State.ACTIVE ? undefined : "state_conflict";
}

/**
 * All that the digest of a preview covers. The tests hash it or compare it; how a server makes
 * its digest is its own business.
 */
const covered = (p: proto.PreviewInboxImportResponse, sensitive: boolean, last: bigint) =>
  JSON.stringify([
    p.connectionId,
    String(p.connectionRevision),
    p.source?.accountFingerprint,
    p.source?.protocol,
    p.source?.folder,
    p.mailboxId,
    String(p.mailboxRevision),
    p.mailboxClass,
    sensitive,
    p.importMode,
    String(p.policyRevision),
    p.bundlesVersion,
    p.effectiveReaders.map((r) => r.principal),
    String(last),
  ]);

describe("inbox import bindings", () => {
  it.each(vectors.bindings)("$id", ({ body, valid }) => {
    expect(bindingValid(read(proto.InboxImportBindingSchema, body))).toBe(valid);
  });

  it.each(vectors.sets)("set $id", (v) => {
    const p = read(proto.PreviewInboxImportResponseSchema, v.preview);
    const r = fromJson(proto.SetInboxImportRequestSchema, v.request);
    expect(previewValid(p, p.effectiveReaders)).toBe(true);
    expect([p.mailboxId, p.importMode]).toEqual([r.mailboxId, r.importMode]);

    const code = setRefusal(p, v.adapter_kind, r);
    expect(code).toBe(v.error);
    if (code) return;

    const by = read(proto.ActorRefSchema, v.caller);
    const { binding, previous } = bind(p, BigInt(v.last_revision), v.new_id, by, fromJson(TimestampSchema, v.now));
    expect(proto.toWireJson(proto.InboxImportBindingSchema, binding)).toEqual(v.binding);
    expect(previous && proto.toWireJson(proto.InboxImportBindingSchema, previous)).toEqual(v.previous);
  });

  it("sets have the same digest exactly for the same consent", () => {
    const pairs = vectors.sets.map((v) => {
      const p = read(proto.PreviewInboxImportResponseSchema, v.preview);
      return [covered(p, false, BigInt(v.last_revision)), p.consentDigest] as const;
    });
    for (const [content, digest] of pairs)
      for (const [otherContent, otherDigest] of pairs) expect(digest === otherDigest).toBe(content === otherContent);
  });

  it.each(vectors.revokes)("revoke $id", (v) => {
    const b = v.before && read(proto.InboxImportBindingSchema, v.before);
    const r = read(proto.RevokeInboxImportRequestSchema, v.request);
    const code = revokeRefusal(b || undefined, r.expectedRevision);
    expect(code).toBe(v.error);
    if (code || !b) return;
    const after = revoke(b, Reason.USER_REVOKED, read(proto.ActorRefSchema, v.caller), fromJson(TimestampSchema, v.now));
    expect(proto.toWireJson(proto.InboxImportBindingSchema, after)).toEqual(v.after);
  });
});

type Preview = proto.PreviewInboxImportResponse;

/** What a page token is bound to, and where the next page starts. */
interface Token {
  caller: string;
  digest: string;
  size: number;
  offset: number;
}

/** A reference server for one connection. Its calls answer with the code of a refusal. */
class Connection {
  binding?: proto.InboxImportBinding;
  private made = 0;
  /** The position of the binding in the inbox, with its baseline. */
  private seen = new Set<string>();
  private readonly world = structuredClone(vectors.runs.state);
  private readonly source = read(proto.InboxImportSourceSchema, this.world.source);
  private directoryStale = false;
  private providerDown = false;
  private readonly fetches = new Map<string, { id?: string; source: proto.InboxImportSource; messages: string[] }>();

  caller(name: string) {
    const c = vectors.runs.callers[name]!;
    return { ...c, actor: read(proto.ActorRefSchema, c.actor) };
  }

  private last() {
    return this.binding?.revision ?? 0n;
  }

  /** Checks who calls, before anything of the request. */
  private person(name: string) {
    const c = this.caller(name);
    return c.actor.kind === "user" && c.provider ? undefined : "permission_denied";
  }

  /** What a preview says now, with all readers. */
  preview(name: string, mailboxId: string, importMode: proto.InboxImportMode): Preview | string {
    const denied = this.person(name);
    if (denied) return denied;
    const c = this.caller(name);
    const m = this.world.mailboxes[mailboxId];
    if (!m) return "not_found";
    if (!c.manages.includes(mailboxId)) return c.reads.includes(mailboxId) ? "permission_denied" : "not_found";
    if (this.directoryStale) return "directory_unavailable";
    const kinds = m.readers.map((r) => kindOf(r)!);
    const p = create(proto.PreviewInboxImportResponseSchema, {
      connectionId: this.world.connection_id,
      connectionRevision: BigInt(this.world.connection_revision),
      source: clone(proto.InboxImportSourceSchema, this.source),
      mailboxId,
      mailboxName: m.name,
      mailboxClass: proto.MailboxClassSchema.values.find((v) => v.name === m.mailbox_class)!.number,
      mailboxRevision: BigInt(m.revision),
      importMode,
      effectiveReaders: m.readers.map((principal, i) => ({ principal, kind: kinds[i]! })),
      effectiveReadersTotal: m.readers.length,
      includesAgents: kinds.includes(Kind.AGENT),
      includesGroups: kinds.includes(Kind.GROUP) || kinds.includes(Kind.TEAM),
      includesEveryone: kinds.includes(Kind.EVERYONE),
      policyRevision: BigInt(this.world.policy_revision),
      bundlesVersion: this.world.bundles_version,
      includesForwardsAliasesBcc: true,
      verifiesDomainOrSending: false,
      existingBinding: this.binding?.state === State.ACTIVE ? this.binding : undefined,
    });
    p.consentDigest = createHash("sha256")
      .update(covered(p, m.sensitive ?? false, this.last()))
      .digest("hex");
    expect(previewValid(p, p.effectiveReaders)).toBe(true);
    return p;
  }

  set(name: string, said: Preview, now: Timestamp): string | undefined {
    const r = create(proto.SetInboxImportRequestSchema, {
      mailboxId: said.mailboxId,
      importMode: said.importMode,
      expectedConnectionRevision: said.connectionRevision,
      expectedMailboxRevision: said.mailboxRevision,
      expectedBindingRevision: said.existingBinding?.revision,
      expectedAccountFingerprint: said.source!.accountFingerprint,
      expectedConsentDigest: said.consentDigest,
      confirm: true,
      acknowledgesWholeInbox: true,
    });
    const p = this.preview(name, r.mailboxId, r.importMode);
    if (typeof p === "string") return p;
    const code = setRefusal(p, "PROVIDER_ADAPTER_KIND_IMAP_SMTP", r);
    if (code) return code;
    const newOnly = r.importMode === proto.InboxImportMode.NEW_ONLY;
    if (newOnly && this.providerDown) return "provider_unavailable";
    this.binding = bind(p, this.last(), `imp_${++this.made}`, this.caller(name).actor, now).binding;
    this.seen = new Set(newOnly ? this.inbox() : []);
    return undefined;
  }

  revoke(name: string, expected: bigint, now: Timestamp): string | undefined {
    const denied = this.person(name);
    if (denied) return denied;
    if (this.binding && !this.caller(name).manages.includes(this.binding.mailboxId)) return "permission_denied";
    const code = revokeRefusal(this.binding, expected);
    if (!code) this.binding = revoke(this.binding!, Reason.USER_REVOKED, this.caller(name).actor, now);
    return code;
  }

  mailboxName(name: string) {
    const c = this.caller(name);
    const id = this.binding!.mailboxId;
    return c.manages.includes(id) || c.reads.includes(id) ? this.world.mailboxes[id]!.name : "";
  }

  private inbox() {
    return this.world.mail[this.source.folder] ?? [];
  }

  /** Whether a pull reads from what the ACTIVE binding is for. If not, it ends the binding. */
  private fits(now: Timestamp) {
    const b = this.binding;
    if (b?.state !== State.ACTIVE) return false;
    const { accountFingerprint, protocol, folder } = b.source!;
    if (
      this.source.accountFingerprint === accountFingerprint &&
      this.source.protocol === protocol &&
      this.source.folder === folder
    )
      return true;
    this.binding = revoke(b, Reason.ACCOUNT_CHANGED, undefined, now);
    return false;
  }

  fetch(as: string, now: Timestamp) {
    const fits = this.fits(now);
    this.fetches.set(as, {
      id: fits ? this.binding!.id : undefined,
      source: clone(proto.InboxImportSourceSchema, this.source),
      messages: fits ? this.inbox().filter((m) => !this.seen.has(m)) : [],
    });
  }

  store(as: string, now: Timestamp): string[] {
    const f = this.fetches.get(as)!;
    if (!this.fits(now) || f.id !== this.binding!.id || !equals(proto.InboxImportSourceSchema, f.source, this.source))
      return [];
    const stored = f.messages.filter((m) => !this.seen.has(m));
    for (const m of stored) this.seen.add(m);
    return stored;
  }

  arrive(folder: string, messages: string[]) {
    this.world.mail[folder] = [...(this.world.mail[folder] ?? []), ...messages];
  }

  change(c: Change) {
    if (c.folder) this.source.folder = c.folder;
    if (c.username && c.account_fingerprint) {
      this.source.username = c.username;
      this.source.accountFingerprint = c.account_fingerprint;
    }
    for (const [id, readers] of Object.entries(c.readers ?? {})) this.world.mailboxes[id]!.readers = readers;
    for (const [id, sensitive] of Object.entries(c.sensitive ?? {})) this.world.mailboxes[id]!.sensitive = sensitive;
    Object.assign(this.world.mail, c.mail);
    this.directoryStale = c.directory_stale ?? this.directoryStale;
    this.providerDown = c.provider_down ?? this.providerDown;
  }
}

describe("inbox import runs", () => {
  it.each(vectors.runs.cases)("$id", ({ steps }) => {
    const server = new Connection();
    const previews = new Map<string, Preview>();
    const tokens = new Map<string, Token | undefined>();

    /** Checks one page, and returns the token of the next. */
    const checkPage = (at: string, step: Pages, p: Preview, { caller, size, offset }: Omit<Token, "digest">) => {
      const end = offset + size;
      expect(p.effectiveReaders.slice(offset, end).map((r) => r.principal), at).toEqual(step.readers);
      const more = end < p.effectiveReaders.length;
      expect(more, at).toBe(step.next_page ?? false);
      return more ? { caller, digest: p.consentDigest, size, offset: end } : undefined;
    };

    steps.forEach((step, i) => {
      const at = `step ${i} (${step.op})`;
      const now = create(TimestampSchema, { seconds: BigInt(1000 + i) });
      switch (step.op) {
        case "preview": {
          const mode = proto.InboxImportModeSchema.values.find((v) => v.name === step.import_mode)!.number;
          const p = server.preview(step.caller, step.mailbox_id, mode);
          expect(typeof p === "string" ? p : undefined, at).toBe(step.error);
          if (typeof p === "string") return;
          previews.set(step.as, p);
          tokens.set(step.as, checkPage(at, step, p, { caller: step.caller, size: step.page_size, offset: 0 }));
          return;
        }
        case "page": {
          const said = previews.get(step.of)!;
          const token = tokens.get(step.of);
          if (!token) throw new Error(`${at}: ${step.of} has no next page`);
          const p = server.preview(step.caller, said.mailboxId, said.importMode);
          if (typeof p === "string") return expect(p, at).toBe(step.error);
          const valid = token.caller === step.caller && token.digest === p.consentDigest;
          expect(valid ? undefined : "invalid_request", at).toBe(step.error);
          if (valid) checkPage(at, step, p, token);
          return;
        }
        case "set":
        case "revoke": {
          const code =
            step.op === "set"
              ? server.set(step.caller, previews.get(step.preview)!, now)
              : server.revoke(step.caller, BigInt(step.expected_revision), now);
          expect(code, at).toBe(step.error);
          if (!code) expect(String(server.binding!.revision), at).toBe(step.revision);
          return;
        }
        case "get": {
          const b = server.binding;
          const code = server.caller(step.caller).provider ? undefined : "permission_denied";
          expect(code, at).toBe(step.error);
          if (code) return;
          expect(b && String(b.revision), at).toBe(step.revision);
          if (!b) return;
          expect(bindingValid(b), at).toBe(true);
          expect(proto.InboxImportStateSchema.value[b.state]!.name, at).toBe(step.state);
          const reason = proto.InboxImportRevocationReasonSchema.value[b.revocationReason]!;
          expect(reason.number === 0 ? undefined : reason.name, at).toBe(step.reason);
          if (step.mailbox_name !== undefined) expect(server.mailboxName(step.caller), at).toBe(step.mailbox_name);
          return;
        }
        case "change":
          return server.change(step);
        case "arrive":
          return server.arrive(step.folder, step.messages);
        case "fetch":
          return server.fetch(step.as, now);
        case "store":
          expect(server.store(step.fetch, now), at).toEqual(step.imported);
      }
    });
  });
});

function deliveryValid(d: proto.Delivery) {
  const i = d.inboxImport;
  if (d.direction === MailDirection.OUTBOUND) return !i && d.inboundProvenance === Provenance.UNSPECIFIED;
  if (d.direction !== MailDirection.INBOUND || d.bcc.length > 0 || d.submissionId !== "") return false;
  if (d.inboundProvenance !== Provenance.INBOX_IMPORT) return !i;
  return !!i && i.bindingId !== "" && i.connectionId !== "" && enumsValid(proto.InboxImportProvenanceSchema, i);
}

describe("imported deliveries", () => {
  it.each(vectors.deliveries)("$id", ({ body, valid, envelope_verified }) => {
    const d = read(proto.DeliverySchema, body);
    const ok = deliveryValid(d);
    expect(ok).toBe(valid);
    expect(ok && d.inboundProvenance === Provenance.ENVELOPE_VERIFIED).toBe(envelope_verified);
  });
});
