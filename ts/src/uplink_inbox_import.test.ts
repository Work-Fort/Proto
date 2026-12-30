import { clone, create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { reflect } from "@bufbuild/protobuf/reflect";
import { FeatureSet_FieldPresence, TimestampSchema, type Timestamp } from "@bufbuild/protobuf/wkt";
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

function setError(r: proto.SetInboxImportRequest) {
  const ok =
    enumsValid(proto.SetInboxImportRequestSchema, r) &&
    r.mailboxId !== "" &&
    r.expectedConnectionRevision > 0n &&
    r.expectedMailboxRevision > 0n &&
    (r.expectedBindingRevision === undefined || r.expectedBindingRevision > 0n) &&
    HASH.test(r.expectedAccountFingerprint) &&
    HASH.test(r.expectedConsentDigest);
  if (!ok) return "invalid_request";
  return r.confirm && r.acknowledgesWholeInbox ? undefined : "confirmation_required";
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
    (!some(Kind.AGENT) || p.mailboxClass === MailboxClass.AGENT) &&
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
  revokedBy: proto.ActorRef,
  now: Timestamp,
) {
  const revision = b.revision + 1n;
  const change = { state: State.REVOKED, revision, revocationReason, revokedBy, revokedAt: now, updatedAt: now };
  return Object.assign(clone(proto.InboxImportBindingSchema, b), change);
}

describe("inbox import bindings", () => {
  it.each(vectors.bindings)("$id", ({ body, valid }) => {
    expect(bindingValid(read(proto.InboxImportBindingSchema, body))).toBe(valid);
  });

  it.each(vectors.sets)("set $id", (v) => {
    const p = read(proto.PreviewInboxImportResponseSchema, v.preview);
    const r = fromJson(proto.SetInboxImportRequestSchema, v.request);
    expect(previewValid(p, p.effectiveReaders)).toBe(true);
    expect([p.mailboxId, p.importMode]).toEqual([r.mailboxId, r.importMode]);

    const current = p.existingBinding;
    const code = (() => {
      const code = setError(r);
      if (code) return code;
      if (v.adapter_kind !== "PROVIDER_ADAPTER_KIND_IMAP_SMTP") return "state_conflict";
      if (
        r.expectedConnectionRevision !== p.connectionRevision ||
        r.expectedMailboxRevision !== p.mailboxRevision ||
        r.expectedBindingRevision !== current?.revision
      )
        return "revision_conflict";
      if (r.expectedAccountFingerprint !== p.source?.accountFingerprint || r.expectedConsentDigest !== p.consentDigest)
        return "consent_conflict";
      return undefined;
    })();
    expect(code).toBe(v.error);
    if (code) return;

    const by = read(proto.ActorRefSchema, v.caller);
    const now = fromJson(TimestampSchema, v.now);
    const previous = current && revoke(current, Reason.REMAPPED, by, now);
    const binding = create(proto.InboxImportBindingSchema, {
      id: v.new_id,
      connectionId: p.connectionId,
      mailboxId: p.mailboxId,
      mailboxName: p.mailboxName,
      mailboxClass: p.mailboxClass,
      state: State.ACTIVE,
      importMode: p.importMode,
      source: p.source,
      revision: (previous?.revision ?? BigInt(v.last_revision)) + 1n,
      consentDigest: p.consentDigest,
      policyRevision: p.policyRevision,
      bundlesVersion: p.bundlesVersion,
      authorizedBy: by,
      authorizedAt: now,
      createdAt: now,
      updatedAt: now,
    });
    expect(bindingValid(binding)).toBe(true);
    expect(proto.toWireJson(proto.InboxImportBindingSchema, binding)).toEqual(v.binding);
    expect(previous && proto.toWireJson(proto.InboxImportBindingSchema, previous)).toEqual(v.previous);
  });

  it.each(vectors.revokes)("revoke $id", (v) => {
    const b = v.before && read(proto.InboxImportBindingSchema, v.before);
    const r = read(proto.RevokeInboxImportRequestSchema, v.request);
    let code: string | undefined;
    if (r.expectedRevision < 1n) code = "invalid_request";
    else if (!b) code = "not_found";
    else if (r.expectedRevision !== b.revision) code = "revision_conflict";
    else if (b.state !== State.ACTIVE) code = "state_conflict";
    expect(code).toBe(v.error);
    if (code || !b) return;
    const after = revoke(b, Reason.USER_REVOKED, read(proto.ActorRefSchema, v.caller), fromJson(TimestampSchema, v.now));
    expect(proto.toWireJson(proto.InboxImportBindingSchema, after)).toEqual(v.after);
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
