import { clone, create, equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { reflect } from "@bufbuild/protobuf/reflect";
import { FeatureSet_FieldPresence } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";
import { file_workfort_uplink_v1_admin } from "./gen/workfort/uplink/v1/admin_pb.js";
import { file_workfort_uplink_v1_events } from "./gen/workfort/uplink/v1/events_pb.js";
import { file_workfort_uplink_v1_mail } from "./gen/workfort/uplink/v1/mail_pb.js";
import { file_workfort_uplink_v1_preferences } from "./gen/workfort/uplink/v1/preferences_pb.js";

const {
  AgentAccessState,
  AgentSendAuthorizationState,
  AgentSendLimitMode,
  AgentSendRecipientMode,
  DomainVerificationStatus,
  DraftStatus,
  MailDirection,
  MailboxClass,
  MailboxEventKind,
  PriorityInboxSection,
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
  /** Permissions that the caller has lost. */
  revoked?: string[];
}

interface SenderLookup extends Omit<Case, "op" | "allowed"> {
  request: JsonValue;
  token_of?: string;
  error?: string;
  ids?: string[];
  next_page?: boolean;
}

type Right = "read" | "draft" | "send" | "approve" | "authorize" | "active";
/** Only an agent that is `active: false` isn't ACTIVE any more. */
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
  authorization?: JsonValue;
  usage?: JsonValue;
  directory_stale?: boolean;
  /** Absent in a dispatch: all of them. */
  accepted?: string[];
  /** The others stay unknown. */
  not_taken?: string[];
}

/** `mailbox` and the rest are only in scenarios with send authorizations. */
interface Scenario {
  id: string;
  draft: JsonValue;
  steps: Step[];
  mailbox?: JsonValue;
  authorizations?: JsonValue[];
  used?: { hourly: string; daily: string };
}

