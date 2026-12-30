import {
  create,
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type JsonObject,
  type JsonValue,
  type Message,
} from "@bufbuild/protobuf";
import type { GenMessage } from "@bufbuild/protobuf/codegenv2";
import { timestampFromDate, type Timestamp } from "@bufbuild/protobuf/wkt";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface TemplateStep {
  type: string;
  worker?: boolean;
  timed_wake?: boolean;
  review?: boolean;
  publishes?: boolean;
  closed?: boolean;
  approver_role_id?: string;
  required_approvers?: number;
  subject_kind?: string;
}
interface Template {
  first_step: string;
  review_step?: string;
  steps: Record<string, TemplateStep>;
  transitions: [string, string][];
}
type Receipt = Record<string, JsonValue>;
interface World {
  fort_id: string;
  combine_available: boolean;
  principals: Record<string, { kind: string; grants: { capability: string; instance: string }[] }>;
  instances: Record<
    string,
    { template: string; repo_id: string; peers: Record<string, { source_fort_id: string; fetch_principal: string }> }
  >;
  /** Receipts by repository and import ID. */
  imports: Record<string, Record<string, Receipt>>;
}
interface Request {
  as: string | null;
  method: string;
  path: string;
  body?: JsonValue;
  status: number;
  code?: string;
  fields?: string[];
  response?: JsonValue;
  work_items: number;
  during_import_read?: Request;
}
type Step = { set: JsonValue } | { move: { work_item_id: string; to: string } } | { delete: { work_item_id: string } } | { restart: true } | Request;
interface Vectors {
  requests: Record<string, JsonValue>;
  payloads: { id: string; base: string; patch?: JsonValue; valid: boolean; payload_sha256?: string }[];
  template: JsonValue;
  templates: { id: string; patch?: JsonValue; supports_fix_offer: boolean }[];
  world: JsonValue;
  scenarios: { id: string; title: string; steps: Step[] }[];
  binding: JsonValue;
  gate_subjects: {
    id: string;
    kind: string;
    ref: string;
    details: { key: string; label: string; value: string }[];
    action: Record<string, string>;
    digest: string;
  }[];
  subjects: { id: string; patch?: JsonValue; subject: JsonValue; action: Record<string, string> }[];
  checks: {
    id: string;
    at: string;
    receipt_patch?: JsonValue;
    branch_tip?: string;
    approved_digest?: string;
    combine_available?: boolean;
    code?: string;
  }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_peer_intake.json", import.meta.url), "utf8"),
) as Vectors;

const isObject = (v: JsonValue | undefined): v is JsonObject =>
  typeof v === "object" && v !== null && !Array.isArray(v);

/** Applies a JSON merge patch (RFC 7396). */
function mergePatch(doc: JsonValue | undefined, patch: JsonValue | undefined): JsonValue {
  if (patch === undefined) return doc ?? null;
  if (!isObject(patch)) return patch;
  const out = new Map(Object.entries(isObject(doc) ? doc : {}));
  for (const [k, v] of Object.entries(patch)) {
    if (v === null) out.delete(k);
    else out.set(k, mergePatch(out.get(k), v));
  }
  return Object.fromEntries(out);
}

/** The digest of "Payload digest" over fields. */
function canonicalSha256(fields: string[]): string {
  const h = createHash("sha256");
  for (const f of fields) h.update(`${Buffer.byteLength(f)}:${f}\n`);
  return h.digest("hex");
}

const payloadSha256 = (r: proto.SubmitPeerIntakeRequest) =>
  canonicalSha256([
    "workfort.flow.peer-intake-payload.v1",
    r.handoffId,
    `PEER_INTAKE_KIND_${proto.PeerIntakeKind[r.kind]}`,
    r.title,
    r.summary,
    r.severity,
    r.sourceRef,
    r.revisionOffer?.offerId ?? "",
    r.revisionOffer?.sourceRepoId ?? "",
    r.revisionOffer?.targetRepoId ?? "",
    r.revisionOffer?.baseSha ?? "",
    r.revisionOffer?.headSha ?? "",
    r.revisionOffer?.bundleSha256 ?? "",
  ]);

