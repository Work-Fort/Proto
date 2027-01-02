import { create, equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { timestampDate } from "@bufbuild/protobuf/wkt";
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";
import { file_workfort_sentinel_v1_binding } from "./gen/workfort/sentinel/v1/binding_pb.js";
import { file_workfort_sentinel_v1_connected_client } from "./gen/workfort/sentinel/v1/connected_client_pb.js";
import { file_workfort_sentinel_v1_device_protocol } from "./gen/workfort/sentinel/v1/device_protocol_pb.js";
import { file_workfort_sentinel_v1_enrollment } from "./gen/workfort/sentinel/v1/enrollment_pb.js";
import { file_workfort_sentinel_v1_inventory } from "./gen/workfort/sentinel/v1/inventory_pb.js";
import { file_workfort_sentinel_v1_posture } from "./gen/workfort/sentinel/v1/posture_pb.js";
import { file_workfort_sentinel_v1_rollout } from "./gen/workfort/sentinel/v1/rollout_pb.js";

const {
  DeviceKeyAlgorithm,
  DeviceOperationState: State,
  DiagnosticKind,
  LocalSignInState,
  OsFamily,
  PostureCheck,
  PostureCheckResult,
  RestartChoice,
  RestartMode,
  UpdateCurrency,
  UpdateSelection,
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

type Signature = { id: string; key: JsonValue; valid: boolean; lines?: string[] } & (
  | { purpose: "claim"; request: JsonValue }
  | { purpose: "confirm"; request: JsonValue; challenge: string }
  | { purpose: "request"; type: string; body: string; credential: string; proof: JsonValue }
);

interface Vectors {
  messages: Body[];
  refused_bodies: Body[];
  absent_fields: Record<string, string[]>;
  signatures: Signature[];
  actions: { id: string; os_family: string; supports_partial_security_updates?: boolean; action: JsonValue; normalized?: JsonValue; sha256?: string }[];
  claim_operation: JsonValue;
  claims: { id: string; operation_state: string; request: JsonValue; result: string }[];
  target_devices: JsonValue[];
  targets: { id: string; target: JsonValue; matches: string[] }[];
  restart_policies: Checked[];
  restart_decisions: { id: string; notice: JsonValue; decision: JsonValue; valid: boolean }[];
  postures: { id: string; binding: JsonValue; now: string; device: JsonValue; satisfied: string[] }[];
  rollout_counts: (Checked & { update: boolean })[];
  results: Checked[];
  // classes are in the order of the Fort. Without a request the user never set pins, and
  // without pins the request is refused.
  class_pins: { id: string; classes: string[]; request?: JsonValue; classes_now?: string[]; pins?: JsonValue }[];
  client_reports: Checked[];
  connected_clients: { user_id: string; report: JsonValue }[];
  // Without reads_all the caller is usr_1. facts_generation is that of the last check-in.
  client_lists: {
    id: string;
    devices: { state: string; enrollment_generation: number; facts_generation: number; facts: JsonValue }[];
    reads_all: boolean;
    user_id?: string;
    clients: string[];
    summary: JsonValue;
  }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sentinel_v1.json", import.meta.url), "utf8"),
) as Vectors;

const files = [
  file_workfort_sentinel_v1_binding,
  file_workfort_sentinel_v1_posture,
  file_workfort_sentinel_v1_enrollment,
  file_workfort_sentinel_v1_inventory,
  file_workfort_sentinel_v1_rollout,
  file_workfort_sentinel_v1_device_protocol,
  file_workfort_sentinel_v1_connected_client,
];
const schemas = new Map<string, DescMessage>(files.flatMap((f) => f.messages.map((m) => [m.typeName, m] as const)));

function schemaOf(type: string): DescMessage {
  const schema = schemas.get(type);
  if (!schema) throw new Error(`no message ${type}`);
  return schema;
}

// Strict, and the same again when it is written.
function read<Desc extends DescMessage>(schema: Desc, body: JsonValue): MessageShape<Desc> {
  const m = fromJson(schema, body);
  expect(proto.toWireJson(schema, m)).toEqual(body);
  return m;
}

const sha256 = (b: string | Uint8Array) => createHash("sha256").update(b).digest("hex");
const enumName = (schema: { values: readonly { number: number; name: string }[] }, n: number) =>
  schema.values.find((v) => v.number === n)?.name ?? "";

function verifies(key: proto.DevicePublicKey, lines: string[], signature: Uint8Array): boolean {
  if (lines.some((l) => /[\r\n]/.test(l)) || signature.length !== 64) return false;
  const publicKey = createPublicKey({ key: Buffer.from(key.spkiDer), format: "der", type: "spki" });
  const message = Buffer.from(lines.join("\n"));
  switch (key.algorithm) {
    case DeviceKeyAlgorithm.ED25519:
      return publicKey.asymmetricKeyType === "ed25519" && verify(null, message, publicKey, signature);
    case DeviceKeyAlgorithm.ECDSA_P256_SHA256:
      return (
        publicKey.asymmetricKeyDetails?.namedCurve === "prime256v1" &&
        verify("sha256", message, { key: publicKey, dsaEncoding: "ieee-p1363" }, signature)
      );
    default:
      return false;
  }
}

function signed(v: Signature): { lines: string[]; signature: Uint8Array } {
  switch (v.purpose) {
    case "claim": {
      const r = read(proto.ClaimEnrollmentRequestSchema, v.request);
      return {
        lines: [
          "workfort.sentinel.v1.claim",
          sha256(r.enrollmentCode),
          sha256(r.deviceKey!.spkiDer),
          enumName(proto.KeyProtectionSchema, r.keyProtection),
        ],
        signature: r.proofSignature,
      };
    }
    case "confirm": {
      const r = read(proto.ConfirmEnrollmentRequestSchema, v.request);
      const b = r.binding!;
      return {
        lines: [
          "workfort.sentinel.v1.confirm",
          r.claimId,
          sha256(Buffer.from(v.challenge, "base64")),
          b.fortId,
          b.deviceId,
          String(b.enrollmentGeneration),
          b.deviceKeyThumbprint,
          enumName(proto.EnrollmentScopeSchema, b.scope),
        ],
        signature: r.challengeSignature,
      };
    }
    case "request": {
      const p = read(proto.DeviceRequestProofSchema, v.proof);
      return {
        lines: [
          "workfort.sentinel.v1.request",
          schemaOf(v.type).typeName,
          p.fortId,
          p.deviceId,
          String(p.enrollmentGeneration),
          sha256(v.body),
          v.credential ? sha256(v.credential) : "",
          p.nonce,
          String(p.issuedAtUnix),
        ],
        signature: p.signature,
      };
    }
  }
}

// RFC 8785 for what a NormalizedAction can have.
function jcs(v: JsonValue): string {
  if (Array.isArray(v)) return `[${v.map(jcs).join(",")}]`;
  if (v === null || typeof v !== "object") return JSON.stringify(v);
  return `{${Object.keys(v)
    .sort()
    .map((k) => `${JSON.stringify(k)}:${jcs(v[k]!)}`)
    .join(",")}}`;
}
const digest = (a: proto.NormalizedAction) => sha256(jcs(proto.toWireJson(proto.NormalizedActionSchema, a)));

const sorted = (names: string[]) => [...new Set(names)].sort();

function normalize(facts: proto.DeviceFacts, { action }: proto.RolloutAction): proto.NormalizedAction | undefined {
  const full = create(proto.NormalizedActionSchema, { action: { case: "fullUpgrade", value: {} } });
  switch (action.case) {
    case "update": {
      const { selection, packageNames, advisoryIds } = action.value;
      const named = packageNames.length + advisoryIds.length > 0;
      if (selection === UpdateSelection.UNSPECIFIED || named !== (selection === UpdateSelection.NAMED)) return undefined;
      if (facts.osFamily === OsFamily.ARCH || facts.osFamily === OsFamily.OMARCHY) return full;
      if (facts.supportsPartialSecurityUpdates === undefined) return undefined;
      if (!facts.supportsPartialSecurityUpdates || selection === UpdateSelection.ALL) return full;
      return create(proto.NormalizedActionSchema, {
        action: {
          case: "targetedUpdate",
          value: { securityOnly: !named, packageNames: sorted(packageNames), advisoryIds: sorted(advisoryIds) },
        },
      });
    }
    case "diagnostic": {
      const { kind, packageNames } = action.value;
      if (kind === DiagnosticKind.UNSPECIFIED) return undefined;
      if (packageNames.length > 0 !== (kind === DiagnosticKind.PACKAGE_VERSIONS)) return undefined;
      return create(proto.NormalizedActionSchema, { action });
    }
    case "managed":
    case "restart":
      return create(proto.NormalizedActionSchema, { action });
    default:
      return undefined;
  }
}

function claim(op: proto.DeviceOperation, r: proto.ClaimActionRequest): string {
  if (
    r.operationId !== op.operationId ||
    r.enrollmentGeneration !== op.enrollmentGeneration ||
    r.normalizedActionSha256 !== op.normalizedActionSha256
  )
    return "operation_conflict";
  switch (op.state) {
    case State.QUEUED:
      return "granted";
    case State.CLAIMED:
    case State.RUNNING:
    case State.WAITING_FOR_RESTART:
    case State.VERIFYING:
    case State.UNCERTAIN:
      return "already_claimed";
    default:
      return "operation_not_startable";
  }
}

function targets(t: proto.RolloutTarget, d: proto.Device): boolean {
  if (t.groupIds.length + t.classIds.length + t.deviceIds.length === 0) return false;
  return (
    (t.groupIds.length === 0 || t.groupIds.some((id) => d.groupIds.includes(id))) &&
    (t.classIds.length === 0 || (d.classId !== undefined && t.classIds.includes(d.classId))) &&
    (t.deviceIds.length === 0 || t.deviceIds.includes(d.deviceId))
  );
}

function policyValid(p: proto.RestartPolicy): boolean {
  const { mode, maintenanceWindow: w } = p;
  const urgent = mode === RestartMode.URGENT;
  if (mode === RestartMode.UNSPECIFIED || (p.reason === "" && mode !== RestartMode.NO_RESTART)) return false;
  if (p.deferWindowSeconds !== undefined && (mode !== RestartMode.DEFERRABLE || p.deferWindowSeconds < 1)) return false;
  if (p.noticeSeconds !== undefined && (!urgent || p.noticeSeconds < 1)) return false;
  if (p.urgentNoDeferral && !urgent) return false;
  if (!w) return mode !== RestartMode.WINDOW;
  if (mode !== RestartMode.WINDOW || w.startMinute === undefined || w.endMinute === undefined) return false;
  return w.startMinute !== w.endMinute && [w.startMinute, w.endMinute].every((m) => m >= 0 && m <= 1439);
}

function decisionValid(n: proto.RestartNotice, d: proto.RestartDecision): boolean {
  if (d.noticeId !== n.noticeId) return false;
  if (d.choice === RestartChoice.RESTART_NOW) return d.deferUntil === undefined;
  if (d.choice !== RestartChoice.DEFER || !d.deferUntil || !n.deferUntil || n.urgentNoDeferral) return false;
  const until = timestampDate(d.deferUntil);
  return until > timestampDate(n.scheduledAt!) && until <= timestampDate(n.deferUntil);
}

// Done means verified, and after a restart that it needed.
function resultValid(r: proto.ReportResultRequest): boolean {
  if ((r.state === State.FAILED) !== (r.failureReason !== proto.FailureReason.UNSPECIFIED)) return false;
  if (r.rebootRequired && r.preBootId === "") return false;
  if (r.state === State.SUCCEEDED)
    return (
      r.verification?.outcome === proto.OperationVerificationOutcome.PASSED &&
      (!r.rebootRequired || (r.postBootId !== "" && r.postBootId !== r.preBootId))
    );
  return [State.RUNNING, State.WAITING_FOR_RESTART, State.VERIFYING, State.FAILED, State.UNCERTAIN].includes(r.state);
}

// Never looks at what the device reported.
function satisfied(d: proto.Device, current: proto.EnrollmentBinding, now: Date): string[] {
  const p = d.verifiedPosture;
  if (!p?.binding || !equals(proto.EnrollmentBindingSchema, p.binding, current)) return [];
  if (!p.expiresAt || now >= timestampDate(p.expiresAt)) return [];
  return p.checks
    .filter((c) => c.result === PostureCheckResult.SATISFIED)
    .map((c) => `POSTURE_CHECK_${PostureCheck[c.check]}`);
}

function pinsAfter(classes: string[], now: string[], r?: proto.SetDeviceClassPinsRequest): proto.DeviceClassPins | undefined {
  if (!r || r.resetToDefault) {
    if (r?.classIds.length) return undefined;
    return create(proto.DeviceClassPinsSchema, { classIds: now.slice(0, 3) });
  }
  const { classIds } = r;
  if (new Set(classIds).size !== classIds.length || classIds.some((id) => !classes.includes(id))) return undefined;
  return create(proto.DeviceClassPinsSchema, { customized: true, classIds: now.filter((id) => classIds.includes(id)) });
}

function reportValid(r: proto.ReportConnectedClientRequest): boolean {
  if (r.latestKnownVersion !== undefined && (r.latestKnownVersion === "" || !r.versionCheckedAt)) return false;
  if ([...r.clientName].length > 200 || /\p{Cc}/u.test(r.clientName)) return false;
  const b = r.enrollmentBinding;
  return b === undefined || (/^[A-Za-z0-9_-]{22,64}$/.test(b) && b !== r.clientId);
}

const currencyOrder = [UpdateCurrency.UPDATE_AVAILABLE, UpdateCurrency.UNSPECIFIED, UpdateCurrency.UP_TO_DATE];
const compareText = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

// All versions in the vectors can be compared.
const compareVersions = (a: string, b: string) => a.localeCompare(b, "en", { numeric: true });

function listClients(v: Vectors["client_lists"][number]): { clients: string[]; summary: proto.ConnectedClientSummary } {
  const bindings = new Set(
    v.devices
      .filter((d) => !["DEVICE_STATE_RELEASE_PENDING", "DEVICE_STATE_RELEASED"].includes(d.state))
      .filter((d) => d.facts_generation === d.enrollment_generation)
      .flatMap((d) => read(proto.DeviceFactsSchema, d.facts).enrollmentBindings),
  );
  const list = vectors.connected_clients
    .map((c) => ({ user: c.user_id, r: read(proto.ReportConnectedClientRequestSchema, c.report) }))
    .filter((c) => (v.reads_all || c.user === "usr_1") && (v.user_id === undefined || c.user === v.user_id))
    .filter(({ r }) => r.clientPlatform === "android" || !r.enrollmentBinding || !bindings.has(r.enrollmentBinding))
    .sort(
      (a, b) =>
        currencyOrder.indexOf(a.r.versionCurrency) - currencyOrder.indexOf(b.r.versionCurrency) ||
        compareText(a.user, b.user) ||
        compareText(a.r.clientId, b.r.clientId),
    );
  const count = (is: (r: proto.ReportConnectedClientRequest) => boolean) => list.filter(({ r }) => is(r)).length;
  const versions = list.flatMap(({ r }) => r.latestKnownVersion ?? []).sort(compareVersions);
  return {
    clients: list.map((c) => `${c.user}/${c.r.clientId}`),
    summary: create(proto.ConnectedClientSummarySchema, {
      phones: count((r) => r.clientPlatform === "android"),
      computers: count((r) => r.clientPlatform !== "android"),
      updatesAvailable: count((r) => r.versionCurrency === UpdateCurrency.UPDATE_AVAILABLE),
      unknown: count((r) => r.versionCurrency === UpdateCurrency.UNSPECIFIED),
      newestKnownVersion: versions.at(-1),
    }),
  };
}

describe("workfort.sentinel.v1", () => {
  it.each(vectors.messages)("keeps $id", ({ type, body }) => {
    const schema = schemaOf(type);
    const m = read(schema, body);
    expect(equals(schema, fromBinary(schema, toBinary(schema, m)), m)).toBe(true);
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it("has no fields that don't belong there", () => {
    for (const [type, names] of Object.entries(vectors.absent_fields)) {
      const fields = schemaOf(type).fields.map((f) => f.name);
      expect(fields.filter((f) => names.includes(f)), type).toEqual([]);
    }
  });

  it("exports every message and enum", () => {
    const exported = new Set<unknown>(Object.values(proto));
    for (const f of files) for (const d of [...f.messages, ...f.enums]) expect(exported.has(d), d.typeName).toBe(true);
    expect(proto.SentinelBeginEnrollmentRequestSchema.typeName).toBe("workfort.sentinel.v1.BeginEnrollmentRequest");
    expect(proto.BeginEnrollmentRequestSchema.typeName).toBe("workfort.pushrelay.v1.BeginEnrollmentRequest");
  });

  it.each(vectors.signatures)("signature $id", (v) => {
    const { lines, signature } = signed(v);
    if (v.valid) expect(lines).toEqual(v.lines);
    expect(verifies(read(proto.DevicePublicKeySchema, v.key), lines, signature)).toBe(v.valid);
  });

  it.each(vectors.actions)("action $id", (v) => {
    const { os_family, supports_partial_security_updates: partial } = v;
    const facts = fromJson(proto.DeviceFactsSchema, {
      os_family,
      ...(partial === undefined ? {} : { supports_partial_security_updates: partial }),
    });
    const got = normalize(facts, read(proto.RolloutActionSchema, v.action));
    expect(got && proto.toWireJson(proto.NormalizedActionSchema, got)).toEqual(v.normalized);
    expect(got && digest(got)).toBe(v.sha256);
  });

  it.each(vectors.claims)("claim $id", (v) => {
    const op = read(proto.DeviceOperationSchema, vectors.claim_operation);
    expect(digest(op.normalizedAction!)).toBe(op.normalizedActionSha256);
    op.state = proto.DeviceOperationStateSchema.values.find((s) => s.name === v.operation_state)!.number;
    expect(claim(op, read(proto.ClaimActionRequestSchema, v.request))).toBe(v.result);
  });

  it.each(vectors.targets)("target $id", (v) => {
    const target = read(proto.RolloutTargetSchema, v.target);
    const devices = vectors.target_devices.map((d) => read(proto.DeviceSchema, d));
    expect(devices.filter((d) => targets(target, d)).map((d) => d.deviceId)).toEqual(v.matches);
  });

  it.each(vectors.restart_policies)("restart policy $id", (v) => {
    expect(policyValid(read(proto.RestartPolicySchema, v.body))).toBe(v.valid);
  });

  it.each(vectors.restart_decisions)("restart decision $id", (v) => {
    const notice = read(proto.RestartNoticeSchema, v.notice);
    expect(decisionValid(notice, read(proto.RestartDecisionSchema, v.decision))).toBe(v.valid);
  });

  it.each(vectors.postures)("posture $id", (v) => {
    const device = read(proto.DeviceSchema, v.device);
    expect(satisfied(device, read(proto.EnrollmentBindingSchema, v.binding), new Date(v.now))).toEqual(v.satisfied);
  });

  it.each(vectors.results)("result $id", (v) => {
    expect(resultValid(read(proto.ReportResultRequestSchema, v.body))).toBe(v.valid);
  });

  it("never takes an app that says nothing as up to date", () => {
    const enrolled = read(proto.ScopeClientInfoSchema, { scope_client_version: "0.81.0" });
    expect(enrolled.scopeVersionCurrency).toBe(UpdateCurrency.UNSPECIFIED);
    expect(enrolled.scopeInstallChannel).toBeUndefined();
    const connected = read(proto.ReportConnectedClientRequestSchema, { client_version: "0.81.0" });
    expect(connected.versionCurrency).toBe(UpdateCurrency.UNSPECIFIED);
    expect(connected.installChannel).toBeUndefined();
    expect(connected.versionCheckedAt).toBeUndefined();
  });

  it("never takes a device that doesn't say who is signed in as one with nobody there", () => {
    expect(LocalSignInState).toMatchObject({ UNSPECIFIED: 0, SIGNED_IN: 1, NOBODY: 2, UNKNOWN: 3 });
    const facts = read(proto.DeviceFactsSchema, { hostname: "web-1" });
    expect(facts.localSignInState).toBe(LocalSignInState.UNSPECIFIED);
    expect(read(proto.DeviceSchema, { device_id: "dev_1" }).localSignInState).toBe(LocalSignInState.UNSPECIFIED);
  });

  it.each([
    proto.PauseRolloutRequestSchema,
    proto.ResumeRolloutRequestSchema,
    proto.RetryFailedOperationsRequestSchema,
  ])("$typeName without a class is about the whole rollout", (schema) => {
    expect(read(schema, { rollout_id: "rol_1" }).classId).toBeUndefined();
    expect(read(schema, { rollout_id: "rol_1", class_id: "dcl_server" }).classId).toBe("dcl_server");
  });

  it("adds only the user and the time to the report of a connected client", () => {
    const reported = proto.ReportConnectedClientRequestSchema.fields.map((f) => f.name);
    const client = proto.ConnectedClientSchema.fields.map((f) => f.name);
    expect(client.filter((f) => !reported.includes(f))).toEqual(["user_id", "last_seen_at"]);
    expect(reported.filter((f) => !client.includes(f))).toEqual(["enrollment_binding"]);
  });

  it("has an enrollment binding only in the two requests, and marks it debug_redact", () => {
    const fields = files.flatMap((f) => f.messages).flatMap((m) => m.fields);
    const bindings = fields.filter((f) => f.name.includes("enrollment_binding"));
    expect(bindings.map((f) => `${f.parent.name}.${f.name}`).sort()).toEqual([
      "DeviceFacts.enrollment_bindings",
      "ReportConnectedClientRequest.enrollment_binding",
    ]);
    for (const f of bindings) expect(f.proto.options?.debugRedact, f.name).toBe(true);
    // The facts are only ever sent to Sentinel.
    const holders = fields.filter((f) => f.message === proto.DeviceFactsSchema);
    expect(holders.map((f) => f.parent.name)).toEqual(["CheckInRequest"]);
  });

  it.each(vectors.client_reports)("client report $id", (v) => {
    expect(reportValid(fromJson(proto.ReportConnectedClientRequestSchema, v.body))).toBe(v.valid);
  });

  it.each(vectors.client_lists)("client list $id", (v) => {
    const got = listClients(v);
    expect(got.clients).toEqual(v.clients);
    expect(got.summary).toEqual(read(proto.ConnectedClientSummarySchema, v.summary));
  });

  it.each(vectors.class_pins)("class pins $id", (v) => {
    const request = v.request === undefined ? undefined : fromJson(proto.SetDeviceClassPinsRequestSchema, v.request);
    const got = pinsAfter(v.classes, v.classes_now ?? v.classes, request);
    expect(got).toEqual(v.pins === undefined ? undefined : read(proto.DeviceClassPinsSchema, v.pins));
  });

  it.each(vectors.rollout_counts)("rollout counts $id", (v) => {
    const c = read(proto.RolloutCountsSchema, v.body);
    const sum =
      c.succeeded + c.failed + c.offline + c.waitingForRestart + c.inProgress + c.queued + c.cancelled + c.uncertain;
    const exposed = v.update ? c.deviceCount - c.succeeded : 0;
    expect(sum === c.deviceCount && c.stillExposed === exposed).toBe(v.valid);
  });
});