interface Vectors {
  messages: Body[];
  refused_bodies: Body[];
  enum_requests: (Body & { valid: boolean })[];
  absent_fields: Record<string, string[]>;
  domain_proofs: { id: string; outbound: boolean; inbound: boolean; body: JsonValue }[];
  domain_updates: Update[];
  mailbox_updates: (Update & { policy_admin: boolean; active_elsewhere: string[] })[];
  /** `canonical` is only there where the request has another case. */
  send_choices: {
    id: string;
    valid: boolean;
    body: JsonValue;
    canonical?: { reply_to_address: string; allowed_addresses: string[] };
  }[];
  authorization: {
    capabilities: JsonValue;
    directory: JsonValue;
    mailboxes: JsonValue[];
    policy: JsonValue;
    bundles: JsonValue;
    cases: Case[];
    sender_identities: JsonValue[];
    sender_lookups: SenderLookup[];
  };
  deliveries: { id: string; valid: boolean; body: JsonValue }[];
  isolation: { id: string; deliveries: { hidden: string[]; body: JsonValue }[] }[];
  drafts: {
    identities: Record<string, Identity>;
    callers: Record<string, Caller>;
    scenarios: Scenario[];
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

const imports = JSON.parse(
  readFileSync(new URL("../../contract-tests/uplink_inbox_import_v1.json", import.meta.url), "utf8"),
) as {
  effective_readers: {
    id: string;
    mailbox_id: string;
    rules?: JsonValue[];
    directory_stale?: boolean;
    readers?: string[];
    error?: string;
  }[];
};

const schemas = new Map<string, DescMessage>(
  [
    file_workfort_uplink_v1_admin,
    file_workfort_uplink_v1_mail,
    file_workfort_uplink_v1_events,
    file_workfort_uplink_v1_preferences,
  ].flatMap((file) => file.messages.map((m) => [m.typeName, m] as const)),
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

/**
 * Whether a direct grant can let the agent into the mailbox: its own AGENT one, or a HUMAN one, where
 * the grant is what the owner chose.
 */
const openTo = (m: proto.Mailbox, agentId: string) =>
  m.mailboxClass === MailboxClass.HUMAN || (m.mailboxClass === MailboxClass.AGENT && m.assignedAgentId === agentId);

const wireOf = <T extends DescMessage>(schema: T, msg: MessageShape<T>) => proto.toWireJson(schema, msg);

describe("uplink bodies", () => {
  it.each(vectors.messages)("message $id", ({ type, body }) => {
    read(schemaOf(type), body);
  });

  it("quarantine: what an admin sees, and both ways out", () => {
    const body = (id: string) => vectors.messages.find((m) => m.id === id)!.body;
    const item = read(proto.ListQuarantinedItemsResponseSchema, body("quarantine")).items[0]!;
    expect(item.from?.address).toBe("kim@example.org");
    expect(item.to).toHaveLength(2);
    expect(item.subject).toBe("Plans");

    const m = read(proto.QuarantinedMessageSchema, body("quarantine-message"));
    expect(equals(proto.QuarantinedItemSchema, m.item!, item)).toBe(true);
    expect(m.bodyText).not.toBe("");
    expect(m.cc).toHaveLength(1);
    expect(m.attachments).toHaveLength(1);
    expect(m.claimedRecipients).toHaveLength(item.claimedRecipientsCount);

    for (const [id, target] of [["quarantine-reprocess", ""], ["quarantine-release", "mbx_team"]] as const) {
      const r = read(proto.ReprocessQuarantinedRequestSchema, body(id));
      expect([r.targetMailboxId, r.expectedRevision]).toEqual([target, item.revision]);
    }
  });

  it.each([
    ["", undefined],
    ["-html", "<p>Hello <b>Kim</b></p>"],
  ])("draft body_html: draft*%s", (suffix, html) => {
    const body = (id: string) => vectors.messages.find((m) => m.id === id + suffix)!.body;
    for (const d of [
      read(proto.CreateDraftRequestSchema, body("draft-create")),
      read(proto.UpdateDraftRequestSchema, body("draft-update")),
      read(proto.DraftSchema, body("draft")),
    ]) {
      expect([d.bodyText, d.bodyHtml]).toEqual(["Hello", html]);
    }
  });

  it("optional snippet and starred_only of a list of deliveries", () => {
    const body = (id: string) => vectors.messages.find((m) => m.id === id)!.body;
    const snippet = (id: string) => read(proto.DeliverySummarySchema, body(id)).snippet;
    expect(snippet("delivery-summary")).toBeUndefined();
    expect(snippet("delivery-summary-snippet")).toBe("Hello Kim, <b> is only text here");
    const starredOnly = (id: string) => read(proto.ListDeliveriesRequestSchema, body(id)).starredOnly;
    expect(starredOnly("deliveries-query")).toBeUndefined();
    expect(starredOnly("deliveries-query-starred")).toBe(true);
    expect(starredOnly("deliveries-query-starred-false")).toBe(false);
  });

  it.each([
    ["", undefined],
    ["-important", true],
    ["-important-false", false],
  ])("is_important and important_only: *%s", (suffix, want) => {
    const body = (id: string) => vectors.messages.find((m) => m.id === id + suffix)!.body;
    expect(read(proto.DeliverySchema, body("delivery")).isImportant).toBe(want);
    expect(read(proto.DeliverySummarySchema, body("delivery-summary")).isImportant).toBe(want);
    expect(read(proto.ListDeliveriesRequestSchema, body("deliveries-query")).importantOnly).toBe(want);
    expect(read(proto.UpdateDeliveryRequestSchema, body("delivery-patch")).isImportant).toBe(want);
  });

  it("preferences: never saved, none folded, and folded sections", () => {
    const body = (id: string) => vectors.messages.find((m) => m.id === id)!.body;
    const get = (id: string) => read(proto.UplinkUserPreferencesSchema, body(id));
    const { IMPORTANT, STARRED, REST } = PriorityInboxSection;
    expect(get("preferences-never-saved").foldedPrioritySections).toEqual([]);
    expect(get("preferences-never-saved").updatedAt).toBeUndefined();
    expect(get("preferences-none-folded").foldedPrioritySections).toEqual([]);
    expect(get("preferences-none-folded").updatedAt).toBeDefined();
    expect(get("preferences").foldedPrioritySections).toEqual([IMPORTANT, REST]);
    const put = (id: string) => read(proto.UpdateUserPreferencesRequestSchema, body(id)).foldedPrioritySections;
    expect(put("preferences-put")).toEqual([IMPORTANT, STARRED, REST]);
    expect(put("preferences-put-none")).toEqual([]);
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it.each(vectors.enum_requests)("enum $id", ({ type, body, valid }) => {
    const schema = schemaOf(type);
    const msg = reflect(schema, fromJson(schema, body));
    // The check that a server makes after decoding: an enum without presence is
    // required, and every sent one is a known value, also in a list.
    const ok = schema.fields.every((f) => {
      if (f.fieldKind === "list" && f.listKind === "enum") {
        return [...msg.get(f)].every((n) => n !== 0 && f.enum.values.some((v) => v.number === n));
      }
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
const AUTHORIZE = "uplink:mailbox:authorize_send";
const MANAGE = "uplink:mailbox:manage";
const PROVIDER = "uplink:provider:manage";

describe("uplink authorization", () => {
  const world = vectors.authorization;
  const capabilities = new Map(
    read(proto.ListCapabilitiesResponseSchema, world.capabilities).capabilities.map((c) => [c.name, c]),
  );
  const directory = read(proto.PrincipalDirectorySchema, world.directory);
  const policy = read(proto.PolicySchema, world.policy);
  const bundles = read(proto.ListBundlesResponseSchema, world.bundles);
  const mailboxes = new Map(world.mailboxes.map((m) => read(proto.MailboxSchema, m)).map((m) => [m.id, m]));

  type Who = Pick<Case, "caller" | "directory_stale" | "bundles_stale" | "revoked">;

  /** The rules under "Permissions" in admin.proto: which permissions the caller has for a mailbox. */
  function grants(c: Who, mailbox: proto.Mailbox): (permission: string) => boolean {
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
      if (c.revoked?.includes(permission)) return false;
      if (c.caller.kind === "agent") {
        return (
          openTo(mailbox, c.caller.principal) &&
          [READ, SENSITIVE, DRAFT].includes(permission) &&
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

    return granted;
  }

  /** The canonical set of who can read the mailbox (inbox_import.proto), or why there is none. */
  function readersOf(mailbox: proto.Mailbox, stale = false): string[] | string {
    if (stale) return "directory_unavailable";
    const assignments = [...policy.bundleAssignments, ...bundles.assignments];
    // Who has rights is in the rules too, also when the directory doesn't know them.
    const names = new Set([
      ...directory.principals.map((p) => `${p.kind}:${p.principal}`),
      ...policy.groups.flatMap((g) => g.members),
      ...policy.rules.flatMap((r) => r.principals),
      ...assignments.flatMap((a) => a.principals),
    ]);
    const can = (name: string) => {
      const [, kind, principal] = /^(user|agent):(.+)$/.exec(name) ?? [];
      if (kind && principal) return mayRead(grants({ caller: { kind, principal } }, mailbox), mailbox);
      if (mailbox.sensitive || !/^(\*|(group|team):.+)$/.test(name)) return false;
      const inScope = (scope: Record<string, string>) =>
        Object.entries(scope).every(([key, value]) => key === "mailbox" && value === mailbox.id);
      const reads = (g: proto.Grant) =>
        inScope(g.scope) &&
        (/^(uplink|\*):(mailbox|\*):read$/.test(g.permission) || (g.permission === "*" && Object.keys(g.scope).length === 0));
      return (
        policy.rules.some((r) => r.principals.includes(name) && r.grants.some(reads)) ||
        assignments.some(
          (a) =>
            a.principals.includes(name) &&
            inScope(a.scope) &&
            bundles.bundles.some((b) => b.name === a.bundle && b.grants.some(reads)),
        )
      );
    };
    return [...names].filter(can).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  }

  it.each(imports.effective_readers)("effective readers $id", (c) => {
    const added = (c.rules ?? []).map((r) => read(proto.RuleSchema, r));
    policy.rules.push(...added);
    try {
      expect(readersOf(mailboxes.get(c.mailbox_id)!, c.directory_stale)).toEqual(c.error ?? c.readers);
    } finally {
      policy.rules.length -= added.length;
    }
  });

  const mayRead = (granted: (permission: string) => boolean, mailbox: proto.Mailbox) =>
    granted(mailbox.sensitive ? SENSITIVE : READ);

  function allowed(c: Case): boolean {
    const mailbox = mailboxes.get(c.mailbox_id)!;
    const granted = grants(c, mailbox);
    if (c.op === "manage") return granted(MANAGE);
    if (!mayRead(granted, mailbox)) return false;
    const seesDrafts = granted(DRAFT) || granted(APPROVE);
    if (c.op === "read") return true;
    if (c.op === "see_draft") return seesDrafts;
    if (c.op === "draft") return granted(DRAFT);
    if (c.op === "send") return seesDrafts && granted(SEND);
    if (c.op === "approve") return granted(SEND) && granted(APPROVE);
    if (c.op === "authorize_send") return granted(AUTHORIZE);
    const kind = proto.MailboxEventKindSchema.values.find((v) => v.name === c.op)?.number;
    if (!kind) throw new Error(`unknown op ${c.op}`);
    const ofDraft = [
      MailboxEventKind.DRAFT_CREATED,
      MailboxEventKind.DRAFT_UPDATED,
      MailboxEventKind.DRAFT_DELETED,
    ].includes(kind);
    return !ofDraft || seesDrafts;
  }

  it.each(world.cases)("$id", (c) => {
    expect(allowed(c)).toBe(c.allowed);
  });

  const identities = world.sender_identities.map((s) => read(proto.SenderIdentitySchema, s));

  /** A reference server for GET /v1/sender-identities. A token is what it is bound to and an offset. */
  function senders(l: SenderLookup, token?: { bound: string; offset: number }) {
    const r = read(proto.ListSenderIdentitiesRequestSchema, l.request);
    const admin = grants(l, create(proto.MailboxSchema))(PROVIDER);
    if (!admin) {
      if (r.mailboxId === "") return { error: "permission_denied" };
      const mailbox = mailboxes.get(r.mailboxId);
      if (!mailbox) return { error: "not_found" };
      const granted = grants(l, mailbox);
      const authorizes = granted(AUTHORIZE) && [MailboxClass.HUMAN, MailboxClass.AGENT].includes(mailbox.mailboxClass);
      if (!mayRead(granted, mailbox) || !(granted(DRAFT) || granted(SEND) || authorizes)) return { error: "not_found" };
    }
    const bound = JSON.stringify([l.caller.kind, l.caller.principal, r.mailboxId, r.pageSize, admin]);
    if (token && token.bound !== bound) return { error: "invalid_request" };
    const offset = token?.offset ?? 0;
    const end = r.pageSize ? offset + r.pageSize : undefined;
    const usable = identities
      .filter((s) => r.mailboxId === "" || s.mailboxId === r.mailboxId)
      .filter((s) => admin || (s.verified && s.enabled === true));
    return {
      ids: usable.slice(offset, end).map((s) => s.id),
      next: end !== undefined && end < usable.length ? { bound, offset: end } : undefined,
    };
  }

  it("sender lookups", () => {
    const tokens = new Map<string, { bound: string; offset: number } | undefined>();
    expect(world.sender_lookups.length).toBeGreaterThan(0);
    for (const l of world.sender_lookups) {
      const token = l.token_of === undefined ? undefined : tokens.get(l.token_of);
      expect(token !== undefined, l.id).toBe(l.token_of !== undefined);
      const got = senders(l, token);
      tokens.set(l.id, got.next);
      expect(got.error, l.id).toBe(l.error);
      expect(got.ids ?? [], l.id).toEqual(l.ids ?? []);
      expect(got.next !== undefined, l.id).toBe(l.next_page ?? false);
    }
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

const seesDrafts = (c: Caller) => Boolean(c.read && (c.draft || c.approve));

/** Whether the caller may change drafts of the author, given the right to draft: an agent only its own. */
function mayChange(caller: proto.ActorRef, author?: proto.ActorRef) {
  if (caller.kind === "agent") return caller.id !== "" && author?.kind === "agent" && author.id === caller.id;
  return caller.kind === "user";
}

/** Holds for every author who isn't known to be a user. */
const needsApproval = (author?: proto.ActorRef) => author?.kind !== "user";

/** One address in its canonical form. */
const ADDRESS =
  /^[a-z0-9!#$%&'+/=?^_`{|}~-]+(\.[a-z0-9!#$%&'+/=?^_`{|}~-]+)*@([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z0-9]([a-z0-9-]*[a-z0-9])?$/;

/**
 * An address in lowercase. It changes only A-Z: toLowerCase alone would turn some
 * other letters into ASCII, such as the Kelvin sign into a k.
 */
const canonical = (address: string) => address.replace(/[A-Z]+/g, (s) => s.toLowerCase());

/** The length of a key counts in bytes of UTF-8, not in UTF-16 units. */
const keyValid = (key: string) => key !== "" && new TextEncoder().encode(key).length <= 255;

type Choice = Pick<proto.CreateAgentSendAuthorizationRequest, "replyToAddress" | "recipients" | "limits">;

/**
 * Whether a person said in full who may get mail and how much may be sent. Nothing
 * that is missing, empty or 0 is a choice.
 */
function choiceValid({ replyToAddress, recipients, limits }: Choice): boolean {
  if (!recipients || !limits || !ADDRESS.test(replyToAddress)) return false;
  const { allowedAddresses } = recipients;
  const who =
    recipients.mode === AgentSendRecipientMode.ANY
      ? allowedAddresses.length === 0
      : recipients.mode === AgentSendRecipientMode.ALLOWLIST &&
        allowedAddresses.length > 0 &&
        allowedAddresses.every((a) => ADDRESS.test(a)) &&
        new Set(allowedAddresses).size === allowedAddresses.length;
  const given = [limits.hourlyRecipientLimit, limits.dailyRecipientLimit, limits.maxRecipientsPerMessage].filter(
    (n) => n !== undefined,
  );
  const howMuch =
    limits.mode === AgentSendLimitMode.UNLIMITED
      ? given.length === 0
      : limits.mode === AgentSendLimitMode.LIMITED && given.length > 0 && given.every((n) => n >= 1);
  return who && howMuch;
}

/** Each limit with the field of an update that clears it. */
const LIMITS = [
  ["hourlyRecipientLimit", "clearHourlyRecipientLimit"],
  ["dailyRecipientLimit", "clearDailyRecipientLimit"],
  ["maxRecipientsPerMessage", "clearMaxRecipientsPerMessage"],
] as const;

/**
 * Whether an update is valid by itself. With LIMITED it may name no limit: whether one
 * is left depends on the authorization.
 */
function updateValid(r: proto.UpdateAgentSendAuthorizationRequest): boolean {
  const { limits } = r;
  if (limits?.mode !== AgentSendLimitMode.LIMITED) return choiceValid(r) && !LIMITS.some(([, clear]) => r[clear]);
  if (LIMITS.some(([limit, clear]) => limits[limit] !== undefined && r[clear])) return false;
  if (LIMITS.some(([limit]) => limits[limit] !== undefined)) return choiceValid(r);
  const none = create(proto.AgentSendLimitPolicySchema, { mode: AgentSendLimitMode.UNLIMITED });
  return choiceValid({ replyToAddress: r.replyToAddress, recipients: r.recipients, limits: none });
}

/** The limits after an update. With LIMITED, a limit that it neither gives nor clears stays. */
function newLimits(before: proto.AgentSendLimitPolicy, r: proto.UpdateAgentSendAuthorizationRequest) {
  const after = clone(proto.AgentSendLimitPolicySchema, r.limits!);
  if (after.mode !== AgentSendLimitMode.LIMITED) return after;
  const kept = LIMITS.filter(([limit, clear]) => after[limit] === undefined && !r[clear]);
  return Object.assign(after, Object.fromEntries(kept.map(([limit]) => [limit, before[limit]])));
}

/** Puts the addresses of a request in the form that is stored. */
function canonicalChoice<T extends Choice>(r: T): T {
  r.replyToAddress = canonical(r.replyToAddress);
  if (r.recipients) r.recipients.allowedAddresses = r.recipients.allowedAddresses.map(canonical);
  return r;
}

describe("uplink send choices", () => {
  it.each(vectors.send_choices)("$id", ({ body, valid, canonical: want }) => {
    const written = fromJson(proto.CreateAgentSendAuthorizationRequestSchema, body);
    const r = canonicalChoice(clone(proto.CreateAgentSendAuthorizationRequestSchema, written));
    if (valid) {
      expect(r.replyToAddress).toBe(want?.reply_to_address ?? written.replyToAddress);
      expect(r.recipients?.allowedAddresses).toEqual(want?.allowed_addresses ?? written.recipients?.allowedAddresses);
    }
    expect(r.agentId !== "" && r.senderIdentityId !== "" && choiceValid(r)).toBe(valid);
  });
});

/**
 * The canonical set of recipients: To, Cc and Bcc, each address once and with the
 * header where it is first.
 */
function recipientsOf(d: proto.Draft) {
  const headers = new Map<string, proto.RecipientHeaderKind>();
  [d.to, d.cc, d.bcc].forEach((list, i) => {
    for (const address of list.map((a) => canonical(a.address))) {
      if (!headers.has(address)) headers.set(address, i + 1);
    }
  });
  return [...headers].map(([address, headerKind]) => ({ address, headerKind }));
}

interface Used {
  hourly: bigint;
  daily: bigint;
}

const fits = (l: proto.AgentSendLimitPolicy, used: Used, n: number) =>
  (l.hourlyRecipientLimit === undefined || used.hourly + BigInt(n) <= l.hourlyRecipientLimit) &&
  (l.dailyRecipientLimit === undefined || used.daily + BigInt(n) <= l.dailyRecipientLimit);

/** Whether an authorization covers the message to these recipients, apart from what was sent before. */
function covers(a: proto.AgentSendAuthorization, d: proto.Draft, recipients: { address: string }[]): boolean {
  if (!choiceValid(a)) return false;
  const replyTo = d.replyTo.length ? d.replyTo : [d.from!];
  if (replyTo.some((r) => canonical(r.address) !== a.replyToAddress)) return false;
  const { mode, allowedAddresses } = a.recipients!;
  const allowed =
    mode === AgentSendRecipientMode.ANY || recipients.every((r) => allowedAddresses.includes(r.address));
  const most = a.limits!.maxRecipientsPerMessage ?? Infinity;
  return allowed && recipients.length <= most && fits(a.limits!, { hourly: 0n, daily: 0n }, recipients.length);
}

/** A reference server for one draft, by the rules of mail.proto. */
class Drafts {
  draft: proto.Draft;
  submission?: proto.UplinkSubmission;
  /** The requests that sent the draft, as JSON. */
  readonly runs = new Map<string, string>();
  private readonly callers: Record<string, Caller>;
  private readonly identities: Record<string, Identity>;
  private ownReplyTo: proto.EmailAddress[] = [];
  private submitter = "";
  /** Whether the provider was called for the submission. */
  private called = false;
  /** Recipients that the provider may have. */
  private readonly unknown = new Set<string>();
  private deleted = false;
  private readonly hashes = new Map<string, string>();
  private readonly storage = new Map<string, { size: bigint; sha256: string }>();
  private readonly uploads = new Map<string, { caller: string; revision: bigint; ref: proto.AttachmentRef }>();
  private readonly pinned = new Map<string, string>();
  private readonly finalized = new Map<string, bigint>();

  private readonly mailbox?: proto.Mailbox;
  private readonly authorizations: Map<string, proto.AgentSendAuthorization>;
  private readonly used = new Map<string, Used>();

  constructor({ draft, mailbox, authorizations = [], used }: Scenario) {
    this.mailbox = mailbox === undefined ? undefined : read(proto.MailboxSchema, mailbox);
    this.authorizations = new Map(
      authorizations.map((a) => read(proto.AgentSendAuthorizationSchema, a)).map((a) => [a.id, a]),
    );
    if (used) this.used.set("asa_1", { hourly: BigInt(used.hourly), daily: BigInt(used.daily) });
    ({ callers: this.callers, identities: this.identities } = load().drafts);
    this.draft = read(proto.DraftSchema, draft);
    this.hash(this.draft, this.draft.snapshotHash);
  }

  /** The hash of what is sent; `next` is the one that the vector has for new content. */
  private hash(d: proto.Draft, next: string) {
    const { from, replyTo, to, cc, bcc, subject, bodyText, bodyHtml, inReplyToDeliveryId } = d;
    const attachments = d.attachments.map((a) => ({ ...a, id: "" }));
    const content = proto.toWireJsonString(
      proto.DraftSchema,
      create(proto.DraftSchema, { from, replyTo, to, cc, bcc, subject, bodyText, bodyHtml, inReplyToDeliveryId, attachments }),
    );
    const known = this.hashes.get(content);
    if (known !== undefined) return known;
    expect([...this.hashes.values()]).not.toContain(next);
    this.hashes.set(content, next);
    return next;
  }

  private change(d: proto.Draft, step: Step) {
    const id = this.identities[d.senderIdentityId];
    d.from = create(proto.EmailAddressSchema, { address: canonical(id.address), displayName: id.display_name });
    d.replyTo = this.ownReplyTo;
    if (!d.replyTo.length && id.reply_to_address) {
      d.replyTo = [create(proto.EmailAddressSchema, { address: canonical(id.reply_to_address) })];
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
        return this.dispatch(step) as undefined;
      case "reconcile":
        return this.reconcile(step) as undefined;
      case "authorize":
      case "update_authorization":
      case "revoke_authorization":
        return this.authorize(step, c);
      case "usage": {
        const { authorizationId } = read(proto.AgentSendAuthorizationUsageSchema, step.usage!);
        const { hourly: hourlyUsed, daily: dailyUsed } = this.usedBy(authorizationId);
        const got = create(proto.AgentSendAuthorizationUsageSchema, { authorizationId, hourlyUsed, dailyUsed });
        expect(wireOf(proto.AgentSendAuthorizationUsageSchema, got)).toEqual(step.usage);
        return;
      }
    }
    if (!this.opens(c) || this.deleted) return "not_found";
    if (step.op === "get") return;
    if (step.op === "submit") return this.submit(step, c, d);
    if (step.op === "submit_authorized") return this.submitAuthorized(step, c, d);
    if (step.op === "download_link") {
      if (!this.pinned.has(id)) return "not_found";
      expect(this.pinned.get(id)).toBe(step.stored_sha256);
      return;
    }
    if (!c.draft || !mayChange(read(proto.ActorRefSchema, c.actor), d.author)) return "permission_denied";
    const upload = this.uploads.get(id);
    if (step.op === "finalize") {
      if (!upload) return "not_found";
      if (upload.caller !== step.caller) return "permission_denied";
    }
    if (d.status === DraftStatus.SUBMITTED) return "state_conflict";
    switch (step.op) {
      case "update": {
        const r = read(proto.UpdateDraftRequestSchema, step.request);
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        const { senderIdentityId, to, cc, bcc, subject, bodyText, bodyHtml, inReplyToDeliveryId } = r;
        const addresses = [...r.replyTo, ...to, ...cc, ...bcc];
        for (const a of addresses) a.address = canonical(a.address);
        if (!addresses.every((a) => ADDRESS.test(a.address))) return "invalid_request";
        this.ownReplyTo = r.replyTo;
        const content = { senderIdentityId, to, cc, bcc, subject, bodyText, bodyHtml, inReplyToDeliveryId };
        this.change(Object.assign(d, content), step);
        return;
      }
      case "delete": {
        const code = staleness(read(proto.DeleteDraftRequestSchema, step.request).expectedRevision, d.revision);
        if (code) return code;
        this.deleted = true;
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
        this.uploads.set(id, { caller: step.caller, revision: d.revision, ref });
        return;
      }
      case "finalize": {
        const r = read(proto.FinalizeDraftAttachmentRequestSchema, step.request);
        if (this.finalized.get(id) === d.revision && r.expectedRevision === d.revision - 1n) return;
        const code = staleness(r.expectedRevision, d.revision);
        if (code) return code;
        if (upload?.revision !== d.revision) return "revision_conflict";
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
    return Boolean(seesDrafts(c) && c.send && (c.approve || !needsApproval(this.draft.author)));
  }

  private submit(step: Step, c: Caller, d: proto.Draft): string | undefined {
    const r = read(proto.SubmitDraftRequestSchema, step.request);
    const actor = read(proto.ActorRefSchema, c.actor);
    if (actor.kind !== "user" || !this.maySend(c)) return "permission_denied";
    if (!keyValid(r.idempotencyKey)) return "invalid_request";
    // Ignored, also when a repeat is compared.
    r.confirm = false;
    const key = JSON.stringify([step.caller, r.idempotencyKey]);
    const request = proto.toWireJsonString(proto.SubmitDraftRequestSchema, r);
    const earlier = this.runs.get(key);
    if (earlier) return earlier === request ? undefined : "idempotency_conflict";
    if (d.status === DraftStatus.SUBMITTED) return "state_conflict";
    const code = staleness(r.expectedRevision, d.revision);
    if (code) return code;
    if (r.expectedSnapshotHash !== d.snapshotHash) return "snapshot_conflict";
    const approval = needsApproval(d.author);
    if (approval && d.status !== DraftStatus.PENDING_REVIEW) return "state_conflict";
    if (!recipientsOf(d).length) return "state_conflict";
    this.queue(step.caller, actor, d);
    if (approval) this.submission!.approvedBy = actor;
    this.runs.set(key, request);
    return;
  }

  /** Makes the submission of a draft that passed every check. */
  private queue(caller: string, submittedBy: proto.ActorRef, d: proto.Draft) {
    d.status = DraftStatus.SUBMITTED;
    d.revision++;
    this.draft = d;
    const recipients = recipientsOf(d).map((r) =>
      create(proto.SubmissionRecipientOutcomeSchema, { ...r, state: Recipient.QUEUED, updatedAt: d.updatedAt }),
    );
    this.submission = create(proto.UplinkSubmissionSchema, {
      id: "sub_1",
      mailboxId: d.mailboxId,
      draftId: d.id,
      senderIdentityId: d.senderIdentityId,
      submittedBy,
      snapshotHash: d.snapshotHash,
      recipientCount: recipients.length,
      recipients,
      state: SubmissionState.QUEUED,
      revision: 1n,
      createdAt: d.createdAt,
      updatedAt: d.updatedAt,
    });
    this.submitter = caller;
  }

  private usedBy(id: string): Used {
    return this.used.get(id) ?? { hourly: 0n, daily: 0n };
  }

  private reserve(id: string, n: number) {
    const { hourly, daily } = this.usedBy(id);
    this.used.set(id, { hourly: hourly + BigInt(n), daily: daily + BigInt(n) });
  }

  /** Whether the caller sees drafts. An agent also needs to be ACTIVE, in a mailbox that a grant can open to it. */
  private opens(c: Caller) {
    const actor = read(proto.ActorRefSchema, c.actor);
    const m = this.mailbox;
    return seesDrafts(c) && (actor.kind !== "agent" || (c.active !== false && (!m || openTo(m, actor.id))));
  }

  /**
   * Whether the agent can get an authorization for the mailbox: it is the assigned one, or may read
   * the HUMAN mailbox by its own grant.
   */
  private letsIn(m: proto.Mailbox, agentId: string) {
    if (agentId === "" || !openTo(m, agentId)) return false;
    if (m.mailboxClass === MailboxClass.AGENT) return true;
    return Object.values(this.callers).some((c) => {
      const actor = read(proto.ActorRefSchema, c.actor);
      return actor.kind === "agent" && actor.id === agentId && c.read === true;
    });
  }

  /** Whether the caller is an agent that may change this draft now. */
  private agentMaySend(c: Caller, d: proto.Draft) {
    const actor = read(proto.ActorRefSchema, c.actor);
    return Boolean(actor.kind === "agent" && this.opens(c) && c.draft && mayChange(actor, d.author));
  }

  /** The calls of people that manage authorizations. */
  private authorize(step: Step, c: Caller): string | undefined {
    const actor = read(proto.ActorRefSchema, c.actor);
    const schema = proto.AgentSendAuthorizationSchema;
    if (!c.read) return "not_found";
    if (actor.kind !== "user" || !c.authorize) return "permission_denied";
    const now = this.draft.updatedAt;
    let a: proto.AgentSendAuthorization;
    if (step.op === "authorize") {
      const r = canonicalChoice(read(proto.CreateAgentSendAuthorizationRequestSchema, step.request));
      const { agentId, senderIdentityId, replyToAddress, recipients, limits } = r;
      const m = this.mailbox!;
      if (!this.letsIn(m, agentId) || !(senderIdentityId in this.identities) || !choiceValid(r)) return "invalid_request";
      const active = [...this.authorizations.values()].filter((o) => o.state === AgentSendAuthorizationState.ACTIVE);
      if (active.some((o) => o.senderIdentityId === senderIdentityId)) return "state_conflict";
      a = create(schema, {
        // Uplink makes the ID.
        id: step.authorization === undefined ? "" : read(schema, step.authorization).id,
        mailboxId: m.id,
        agentId,
        senderIdentityId,
        replyToAddress,
        recipients,
        limits,
        state: AgentSendAuthorizationState.ACTIVE,
        revision: 1n,
        authorizedBy: actor,
        createdAt: now,
        updatedAt: now,
      });
    } else {
      // Each scenario changes only this one.
      const before = this.authorizations.get("asa_1")!;
      a = clone(schema, before);
      if (step.op === "revoke_authorization") {
        const r = read(proto.RevokeAgentSendAuthorizationRequestSchema, step.request);
        const code = staleness(r.expectedRevision, a.revision);
        if (code) return code;
        if (a.state !== AgentSendAuthorizationState.ACTIVE) return "state_conflict";
        a.revision++;
        Object.assign(a, { state: AgentSendAuthorizationState.REVOKED, revokedBy: actor, revokedAt: now });
      } else {
        const r = canonicalChoice(read(proto.UpdateAgentSendAuthorizationRequestSchema, step.request));
        if (!updateValid(r)) return "invalid_request";
        const code = staleness(r.expectedRevision, a.revision);
        if (code) return code;
        if (a.state !== AgentSendAuthorizationState.ACTIVE) return "state_conflict";
        const { replyToAddress, recipients } = r;
        Object.assign(a, { replyToAddress, recipients, limits: newLimits(a.limits!, r) });
        if (!choiceValid(a)) return "invalid_request";
        if (!equals(schema, a, before)) {
          a.revision++;
          a.authorizedBy = actor;
        }
      }
    }
    this.authorizations.set(a.id, a);
    expect(wireOf(schema, a)).toEqual(step.authorization);
    return;
  }

  private submitAuthorized(step: Step, c: Caller, d: proto.Draft): string | undefined {
    const r = read(proto.SubmitAuthorizedDraftRequestSchema, step.request);
    const actor = read(proto.ActorRefSchema, c.actor);
    if (!this.agentMaySend(c, d)) return "permission_denied";
    if (r.expectedRevision < 1n || r.expectedSnapshotHash === "") return "invalid_request";
    if (r.authorizationId === "" || r.expectedAuthorizationRevision < 1n) return "invalid_request";
    if (!keyValid(r.idempotencyKey)) return "invalid_request";
    const key = JSON.stringify([step.caller, r.idempotencyKey]);
    const request = proto.toWireJsonString(proto.SubmitAuthorizedDraftRequestSchema, r);
    const earlier = this.runs.get(key);
    if (earlier) return earlier === request ? undefined : "idempotency_conflict";
    if (d.status !== DraftStatus.EDITING) return "state_conflict";
    const code = staleness(r.expectedRevision, d.revision);
    if (code) return code;
    if (r.expectedSnapshotHash !== d.snapshotHash) return "snapshot_conflict";
    const recipients = recipientsOf(d);
    if (!recipients.length) return "state_conflict";
    const a = this.authorizations.get(r.authorizationId);
    if (
      a?.state !== AgentSendAuthorizationState.ACTIVE ||
      a.agentId !== actor.id ||
      a.mailboxId !== d.mailboxId ||
      a.senderIdentityId !== d.senderIdentityId
    ) {
      return "authorization_required";
    }
    if (a.revision !== r.expectedAuthorizationRevision) return "authorization_conflict";
    if (!covers(a, d, recipients)) return "outside_authorization";
    const n = recipients.length;
    if (!fits(a.limits!, this.usedBy(a.id), n)) return "quota_exhausted";
    this.reserve(a.id, n);
    this.queue(step.caller, actor, d);
    this.submission!.agentAuthorization = create(proto.AgentSendProvenanceSchema, {
      authorizationId: a.id,
      authorizationRevision: a.revision,
      authorizedBy: a.authorizedBy,
    });
    this.runs.set(key, request);
    return;
  }

  /** Why nothing may be sent now, or UNSPECIFIED. */
  private refusal(): proto.SubmissionFailureReason {
    const c = this.callers[this.submitter];
    const bound = this.submission!.agentAuthorization;
    if (!(bound ? this.agentMaySend(c, this.draft) : this.maySend(c))) return SubmissionFailureReason.POLICY_REVOKED;
    if (!bound) return SubmissionFailureReason.UNSPECIFIED;
    const a = this.authorizations.get(bound.authorizationId);
    return a?.state === AgentSendAuthorizationState.ACTIVE && a.revision === bound.authorizationRevision
      ? SubmissionFailureReason.UNSPECIFIED
      : SubmissionFailureReason.AUTHORIZATION_REVOKED;
  }

  /**
   * Calls the provider for the recipients that may be sent to, or ends them when that
   * isn't allowed any more. While it is unknown what the provider took, it does neither.
   */
  private dispatch({ directory_stale, accepted }: Step) {
    const s = this.submission!;
    const open = s.recipients.filter((r) => [Recipient.QUEUED, Recipient.DEFERRED].includes(r.state));
    if (!open.length || this.unknown.size || (s.agentAuthorization && directory_stale)) return;
    s.revision++;
    const reason = this.refusal();
    if (reason !== SubmissionFailureReason.UNSPECIFIED) {
      for (const r of open) Object.assign(r, { state: Recipient.FAILED_PERMANENT, failureReason: reason });
      s.failureReason = reason;
      s.state = this.called ? aggregate(s.recipients) : SubmissionState.REVOKED_BEFORE_DISPATCH;
      if (!this.called && s.agentAuthorization) this.reserve(s.agentAuthorization.authorizationId, -s.recipientCount);
      return;
    }
    this.called = true;
    for (const r of open) {
      if (!accepted || accepted.includes(r.address)) r.state = Recipient.ACCEPTED;
      else this.unknown.add(r.address);
    }
    this.settle();
  }

  /** Takes in what the provider says that it took. It sends nothing, so it needs no authority. */
  private reconcile({ accepted = [], not_taken = [] }: Step) {
    const s = this.submission!;
    s.revision++;
    for (const r of s.recipients) {
      const took = accepted.includes(r.address);
      if (!took && !not_taken.includes(r.address)) continue;
      if (this.unknown.delete(r.address) && took) r.state = Recipient.ACCEPTED;
    }
    this.settle();
  }

  private settle() {
    const s = this.submission!;
    s.state = this.unknown.size ? SubmissionState.AMBIGUOUS_RECONCILING : aggregate(s.recipients);
  }
}

describe("uplink drafts", () => {
  it.each(vectors.drafts.scenarios)("$id", (scenario) => {
    const server = new Drafts(scenario);
    scenario.steps.forEach((step, i) => {
      const before = wireOf(proto.DraftSchema, server.draft);
      const at = `step ${i}, ${step.op}`;
      expect(server.run(step), at).toBe(step.error);
      expect(wireOf(proto.DraftSchema, server.draft), at).toEqual(step.draft ?? before);
      if (step.submission) {
        read(proto.UplinkSubmissionSchema, step.submission);
        expect(wireOf(proto.UplinkSubmissionSchema, server.submission!), at).toEqual(step.submission);
      }
      if (server.submission?.agentAuthorization) {
        expect(server.submission.approvedBy, at).toBeUndefined();
        expect(server.submission.submittedBy?.kind, at).toBe("agent");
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