const idForm = /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/;
const opaqueForm = /^[!-~]{1,200}$/;
const commitSha = /^[0-9a-f]{40}$/;
const bareSha256 = /^[0-9a-f]{64}$/;
const codePoints = (s: string) => [...s].length;
const cleanText = (s: string, multiline: boolean) =>
  !/[\p{Cc}\u202a-\u202e\u2066-\u2069]/u.test(multiline ? s.replace(/[\n\t]/g, "") : s);
const validPriority = (s: string) => ["", "critical", "high", "normal", "low"].includes(s);

/** Reads a body strictly; undefined if refused. */
function parse<T extends Message>(schema: GenMessage<T>, body: JsonValue | undefined): T | undefined {
  try {
    return fromJson(schema, body ?? null) as T;
  } catch {
    return undefined;
  }
}

/** Reads a submission as "Submitting" demands; undefined if refused. */
function parseSubmission(body: JsonValue | undefined): proto.SubmitPeerIntakeRequest | undefined {
  const r = parse(proto.SubmitPeerIntakeRequestSchema, body);
  if (!r) return undefined;
  const o = r.revisionOffer;
  const offerOk =
    r.kind === proto.PeerIntakeKind.ISSUE
      ? o === undefined
      : r.kind === proto.PeerIntakeKind.FIX_OFFER &&
        o !== undefined &&
        [o.offerId, o.sourceRepoId, o.targetRepoId].every((s) => opaqueForm.test(s)) &&
        commitSha.test(o.baseSha) &&
        commitSha.test(o.headSha) &&
        o.baseSha !== o.headSha &&
        bareSha256.test(o.bundleSha256);
  const ok =
    offerOk &&
    idForm.test(r.handoffId) &&
    r.title.trim() !== "" &&
    codePoints(r.title) <= 200 &&
    cleanText(r.title, false) &&
    Buffer.byteLength(r.summary) <= 16384 &&
    cleanText(r.summary, true) &&
    validPriority(r.severity) &&
    codePoints(r.sourceRef) <= 200 &&
    cleanText(r.sourceRef, false);
  return ok ? r : undefined;
}

const templates = new Map(
  vectors.templates.map((t) => [t.id, mergePatch(vectors.template, t.patch) as unknown as Template]),
);

/** The check of the template in "Deciding". */
function supportsFixOffer(t: Template): boolean {
  const review = t.steps[t.review_step ?? ""];
  if (t.review_step === undefined || review?.type !== "task" || review.worker || review.timed_wake) return false;
  let gated = false;
  const reached = new Set([t.review_step]);
  for (const key of reached) {
    const s = t.steps[key];
    if (
      s?.type === "gate" &&
      s.approver_role_id &&
      (s.required_approvers ?? 0) >= 1 &&
      s.subject_kind === "peer-revision"
    ) {
      gated = true;
      continue;
    }
    if (s?.publishes) return false;
    for (const [from, to] of t.transitions) if (from === key) reached.add(to);
  }
  return gated;
}

/** The digest of "Subject digest". */
function gateSubjectDigest(
  s: { kind: string; ref: string; details: { key: string; label: string; value: string }[] },
  action: Record<string, string>,
): string {
  const inputs = Object.entries(action).sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  return canonicalSha256([
    "workfort.flow.gate-subject.1",
    s.kind,
    s.ref,
    String(s.details.length),
    ...s.details.flatMap((d) => [d.key, d.label, d.value]),
    String(inputs.length),
    ...inputs.flat(),
  ]);
}

/** Names shared with the receipt of Combine, in the order of the details of the subject. */
const bindingFields = proto.PeerRevisionBindingSchema.fields.filter((f) => f.name !== "bound_at");
const bindingValue = (b: proto.PeerRevisionBinding, f: (typeof bindingFields)[number]) =>
  (b as unknown as Record<string, string>)[f.localName] ?? "";
