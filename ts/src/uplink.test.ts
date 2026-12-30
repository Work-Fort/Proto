import { clone, create, equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { reflect } from "@bufbuild/protobuf/reflect";
import { FeatureSet_FieldPresence } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";
import { file_workfort_uplink_v1_admin } from "./gen/workfort/uplink/v1/admin_pb.js";
import { file_workfort_uplink_v1_events } from "./gen/workfort/uplink/v1/events_pb.js";
import { file_workfort_uplink_v1_mail } from "./gen/workfort/uplink/v1/mail_pb.js";

const {
  AgentAccessState,
  DomainVerificationStatus,
  DraftStatus,
  MailDirection,
  MailboxClass,
  MailboxEventKind,
  SubmissionFailureReason,
  SubmissionRecipientState: Recipient,
  SubmissionState,
} = proto;

interface Body {
  id: string;
  type: string;
  body: JsonValue;
}

interface Update {
  id: string;
  before: JsonValue;
  request: JsonValue;
  after?: JsonValue;
  error?: string;
}

interface Case {
  id: string;
  caller: { kind: string; principal: string };
  op: string;
  mailbox_id: string;
  allowed: boolean;
  directory_stale?: boolean;
  bundles_stale?: boolean;
}

type Right = "read" | "draft" | "send" | "approve";
type Caller = { actor: JsonValue } & Partial<Record<Right, boolean>>;

interface Identity {
  address: string;
  display_name?: string;
  reply_to_address?: string;
}

interface Step {
  op: string;
  caller: string;
  request: JsonValue;
  error?: string;
  draft?: JsonValue;
  submission?: JsonValue;
  attachment_id: string;
  size_bytes: string;
  sha256: string;
  stored_sha256?: string;
  right: Right;
  identity_id: string;
  identity: Identity;
}

interface Vectors {
  messages: Body[];
  refused_bodies: Body[];
  enum_requests: (Body & { valid: boolean })[];
  absent_fields: Record<string, string[]>;
  domain_proofs: { id: string; outbound: boolean; inbound: boolean; body: JsonValue }[];
  domain_updates: Update[];
  mailbox_updates: (Update & { policy_admin: boolean; active_elsewhere: string[] })[];
  authorization: {
    capabilities: JsonValue;
    directory: JsonValue;
    mailboxes: JsonValue[];
    policy: JsonValue;
    bundles: JsonValue;
    cases: Case[];
  };
  deliveries: { id: string; valid: boolean; body: JsonValue }[];
  isolation: { id: string; deliveries: { hidden: string[]; body: JsonValue }[] }[];
  drafts: {
    identities: Record<string, Identity>;
    callers: Record<string, Caller>;
    scenarios: { id: string; draft: JsonValue; steps: Step[] }[];
  };
  submissions: { id: string; retry: string[]; body: JsonValue }[];
  recipient_events: {
    id: string;
    before: JsonValue[];
    event: { addresses: string[]; state: string };
    after: JsonValue[];
  }[];
}

const load = () =>
  JSON.parse(readFileSync(new URL("../../contract-tests/uplink_v1.json", import.meta.url), "utf8")) as Vectors;
const vectors = load();

const schemas = new Map<string, DescMessage>(
  [file_workfort_uplink_v1_admin, file_workfort_uplink_v1_mail, file_workfort_uplink_v1_events].flatMap((file) =>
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

const wireOf = <T extends DescMessage>(schema: T, msg: MessageShape<T>) => proto.toWireJson(schema, msg);

describe("uplink bodies", () => {
  it.each(vectors.messages)("message $id", ({ type, body }) => {
    read(schemaOf(type), body);
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it.each(vectors.enum_requests)("enum $id", ({ type, body, valid }) => {
    const schema = schemaOf(type);
    const msg = reflect(schema, fromJson(schema, body));
    // The check that a server makes after decoding: an enum without presence is
    // required, and every sent one is a known value.
    const ok = schema.fields.every((f) => {
      if (f.fieldKind !== "enum" || (f.presence !== FeatureSet_FieldPresence.IMPLICIT && !msg.isSet(f))) return true;
      const n = msg.get(f) as number;
      return n !== 0 && f.enum.values.some((v) => v.number === n);
    });
    expect(ok).toBe(valid);
  });

  it.each(Object.entries(vectors.absent_fields))("%s has no such fields", (type, names) => {
    const have = schemaOf(type).fields.map((f) => f.name);
    expect(have.filter((name) => names.includes(name))).toEqual([]);
  });
});

function proven(
  d: proto.Domain,
  connection: string,
  v: proto.OutboundDomainVerification | proto.InboundDomainVerification | undefined,
) {
  return (
    connection !== "" &&
    v?.status === DomainVerificationStatus.VERIFIED &&
    v.proof?.domain === d.domain &&
    v.proof.connectionId === connection &&
    v.proof.bindingRevision === v.bindingRevision
  );
}
const outboundProven = (d: proto.Domain) => proven(d, d.outboundConnectionId, d.outboundVerification);
const inboundProven = (d: proto.Domain) =>
  d.inboundVerification?.envelopeRoutingVerified === true && proven(d, d.inboundConnectionId, d.inboundVerification);

function staleness(expected: bigint, current: bigint) {
  if (expected < 1n) return "invalid_request";
  return expected === current ? undefined : "revision_conflict";
}

function updateDomain(before: proto.Domain, r: proto.UpdateDomainRequest): proto.Domain | string {
  const code = staleness(r.expectedRevision, before.revision);
  if (code) return code;
  const d = clone(proto.DomainSchema, before);
  const status = DomainVerificationStatus.UNVERIFIED;
  if (r.outboundConnectionId !== undefined && r.outboundConnectionId !== d.outboundConnectionId) {
    d.outboundConnectionId = r.outboundConnectionId;
    const bindingRevision = d.outboundVerification!.bindingRevision + 1n;
    d.outboundVerification = create(proto.OutboundDomainVerificationSchema, { status, bindingRevision });
  }
  if (r.inboundConnectionId !== undefined && r.inboundConnectionId !== d.inboundConnectionId) {
    d.inboundConnectionId = r.inboundConnectionId;
    const bindingRevision = d.inboundVerification!.bindingRevision + 1n;
    d.inboundVerification = create(proto.InboundDomainVerificationSchema, { status, bindingRevision });
  }
  if (!equals(proto.DomainSchema, d, before)) d.revision++;
  return d;
}

describe("uplink domains", () => {
  it.each(vectors.domain_proofs)("proof $id", ({ body, outbound, inbound }) => {
    const d = read(proto.DomainSchema, body);
    expect([outboundProven(d), inboundProven(d)]).toEqual([outbound, inbound]);
  });

  it.each(vectors.domain_updates)("update $id", (v) => {
    const before = read(proto.DomainSchema, v.before);
    const got = updateDomain(before, read(proto.UpdateDomainRequestSchema, v.request));
    if (typeof got === "string") {
      expect(got).toBe(v.error);
      return;
    }
    expect(wireOf(proto.DomainSchema, got)).toEqual(v.after);
    if (got.outboundConnectionId !== before.outboundConnectionId) expect(outboundProven(got)).toBe(false);
    if (got.inboundConnectionId !== before.inboundConnectionId) expect(inboundProven(got)).toBe(false);
  });
});

function updateMailbox(
  before: proto.Mailbox,
  r: proto.UpdateMailboxRequest,
  admin: boolean,
  elsewhere: string[],
): proto.Mailbox | string {
  const code = staleness(r.expectedRevision, before.revision);
  if (code) return code;
  const m = clone(proto.MailboxSchema, before);
  if (r.name === "") return "invalid_request";
  m.name = r.name ?? m.name;
  if (r.sensitive !== undefined && r.sensitive !== before.sensitive) {
    if (before.sensitive) return "sensitive_downgrade";
    if (before.mailboxClass !== MailboxClass.HUMAN) return "invalid_request";
    if (!admin) return "permission_denied";
    m.sensitive = true;
  }
  if (r.addresses) {
    if (before.sensitive && !admin) return "permission_denied";
    if (r.addresses.values.some((a) => elsewhere.includes(a))) return "address_in_use";
    m.addresses = r.addresses.values;
  }
  m.outboundLimits = r.outboundLimits ?? m.outboundLimits;
  if (!equals(proto.MailboxSchema, m, before)) m.revision++;
  return m;
}

describe("uplink mailbox updates", () => {
  it.each(vectors.mailbox_updates)("$id", (v) => {
    const got = updateMailbox(
      read(proto.MailboxSchema, v.before),
      read(proto.UpdateMailboxRequestSchema, v.request),
      v.policy_admin,
      v.active_elsewhere,
    );
    if (typeof got === "string") expect(got).toBe(v.error);
    else expect(wireOf(proto.MailboxSchema, got)).toEqual(v.after);
  });
});

const READ = "uplink:mailbox:read";
const SENSITIVE = "uplink:mailbox:read_sensitive";
const DRAFT = "uplink:mailbox:draft";
const SEND = "uplink:mailbox:send";
const APPROVE = "uplink:mailbox:approve_send";
const MANAGE = "uplink:mailbox:manage";

describe("uplink authorization", () => {
  const world = vectors.authorization;
  const capabilities = new Map(
    read(proto.ListCapabilitiesResponseSchema, world.capabilities).capabilities.map((c) => [c.name, c]),
  );
  const directory = read(proto.PrincipalDirectorySchema, world.directory);
  const policy = read(proto.PolicySchema, world.policy);
  const bundles = read(proto.ListBundlesResponseSchema, world.bundles);
  const mailboxes = new Map(world.mailboxes.map((m) => read(proto.MailboxSchema, m)).map((m) => [m.id, m]));

  /** The rules under "Permissions" in admin.proto. */
  function allowed(c: Case): boolean {
    const mailbox = mailboxes.get(c.mailbox_id)!;
    const self = `${c.caller.kind}:${c.caller.principal}`;
    const entry = c.directory_stale
      ? undefined
      : directory.principals.find((p) => p.kind === c.caller.kind && p.principal === c.caller.principal);

    const direct = (permission: string) =>
      policy.rules.some(
        (r) =>
          r.principals.includes(self) &&
          r.grants.some(
            (g) =>
              g.permission === permission && Object.keys(g.scope).length === 1 && g.scope.mailbox === mailbox.id,
          ),
      );
    const matches = (principals: string[]) =>
      principals.some(
        (p) =>
          p === self ||
          p === "*" ||
          (p.startsWith("team:") && entry?.teams.includes(p.slice(5))) ||
          (p.startsWith("group:") && policy.groups.some((g) => g.name === p.slice(6) && g.members.includes(self))),
      );
    const inScope = (scope: Record<string, string>) =>
      Object.entries(scope).every(([key, value]) => key === "mailbox" && value === mailbox.id);
    const names = (granted: string, permission: string, privileged: boolean) => {
      const [service, resource, action, ...rest] = granted.split(":");
      const want = permission.split(":");
      return (
        rest.length === 0 &&
        action === want[2] &&
        (service === want[0] || service === "*") &&
        (resource === want[1] || (resource === "*" && !privileged))
      );
    };

    function granted(permission: string): boolean {
      if (c.caller.kind === "agent") {
        return (
          mailbox.mailboxClass === MailboxClass.AGENT &&
          mailbox.assignedAgentId === c.caller.principal &&
          [READ, DRAFT].includes(permission) &&
          direct(permission) &&
          entry?.agentAccessState === AgentAccessState.ACTIVE
        );
      }
      if (c.caller.kind !== "user") return false;
      const { privileged, explicitOnly } = capabilities.get(permission)!;
      if (explicitOnly) return direct(permission);
      const byRule = policy.rules.some(
        (r) =>
          matches(r.principals) &&
          r.grants.some(
            (g) =>
              inScope(g.scope) &&
              ((g.permission === "*" && Object.keys(g.scope).length === 0) ||
                names(g.permission, permission, privileged)),
          ),
      );
      if (byRule || (privileged && c.bundles_stale)) return byRule;
      return [...policy.bundleAssignments, ...bundles.assignments].some(
        (a) =>
          matches(a.principals) &&
          inScope(a.scope) &&
          bundles.bundles
            .filter((b) => b.name === a.bundle)
            .flatMap((b) => b.grants)
            .some(
              (g) =>
                names(g.permission, permission, privileged) &&
                inScope(g.scope) &&
                (!privileged || Object.keys({ ...g.scope, ...a.scope }).length === 0),
            ),
      );
    }

    if (c.op === "manage") return granted(MANAGE);
    if (!granted(mailbox.sensitive ? SENSITIVE : READ)) return false;
    if (c.op === "read") return true;
    if (c.op === "draft") return granted(DRAFT);
    if (c.op === "send") return granted(SEND);
    if (c.op === "approve") return granted(SEND) && granted(APPROVE);
    const kind = proto.MailboxEventKindSchema.values.find((v) => v.name === c.op)?.number;
    if (!kind) throw new Error(`unknown op ${c.op}`);
    const ofDraft = [
      MailboxEventKind.DRAFT_CREATED,
      MailboxEventKind.DRAFT_UPDATED,
      MailboxEventKind.DRAFT_DELETED,
    ].includes(kind);
    return !ofDraft || granted(DRAFT) || granted(APPROVE);
  }

  it.each(world.cases)("$id", (c) => {
    expect(allowed(c)).toBe(c.allowed);
  });
});

/** The rule of BodyLink.href. The first class is printable ASCII without / ? # @ and \. */
const href = /^(?:[hH][tT][tT][pP][sS]?:\/\/[!-"$-.0->A-[\]-~]+(?:[/?#][!-~]*)?|[mM][aA][iI][lL][tT][oO]:[!-~]+)$/;

const blocksValid = (blocks: proto.BodyBlock[], depth: number): boolean =>
  blocks.every(({ block }) => {
    if (depth > 8) return false;
    switch (block.case) {
      case "paragraph":
        return spansValid(block.value.spans, depth + 1);
      case "quote":
        return blocksValid(block.value.blocks, depth + 1);
      case "list":
        return block.value.items.every((item) => blocksValid(item.blocks, depth + 1));
      default:
        return false;
    }
  });

const spansValid = (spans: proto.BodySpan[], depth: number): boolean =>
  spans.every(({ span }) => {
    if (depth > 8) return false;
    switch (span.case) {
      case "text":
        return true;
      case "emphasis":
        return spansValid(span.value.spans, depth + 1);
      case "link":
        return href.test(span.value.href);
      default:
        return false;
    }
  });

describe("uplink deliveries", () => {
  it.each(vectors.deliveries)("$id", ({ body, valid }) => {
    const d = read(proto.DeliverySchema, body);
    const ok =
      d.direction === MailDirection.INBOUND
        ? d.bcc.length === 0 && d.submissionId === ""
        : d.direction === MailDirection.OUTBOUND && !d.authSignals && d.submissionId !== "";
    expect(ok && blocksValid(d.bodyBlocks, 1)).toBe(valid);
  });

  it.each(vectors.isolation)("isolation $id", ({ deliveries }) => {
    for (const { hidden, body } of deliveries) {
      const raw = proto.toWireJsonString(proto.DeliverySchema, read(proto.DeliverySchema, body));
      expect(hidden.length).toBeGreaterThan(0);
      for (const s of hidden) expect(raw).not.toContain(s);
    }
  });
});

const has = (rs: proto.SubmissionRecipientOutcome[], ...states: proto.SubmissionRecipientState[]) =>
  rs.filter((r) => states.includes(r.state)).length;

/** The state of a submission after the provider was called. */
function aggregate(rs: proto.SubmissionRecipientOutcome[]): proto.SubmissionState {
  const delivered = has(rs, Recipient.DELIVERED, Recipient.COMPLAINED);
  const failed = has(rs, Recipient.BOUNCED, Recipient.SUPPRESSED, Recipient.FAILED_PERMANENT);
  if (has(rs, Recipient.QUEUED)) return SubmissionState.DISPATCHING;
  if (delivered === rs.length) return SubmissionState.DELIVERED;
  if (failed === rs.length) return SubmissionState.FAILED_PERMANENT;
  if (failed) return SubmissionState.PARTIALLY_FAILED;
  if (delivered) return SubmissionState.PARTIALLY_DELIVERED;
  return has(rs, Recipient.DEFERRED) ? SubmissionState.DEFERRED : SubmissionState.ACCEPTED;
}

/** A reference server for one draft, by the rules of mail.proto. */
class Drafts {
  draft: proto.Draft;
  submission?: proto.UplinkSubmission;
  readonly runs = new Map<string, proto.SubmitDraftRequest>();
  private readonly callers: Record<string, Caller>;
  private readonly identities: Record<string, Identity>;
  private ownReplyTo: proto.EmailAddress[] = [];
  private submitter = "";
  private readonly hashes = new Map<string, string>();
  private readonly storage = new Map<string, { size: bigint; sha256: string }>();
  private readonly uploads = new Map<string, { revision: bigint; ref: proto.AttachmentRef }>();
  private readonly pinned = new Map<string, string>();
  private readonly finalized = new Map<string, bigint>();

  constructor(draft: JsonValue) {
    ({ callers: this.callers, identities: this.identities } = load().drafts);
    this.draft = read(proto.DraftSchema, draft);
    this.hash(this.draft, this.draft.snapshotHash);
  }

  /** The hash of what is sent; `next` is the one that the vector has for new content. */
  private hash(d: proto.Draft, next: string) {
    const { from, replyTo, to, cc, bcc, subject, bodyText, inReplyToDeliveryId } = d;
    const attachments = d.attachments.map((a) => ({ ...a, id: "" }));
    const content = proto.toWireJsonString(
      proto.DraftSchema,
      create(proto.DraftSchema, { from, replyTo, to, cc, bcc, subject, bodyText, inReplyToDeliveryId, attachments }),
    );
    const known = this.hashes.get(content);
    if (known !== undefined) return known;
    expect([...this.hashes.values()]).not.toContain(next);
    this.hashes.set(content, next);
    return next;
  }

  private change(d: proto.Draft, step: Step) {
    const id = this.identities[d.senderIdentityId];
    d.from = create(proto.EmailAddressSchema, { address: id.address, displayName: id.display_name });
    d.replyTo = this.ownReplyTo;
    if (!d.replyTo.length && id.reply_to_address) {
      d.replyTo = [create(proto.EmailAddressSchema, { address: id.reply_to_address })];
    }
    d.revision++;
    d.status = DraftStatus.EDITING;
    d.snapshotHash = this.hash(d, read(proto.DraftSchema, step.draft!).snapshotHash);
    this.draft = d;
  }

  /** Returns the code of a refusal. */
  run(step: Step): string | undefined {
    const c = this.callers[step.caller];
    const d = clone(proto.DraftSchema, this.draft);
    const id = step.attachment_id;
    switch (step.op) {
      case "put":
        this.storage.set(id, { size: BigInt(step.size_bytes), sha256: step.sha256 });
        return;
      case "revoke":
        c[step.right] = false;
        return;
      case "identity":
        this.identities[step.identity_id] = step.identity;
        return this.change(d, step) as undefined;
      case "dispatch":
        return this.dispatch() as undefined;
    }
    if (!c.read) return "not_found";
    if (step.op === "submit") return this.submit(step, c, d);
    if (step.op === "download_link") {
      if (!this.pinned.has(id)) return "not_found";
      expect(this.pinned.get(id)).toBe(step.stored_sha256);
      return;
    }
    if (!c.draft) return "permission_denied";
    if (d.status === DraftStatus.SUBMITTED) return "state_conflict";
    switch (step.op) {
      case "update": {
        const r = read(proto.UpdateDraftRequestSchema, step.request);
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        const { senderIdentityId, to, cc, bcc, subject, bodyText, inReplyToDeliveryId } = r;
        this.ownReplyTo = r.replyTo;
        this.change(Object.assign(d, { senderIdentityId, to, cc, bcc, subject, bodyText, inReplyToDeliveryId }), step);
        return;
      }
      case "request_review": {
        const r = read(proto.RequestDraftReviewRequestSchema, step.request);
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        if (r.expectedSnapshotHash !== d.snapshotHash) return "snapshot_conflict";
        if (d.status !== DraftStatus.EDITING) return "state_conflict";
        d.revision++;
        d.status = DraftStatus.PENDING_REVIEW;
        this.draft = d;
        return;
      }
      case "upload_intent": {
        const r = read(proto.CreateDraftAttachmentUploadIntentRequestSchema, step.request);
        const { filename, mediaType, sizeBytes, sha256 } = r;
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        const ref = create(proto.AttachmentRefSchema, { id, filename, mediaType, sizeBytes, sha256 });
        this.uploads.set(id, { revision: d.revision, ref });
        return;
      }
      case "finalize": {
        const r = read(proto.FinalizeDraftAttachmentRequestSchema, step.request);
        if (this.finalized.get(id) === d.revision && r.expectedRevision === d.revision - 1n) return;
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        const upload = this.uploads.get(id);
        if (!upload) return "not_found";
        if (upload.revision !== d.revision) return "revision_conflict";
        const stored = this.storage.get(id);
        if (stored?.size !== upload.ref.sizeBytes || stored.sha256 !== upload.ref.sha256) return "state_conflict";
        this.pinned.set(id, stored.sha256);
        d.attachments.push(upload.ref);
        this.change(d, step);
        this.finalized.set(id, d.revision);
        return;
      }
      case "delete_attachment": {
        const r = read(proto.DeleteDraftAttachmentRequestSchema, step.request);
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        d.attachments = d.attachments.filter((a) => a.id !== id);
        this.pinned.delete(id);
        this.change(d, step);
        return;
      }
    }
    throw new Error(`unknown op ${step.op}`);
  }

  private maySend(c: Caller) {
    return Boolean(c.read && c.send && (this.draft.author!.kind !== "agent" || c.approve));
  }

  private submit(step: Step, c: Caller, d: proto.Draft): string | undefined {
    const r = read(proto.SubmitDraftRequestSchema, step.request);
    const actor = read(proto.ActorRefSchema, c.actor);
    if (actor.kind !== "user" || !this.maySend(c)) return "permission_denied";
    if (!r.confirm) return "confirmation_required";
    if (r.idempotencyKey === "" || r.idempotencyKey.length > 255) return "invalid_request";
    const key = JSON.stringify([step.caller, r.idempotencyKey]);
    const earlier = this.runs.get(key);
    if (earlier) return equals(proto.SubmitDraftRequestSchema, earlier, r) ? undefined : "idempotency_conflict";
    if (d.status === DraftStatus.SUBMITTED) return "state_conflict";
    const code = staleness(r.expectedRevision, d.revision);
    if (code) return code;
    if (r.expectedSnapshotHash !== d.snapshotHash) return "snapshot_conflict";
    const byAgent = d.author!.kind === "agent";
    if (byAgent && d.status !== DraftStatus.PENDING_REVIEW) return "state_conflict";
    d.status = DraftStatus.SUBMITTED;
    d.revision++;
    this.draft = d;
    const recipients = [d.to, d.cc, d.bcc].flatMap((list, i) =>
      list.map(({ address }) =>
        create(proto.SubmissionRecipientOutcomeSchema, {
          address,
          headerKind: i + 1,
          state: Recipient.QUEUED,
          updatedAt: d.updatedAt,
        }),
      ),
    );
    this.submission = create(proto.UplinkSubmissionSchema, {
      id: "sub_1",
      mailboxId: d.mailboxId,
      draftId: d.id,
      senderIdentityId: d.senderIdentityId,
      submittedBy: actor,
      approvedBy: byAgent ? actor : undefined,
      snapshotHash: d.snapshotHash,
      recipientCount: recipients.length,
      recipients,
      state: SubmissionState.QUEUED,
      revision: 1n,
      createdAt: d.createdAt,
      updatedAt: d.updatedAt,
    });
    this.submitter = step.caller;
    this.runs.set(key, r);
    return;
  }

  private dispatch() {
    const s = this.submission!;
    const ok = this.maySend(this.callers[this.submitter]);
    s.revision++;
    s.failureReason = ok ? SubmissionFailureReason.UNSPECIFIED : SubmissionFailureReason.POLICY_REVOKED;
    for (const r of s.recipients) {
      r.state = ok ? Recipient.ACCEPTED : Recipient.FAILED_PERMANENT;
      r.failureReason = s.failureReason;
    }
    s.state = ok ? aggregate(s.recipients) : SubmissionState.REVOKED_BEFORE_DISPATCH;
  }
}

describe("uplink drafts", () => {
  it.each(vectors.drafts.scenarios)("$id", ({ draft, steps }) => {
    const server = new Drafts(draft);
    steps.forEach((step, i) => {
      const before = wireOf(proto.DraftSchema, server.draft);
      const at = `step ${i}, ${step.op}`;
      expect(server.run(step), at).toBe(step.error);
      expect(wireOf(proto.DraftSchema, server.draft), at).toEqual(step.draft ?? before);
      if (step.submission) {
        read(proto.UplinkSubmissionSchema, step.submission);
        expect(wireOf(proto.UplinkSubmissionSchema, server.submission!), at).toEqual(step.submission);
      }
      expect(server.runs.size).toBeLessThanOrEqual(1);
    });
  });
});

/** The state of a recipient after an event that names it. */
function next(now: proto.SubmissionRecipientState, event: proto.SubmissionRecipientState) {
  if ([Recipient.QUEUED, Recipient.ACCEPTED, Recipient.DEFERRED].includes(now)) return event;
  const later = [Recipient.BOUNCED, Recipient.COMPLAINED].includes(event);
  return now === Recipient.DELIVERED && later ? event : now;
}

describe("uplink submissions", () => {
  it.each(vectors.submissions)("$id", ({ body, retry }) => {
    const s = read(proto.UplinkSubmissionSchema, body);
    expect(aggregate(s.recipients)).toBe(s.state);
    expect(s.recipientCount).toBe(s.recipients.length);
    const open = s.recipients.filter((r) => [Recipient.QUEUED, Recipient.DEFERRED].includes(r.state));
    expect(open.map((r) => r.address)).toEqual(retry);
  });

  it.each(vectors.recipient_events)("event $id", ({ before, event, after }) => {
    const state = proto.SubmissionRecipientStateSchema.values.find((v) => v.name === event.state)!.number;
    const got = before.map((raw) => {
      const r = read(proto.SubmissionRecipientOutcomeSchema, raw);
      if (event.addresses.includes(r.address)) r.state = next(r.state, state);
      return wireOf(proto.SubmissionRecipientOutcomeSchema, r);
    });
    expect(got).toEqual(after);
  });
});