const labels: Record<string, string> = {
  import_id: "Import ID",
  offer_id: "Offer ID",
  source_fort_id: "Source Fort ID",
  source_repo_id: "Source repo ID",
  target_fort_id: "Target Fort ID",
  target_repo_id: "Target repo ID",
  peer_principal: "Peer principal",
  base_sha: "Base SHA",
  head_sha: "Head SHA",
  head_tree_sha: "Head tree SHA",
  bundle_sha256: "Bundle SHA-256",
  quarantine_ref: "Quarantine ref",
};

/** The subject of a binding, and its action. */
function peerRevisionSubject(b: proto.PeerRevisionBinding) {
  const action = Object.fromEntries(bindingFields.map((f) => [f.name, bindingValue(b, f)]));
  const details = Object.entries(action).map(([key, value]) => ({ key, label: labels[key] ?? "", value }));
  const s = { kind: "peer-revision", ref: b.headSha, details };
  const digest = gateSubjectDigest(s, action);
  return { subject: create(proto.ApprovalSubjectSchema, { ...s, digest }), action };
}

interface Answer {
  status: number;
  code?: string;
  fields?: string[];
  body?: JsonValue;
}
const refuse = (status: number, code: string, fields?: string[]): Answer => ({ status, code, fields });
const answer = <T extends Message>(schema: GenMessage<T>, body: T, status = 200): Answer => ({
  status,
  body: proto.toWireJson(schema, body as never),
});

const State = proto.PeerIntakeState;

/** A small Flow that follows peer_intake.proto. */
class Fort {
  world = vectors.world as unknown as World;
  now: Timestamp | undefined;
  readonly intakes: proto.PeerIntakeRecord[] = [];
  readonly items: proto.WorkItem[] = [];
  private created = 0;

  /** Whether a principal has a capability on an instance. A wildcard never gives peer:intake. */
  private has(principal: string, capability: string, instance: string): boolean {
    return (this.world.principals[principal]?.grants ?? []).some(
      (g) =>
        ["*", instance].includes(g.instance) &&
        (g.capability === capability || (g.capability === "*" && capability !== "peer:intake")),
    );
  }

  private isPeer(principal: string): boolean {
    return Object.values(this.world.instances).some((i) => i.peers[principal] !== undefined);
  }

  handle(s: Request): Answer {
    const url = new URL(s.path, "http://flow.invalid");
    const m = /^\/v1\/instances\/([^/]+)\/(peer-intakes?)(?:\/([^/]+))?(?:\/(accept|decline))?$/.exec(url.pathname);
    if (!m) throw new Error(`no route ${s.path}`);
    const [, instance = "", surface, id, action] = m;
    if (s.as === null) return refuse(401, "unauthenticated");
    const denied = refuse(403, "permission_denied");
    if (surface === "peer-intake") {
      const listed = this.world.instances[instance]?.peers[s.as] !== undefined;
      if (!listed || !this.has(s.as, "peer:intake", instance)) return denied;
      if (s.method === "POST") return this.submit(s, s.as, instance);
      const own = this.byKey(s.as, instance, id);
      return own && this.sameFort(own) ? this.receipt(own) : refuse(404, "not_found");
    }
    if (this.isPeer(s.as) || !this.has(s.as, "work_item:read", instance)) return denied;
    if (action && !this.has(s.as, "work_item:write", instance)) return denied;
    if (!action) return this.list(instance, url.searchParams.get("state"));
    const intake = this.intakes.find((r) => r.intakeId === id && r.instanceId === instance);
    if (!intake) return refuse(404, "not_found");
    return action === "accept" ? this.accept(s, s.as, intake) : this.decline(s, s.as, intake);
  }

  private byKey(principal: string, instance: string, handoff: string | undefined) {
    return this.intakes.find(
      (r) => r.senderPrincipal === principal && r.instanceId === instance && r.handoffId === handoff,
    );
  }

  /** Whether the sender still stands for the fort it submitted for. */
  private sameFort(r: proto.PeerIntakeRecord): boolean {
    return this.world.instances[r.instanceId]?.peers[r.senderPrincipal]?.source_fort_id === r.sourceFortId;
  }

  private receipt(r: proto.PeerIntakeRecord, status = 200): Answer {
    const { handoffId, instanceId, kind, state, payloadSha256, publicNote, receivedAt, updatedAt } = r;
    const body = { handoffId, instanceId, kind, state, payloadSha256, publicNote, receivedAt, updatedAt };
    return answer(proto.PeerIntakeReceiptSchema, create(proto.PeerIntakeReceiptSchema, body), status);
  }

  private submit(s: Request, as: string, instance: string): Answer {
    const req = parseSubmission(s.body);
    if (!req) return refuse(400, "invalid_request");
    const digest = payloadSha256(req);
    const known = this.byKey(as, instance, req.handoffId);
    if (known) {
      const same = this.sameFort(known) && known.payloadSha256 === digest;
      return same ? this.receipt(known) : refuse(409, "idempotency_conflict");
    }
    const { handoffId, kind, title, summary, severity, sourceRef, revisionOffer } = req;
    const record = create(proto.PeerIntakeRecordSchema, {
      intakeId: `pin_${this.intakes.length + 1}`,
      instanceId: instance,
      state: State.PENDING_ACCEPTANCE,
      senderPrincipal: as,
      sourceFortId: this.world.instances[instance]?.peers[as]?.source_fort_id,
      targetFortId: this.world.fort_id,
      ...{ handoffId, kind, title, summary, severity, sourceRef, revisionOffer },
      payloadSha256: digest,
      receivedAt: this.now,
      updatedAt: this.now,
    });
    this.intakes.push(record);
    return this.receipt(record, 201);
  }

  private list(instance: string, name: string | null): Answer {
    const state = proto.PeerIntakeStateSchema.values.find((v) => v.name === name)?.number;
    if (name !== null && state === undefined) return refuse(400, "invalid_request");
    const intakes = this.intakes.filter((r) => r.instanceId === instance && (!state || r.state === state)).reverse();
    return answer(proto.ListPeerIntakesResponseSchema, create(proto.ListPeerIntakesResponseSchema, { intakes }));
  }

  private decide(r: proto.PeerIntakeRecord, as: string, state: proto.PeerIntakeState): void {
    r.state = state;
    r.decidedAt = r.updatedAt = this.now;
    r.decidedBy = create(proto.ActorRefSchema, { id: as, kind: this.world.principals[as]?.kind });
  }

  private decline(s: Request, as: string, r: proto.PeerIntakeRecord): Answer {
    const req = parse(proto.DeclinePeerIntakeRequestSchema, s.body);
    if (!req || codePoints(req.publicNote) > 1000 || !cleanText(req.publicNote, true)) {
      return refuse(400, "invalid_request");
    }
    if (r.state === State.PENDING_ACCEPTANCE) {
      this.decide(r, as, State.DECLINED);
      r.publicNote = req.publicNote;
    } else if (r.state !== State.DECLINED || r.publicNote !== req.publicNote) {
      return refuse(409, "already_decided");
    }
    return answer(proto.PeerIntakeRecordSchema, r);
  }

  /** The answer to an accept of an intake that isn't pending any more. */
  private decided(r: proto.PeerIntakeRecord, importId: string): Answer {
    const sameImport = (r.revisionBinding?.importId ?? "") === importId;
    if (r.state === State.DECLINED || !sameImport) return refuse(409, "already_decided");
    // Undefined if the item was deleted.
    const workItem = this.items.find((w) => w.id === r.workItemId);
    const schema = proto.AcceptPeerIntakeResponseSchema;
    return answer(schema, create(schema, { intake: r, workItem }));
  }

  private accept(s: Request, as: string, r: proto.PeerIntakeRecord): Answer {
    const fix = r.kind === proto.PeerIntakeKind.FIX_OFFER;
    if (fix && !this.has(as, "work_item:transition", r.instanceId)) return refuse(403, "permission_denied");
    const req = parse(proto.AcceptPeerIntakeRequestSchema, s.body);
    const ok =
      req &&
      validPriority(req.priority) &&
      ["", "backlog", "icebox"].includes(req.bucket) &&
      (fix ? idForm.test(req.importId) : req.importId === "");
    if (!ok) return refuse(400, "invalid_request");
    if (r.state !== State.PENDING_ACCEPTANCE) return this.decided(r, req.importId);

    const instance = this.world.instances[r.instanceId];
    const template = templates.get(instance?.template ?? "");
    if (!instance || !template) throw new Error("no template");
    let binding: proto.PeerRevisionBinding | undefined;
    if (fix) {
      if (!supportsFixOffer(template)) return refuse(422, "template_unsupported");
      if (!this.world.combine_available) return refuse(503, "combine_unavailable");
      const receipt = this.world.imports[instance.repo_id]?.[req.importId];
      if (s.during_import_read) this.check(s.during_import_read);
      if (!receipt) return refuse(422, "import_not_found");
      if (receipt.status !== "REVISION_IMPORT_STATUS_QUARANTINED") return refuse(422, "import_not_quarantined");
      const wrong = this.mismatches(r, req.importId, receipt);
      if (wrong.length > 0) return refuse(422, "import_mismatch", wrong);
      const values = Object.fromEntries(bindingFields.map((f) => [f.localName, receipt[f.name]]));
      binding = create(proto.PeerRevisionBindingSchema, { ...values, boundAt: this.now });
    }
    // One transaction, only if the intake is still pending.
    if (this.intakes.find((i) => i === r)?.state !== State.PENDING_ACCEPTANCE) return this.decided(r, req.importId);
    const item = create(proto.WorkItemSchema, {
      id: `wi_${++this.created}`,
      instanceId: r.instanceId,
      title: r.title,
      description: r.summary,
      currentStepId: fix ? template.review_step : template.first_step,
      priority: req.priority || "normal",
      milestoneId: req.milestoneId,
      bucket: req.bucket || "backlog",
      createdAt: this.now,
      updatedAt: this.now,
    });
    this.items.push(item);
    this.decide(r, as, State.ACCEPTED);
    r.workItemId = item.id;
    r.revisionBinding = binding;
    return this.decided(r, req.importId);
  }

  /** The fields of the receipt that aren't as "Deciding" demands. */
  private mismatches(r: proto.PeerIntakeRecord, importId: string, receipt: Receipt): string[] {
    const instance = this.world.instances[r.instanceId];
    const peer = instance?.peers[r.senderPrincipal];
    const o = r.revisionOffer;
    const want: Record<string, (string | undefined)[]> = {
      import_id: [importId],
      source_fort_id: [r.sourceFortId, peer?.source_fort_id],
      target_fort_id: [r.targetFortId, this.world.fort_id],
      source_repo_id: [o?.sourceRepoId],
      target_repo_id: [o?.targetRepoId, instance?.repo_id],
      offer_id: [o?.offerId],
      peer_principal: [peer?.fetch_principal],
      base_sha: [o?.baseSha],
      head_sha: [o?.headSha],
      bundle_sha256: [o?.bundleSha256],
      quarantine_ref: [],
    };
    const wrong = Object.entries(want)
      .filter(([k, values]) => !receipt[k] || values.some((v) => v !== receipt[k]))
      .map(([k]) => k);
    return commitSha.test(String(receipt.head_tree_sha)) ? wrong : [...wrong, "head_tree_sha"];
  }

  /** Moves a local item and derives the coarse state from its step. */
  move(id: string, to: string): void {
    const r = this.intakes.find((i) => i.workItemId === id);
    const step = templates.get(this.world.instances[r?.instanceId ?? ""]?.template ?? "")?.steps[to];
    if (!r || !step) throw new Error(`can't move ${id} to ${to}`);
    const review = step.review || step.type === "gate";
    const state = step.closed ? State.RESOLVED : review ? State.IN_REVIEW : State.IN_PROGRESS;
    if (r.state !== state) r.updatedAt = this.now;
    r.state = state;
  }

  delete(id: string): void {
    const i = this.items.findIndex((w) => w.id === id);
    if (i < 0) throw new Error(`no item ${id}`);
    this.items.splice(i, 1);
  }

  check(s: Request): void {
    const got = this.handle(s);
    const at = `${s.method} ${s.path} as ${s.as} at ${this.now?.seconds}`;
    expect({ status: got.status, code: got.code, fields: got.fields?.sort() }, at).toEqual({
      status: s.status,
      code: s.code,
      fields: s.fields && [...s.fields].sort(),
    });
    expect(this.items.length, at).toBe(s.work_items);
    if (s.response !== undefined) expect(got.body, at).toEqual(s.response);
  }
}

describe("peer intake", () => {
  it.each(vectors.payloads)("payload $id", (v) => {
    const r = parseSubmission(mergePatch(vectors.requests[v.base], v.patch));
    expect(r !== undefined).toBe(v.valid);
    if (!r) return;
    const schema = proto.SubmitPeerIntakeRequestSchema;
    expect(payloadSha256(r)).toBe(v.payload_sha256);
    expect(equals(schema, fromBinary(schema, toBinary(schema, r)), r)).toBe(true);
    expect(parseSubmission(proto.toWireJson(schema, r))).toEqual(r);
  });

  it.each(vectors.templates)("template $id", (v) => {
    expect(supportsFixOffer(templates.get(v.id) as Template)).toBe(v.supports_fix_offer);
  });

  it.each(vectors.scenarios)("scenario $id", ({ steps }) => {
    const fort = new Fort();
    steps.forEach((s, i) => {
      fort.now = timestampFromDate(new Date(Date.UTC(2026, 11, 30, 10, i + 1)));
      if ("set" in s) fort.world = mergePatch(fort.world as unknown as JsonValue, s.set) as unknown as World;
      else if ("move" in s) fort.move(s.move.work_item_id, s.move.to);
      else if ("delete" in s) fort.delete(s.delete.work_item_id);
      else if (!("restart" in s)) fort.check(s);
    });
  });

  // Flow itself computed these digests.
  it.each(vectors.gate_subjects)("gate subject $id", (v) => {
    expect(gateSubjectDigest(v, v.action)).toBe(v.digest);
  });

  it.each(vectors.subjects)("subject $id", (v) => {
    const binding = fromJson(proto.PeerRevisionBindingSchema, mergePatch(vectors.binding, v.patch));
    const { subject, action } = peerRevisionSubject(binding);
    expect(proto.toWireJson(proto.ApprovalSubjectSchema, subject)).toEqual(v.subject);
    expect(action).toEqual(v.action);
  });

  it.each(vectors.checks)("check $id", (v) => {
    const b = fromJson(proto.PeerRevisionBindingSchema, vectors.binding);
    const stored = (vectors.world as unknown as World).imports[b.targetRepoId]?.[b.importId];
    const patched = mergePatch(stored, v.receipt_patch);
    const receipt = fromJson(proto.RevisionImportReceiptSchema, patched);
    const ok =
      receipt.status === proto.RevisionImportStatus.PROMOTED &&
      receipt.promotedBranch !== "" &&
      v.branch_tip === b.headSha &&
      bindingFields.every((f) => (patched as Receipt)[f.name] === bindingValue(b, f)) &&
      (v.at === "gate" || v.approved_digest === peerRevisionSubject(b).subject.digest);
    const code = v.combine_available === false ? "combine_unavailable" : ok ? undefined : "revision_mismatch";
    expect(code).toBe(v.code);
  });
});
