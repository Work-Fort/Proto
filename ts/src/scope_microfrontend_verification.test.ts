import { equals, fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { reflect, type ReflectMessage } from "@bufbuild/protobuf/reflect";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface File {
  path: string;
  content: string;
}
interface Submission {
  id: string;
  revision: number;
  status: string;
  image: string;
  manifest: string;
}
interface Step {
  id: string;
  submission?: Submission;
  report_text: string;
  /** Changes to the bytes of the text. */
  report_insert?: { after: string; hex: string };
  report_size?: number;
  request: JsonObject;
  status: number;
  code?: string;
  record?: JsonValue;
}
interface Vectors {
  file_sets: { id: string; files: File[]; digest: string | null }[];
  requests: { id: string; body: JsonValue }[];
  suites: { id: string; valid: boolean; suite: JsonValue }[];
  base_report: JsonValue;
  reports: {
    id: string;
    valid: boolean;
    outcome: string | null;
    changes: { path: (string | number)[]; value?: JsonValue }[];
  }[];
  report_texts: Record<string, string>;
  ingest: { submissions: Submission[]; steps: Step[] };
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/scope_microfrontend_verification.json", import.meta.url), "utf8"),
) as Vectors;

const digestOf = (b: string | Uint8Array) => `sha256:${createHash("sha256").update(b).digest("hex")}`;
const isDigest = (s: string | undefined) => s !== undefined && /^sha256:[0-9a-f]{64}$/.test(s);
const optionalDigest = (s: string | undefined) => s === undefined || isDigest(s);

/** The form of a path in "Digests". */
const relativePath = (p: string) =>
  !/[\\\p{Cc}]/u.test(p) && p.split("/").every((s) => s !== "" && s !== "." && s !== "..");

/** The digest of a set of files; null if it has none. */
function fileSetDigest(files: File[]): string | null {
  const paths = new Set(files.map((f) => f.path));
  if (files.length === 0 || paths.size !== files.length || !files.every((f) => relativePath(f.path))) return null;
  const sorted = [...files].sort((a, b) => Buffer.compare(Buffer.from(a.path), Buffer.from(b.path)));
  return digestOf(sorted.map((f) => `${digestOf(f.content).slice(7)}  ${f.path}\n`).join(""));
}

/** Whether every enum value in the message, at any level, is defined. */
function knownEnums(m: ReflectMessage): boolean {
  return m.fields.every((f) => {
    if (!m.isSet(f)) return true;
    if (f.fieldKind === "enum") return f.enum.value[m.get(f)] !== undefined;
    if (f.fieldKind === "message") return knownEnums(m.get(f));
    if (f.fieldKind === "list" && f.listKind === "message") {
      return [...m.get(f)].every((v) => knownEnums(v as ReflectMessage));
    }
    return true;
  });
}

const reportSchema = proto.MicrofrontendVerificationReportSchema;

/** Reads a report as strictly as "Format of a report" demands. */
function parseReport(json: JsonValue): proto.MicrofrontendVerificationReport | undefined {
  try {
    const report = fromJson(reportSchema, json);
    return knownEnums(reflect(reportSchema, report)) ? report : undefined;
  } catch {
    return undefined;
  }
}

/** Reads the bytes of a report. Wrong UTF-8 and a byte order mark are errors, never replaced or skipped. */
function parseReportBytes(bytes: Uint8Array): proto.MicrofrontendVerificationReport | undefined {
  try {
    return parseReport(JSON.parse(new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes)) as JsonValue);
  } catch {
    return undefined;
  }
}

const suiteChecks = [
  "mount",
  "unmount",
  "navigate_away_and_back",
  "deep_link",
  "keyboard_focus",
  "live_theme_switch",
  "console_errors",
  "network_errors",
  "horizontal_overflow",
  "overlay_stacking",
  "shared_packages",
];

function validSubject(s: proto.MicrofrontendSubject | undefined): boolean {
  if (!s) return false;
  const { artifact } = s;
  const artifactOk =
    artifact.case === "image"
      ? artifact.value.platform !== "" &&
        isDigest(artifact.value.platformManifestDigest) &&
        optionalDigest(artifact.value.indexDigest)
      : artifact.case === "bundleDigest" && isDigest(artifact.value);
  return artifactOk && isDigest(s.manifestDigest) && optionalDigest(s.journeysDigest) && optionalDigest(s.fixturesDigest);
}

const validVerifier = (v: proto.MicrofrontendVerifier | undefined) =>
  v !== undefined &&
  v.shellVersion !== "" &&
  isDigest(v.shellDigest) &&
  v.shellChannel !== proto.ShellChannel.UNSPECIFIED &&
  v.suiteVersion !== "" &&
  isDigest(v.suiteDigest) &&
  optionalDigest(v.verifierImageDigest);

const validRun = (r: { run?: proto.MicrofrontendVerificationRun; target?: proto.MicrofrontendVerificationTarget }) =>
  Boolean(r.run?.runId && r.run.attemptId) && (!r.target || Boolean(r.target.kind && r.target.id && r.target.revision));

const nanos = (t: { seconds: bigint; nanos: number } | undefined) =>
  t === undefined ? undefined : t.seconds * 1_000_000_000n + BigInt(t.nanos);
const unique = (ids: string[]) => ids.every((id) => id !== "") && new Set(ids).size === ids.length;

/** The check and the sorted kinds of evidence of each case, sorted by ID; undefined if incomplete or not unique. */
function mandatoryById(cases: proto.MandatoryVerificationCase[]): string | undefined {
  const ok =
    unique(cases.map((m) => m.caseId)) &&
    cases.every((m) => m.check !== "" && m.evidenceKinds.length > 0 && unique(m.evidenceKinds));
  const lines = cases.map((m) => JSON.stringify([m.caseId, m.check, ...[...m.evidenceKinds].sort()]));
  return ok ? lines.sort().join("\n") : undefined;
}

const validSuite = (s: proto.MicrofrontendVerificationSuite) =>
  s.schemaVersion === 1 &&
  s.suiteVersion !== "" &&
  isDigest(s.suiteDigest) &&
  mandatoryById(s.mandatoryCases) !== undefined &&
  suiteChecks.every((check) => s.mandatoryCases.some((m) => m.check === check)) &&
  unique(s.sharedPackages) &&
  ["@voidable/ui", "@voidable/theme"].every((name) => s.sharedPackages.includes(name));

/** The suites that the receivers here trust, by digest. */
const trustedSuites = new Map(
  vectors.suites
    .filter((v) => v.valid)
    .map(({ suite }) => fromJson(proto.MicrofrontendVerificationSuiteSchema, suite))
    .map((s) => [s.suiteDigest, s]),
);

/**
 * The outcome that follows from a report ("Outcome"); undefined if the report
 * breaks a rule of "Validity" other than the last.
 */
function reportOutcome(r: proto.MicrofrontendVerificationReport | undefined): proto.VerificationOutcome | undefined {
  if (r?.schemaVersion !== 1 || !validRun(r) || !validSubject(r.subject) || !validVerifier(r.verifier)) return undefined;
  const started = nanos(r.environment?.startedAt);
  const finished = nanos(r.environment?.finishedAt);
  if (!r.environment?.browserName || !r.environment.browserVersion) return undefined;
  if (started === undefined || finished === undefined || finished < started) return undefined;

  const suite = trustedSuites.get(r.verifier?.suiteDigest ?? "");
  if (!suite || mandatoryById(r.mandatoryCases) !== mandatoryById(suite.mandatoryCases)) return undefined;

  const cases = new Map(r.cases.map((c) => [c.id, c]));
  const evidence = new Set(r.evidence.map((e) => e.id));
  const refersToCase = (id: string | undefined) => id === undefined || cases.has(id);
  const failures = r.findings.filter((f) => f.kind === proto.VerificationFindingKind.REPEATABLE_FAILURE);
  const failed = r.cases.filter((c) => c.status === proto.VerificationCaseStatus.FAILED);
  const gaps = (check: string) => r.missingCoverage.filter((m) => m.check === check);
  const isJourney = (c: proto.VerificationCase) => c.origin === proto.VerificationCaseOrigin.JOURNEY;

  const valid =
    unique(r.cases.map((c) => c.id)) &&
    r.cases.every((c) => c.check !== "" && c.origin !== 0 && c.status !== 0) &&
    r.missingCoverage.every((m) => m.check !== "" && m.reason !== 0 && !cases.has(m.caseId ?? "")) &&
    (r.cases.some((c) => c.check === "source" && !isJourney(c)) || gaps("source").length > 0) &&
    (r.cases.some(isJourney) || gaps("journeys").length > 0) &&
    (r.subject?.journeysDigest !== undefined || !r.cases.some(isJourney)) &&
    gaps("journeys").every(
      (m) => (m.reason === proto.MissingCoverageReason.NOT_DECLARED) === (r.subject?.journeysDigest === undefined),
    ) &&
    unique(r.evidence.map((e) => e.id)) &&
    r.evidence.every(
      ({ kind, caseId, object: o }) =>
        kind !== "" &&
        refersToCase(caseId) &&
        o !== undefined &&
        o.store !== "" &&
        relativePath(o.key) &&
        isDigest(o.digest) &&
        o.sizeBytes > 0n &&
        o.mediaType !== "",
    ) &&
    r.findings.every(
      (f) =>
        f.kind !== 0 &&
        f.code !== "" &&
        f.message !== "" &&
        refersToCase(f.caseId) &&
        f.evidenceIds.every((id) => evidence.has(id)),
    ) &&
    failures.every((f) => f.caseId !== undefined && f.tries >= 2 && f.seen === f.tries) &&
    r.cases.every((c) => failed.includes(c) === failures.some((f) => f.caseId === c.id)) &&
    suite.mandatoryCases.every((m) => {
      const c = cases.get(m.caseId);
      return c
        ? c.check === m.check && c.origin === proto.VerificationCaseOrigin.SUITE
        : r.missingCoverage.some((x) => x.caseId === m.caseId);
    }) &&
    unique(r.sharedPackages.map((p) => p.name)) &&
    r.sharedPackages.every(
      (p) =>
        p.loaded.every((l) => l.version !== "") &&
        (p.loaded.length <= 1 || failed.some((c) => c.check === "shared_packages")),
    );
  if (!valid) return undefined;

  if (failed.length > 0) return proto.VerificationOutcome.FAILED;
  const widths = suite.mandatoryCases.map((m) => cases.get(m.caseId)?.viewportWidth);
  const complete =
    r.cases.every((c) => c.status === proto.VerificationCaseStatus.PASSED) &&
    suite.sharedPackages.every((name) => r.sharedPackages.some((p) => p.name === name)) &&
    suite.mandatoryCases.every(
      (m) =>
        cases.has(m.caseId) &&
        m.evidenceKinds.every((k) => r.evidence.some((e) => e.caseId === m.caseId && e.kind === k)),
    ) &&
    widths.includes(390) &&
    widths.includes(1440) &&
    r.missingCoverage.every(
      (m) =>
        (m.check === "source" && m.reason === proto.MissingCoverageReason.SOURCE_UNAVAILABLE) ||
        (m.check === "journeys" && m.reason === proto.MissingCoverageReason.NOT_DECLARED),
    );
  return complete ? proto.VerificationOutcome.PASSED : proto.VerificationOutcome.INCONCLUSIVE;
}

function validReport(r: proto.MicrofrontendVerificationReport | undefined): boolean {
  const outcome = reportOutcome(r);
  return outcome !== undefined && outcome === r?.outcome;
}

/** The base report with changes applied. */
function changed(changes: Vectors["reports"][number]["changes"]): JsonValue {
  const doc = structuredClone(vectors.base_report);
  for (const { path, value } of changes) {
    const last = path[path.length - 1] as string;
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const parent = path.slice(0, -1).reduce<any>((v, key) => v[key], doc);
    if (value !== undefined) parent[last] = value;
    else if (Array.isArray(parent)) parent.splice(Number(last), 1);
    else delete parent[last];
  }
  return doc;
}

const maxReportBytes = 1024 * 1024;
const maxEnvelopeBytes = 4 * 1024 * 1024;

/** The bytes that a step hands in. */
function reportBytes(step: Step): Buffer {
  const text = vectors.report_texts[step.report_text];
  if (text === undefined) throw new Error(`${step.id}: no report ${step.report_text}`);
  let bytes = Buffer.from(text);
  if (step.report_insert) {
    const after = Buffer.from(step.report_insert.after);
    const at = bytes.indexOf(after);
    if (at < 0 || bytes.lastIndexOf(after) !== at) throw new Error(`${step.id}: bad report_insert`);
    const end = at + after.length;
    bytes = Buffer.concat([bytes.subarray(0, end), Buffer.from(step.report_insert.hex, "hex"), bytes.subarray(end)]);
  }
  if (step.report_size) bytes = Buffer.concat([bytes, Buffer.alloc(step.report_size - bytes.length, " ")]);
  return bytes;
}

/** The request with its bound evidence in the order of the IDs, which is how retries are compared. */
const byEvidenceId = (q: proto.IngestVerificationRequest): proto.IngestVerificationRequest => ({
  ...q,
  boundEvidence: [...q.boundEvidence].sort((a, b) => Buffer.compare(Buffer.from(a.evidenceId), Buffer.from(b.evidenceId))),
});

/** Whether the entry is exactly what the report has for the evidence. */
const binds = (b: proto.BoundVerificationEvidence, e: proto.VerificationEvidence) =>
  b.evidenceId === e.id &&
  b.store === e.object?.store &&
  b.key === e.object.key &&
  b.digest === e.object.digest &&
  b.sizeBytes === e.object.sizeBytes &&
  b.mediaType === e.object.mediaType;

/** Whether there is exactly one entry for each piece of evidence, and nothing else. */
function bindsAll(bound: proto.BoundVerificationEvidence[], evidence: proto.VerificationEvidence[]): boolean {
  const byId = new Map(bound.map((b) => [b.evidenceId, b]));
  return (
    byId.size === bound.length &&
    bound.length === evidence.length &&
    evidence.every((e) => {
      const b = byId.get(e.id);
      return b !== undefined && binds(b, e);
    })
  );
}

/** Armory's side of verification.proto, without the credential. */
class Ingest {
  readonly submissions: Map<string, Submission>;
  readonly stored = new Map<string, { request: proto.IngestVerificationRequest; record: JsonObject }>();

  constructor(submissions: Submission[]) {
    this.submissions = new Map(submissions.map((s) => [s.id, s]));
  }

  /** The answer to an HTTP body. */
  receive(body: Buffer): { status: number; code?: string } {
    if (body.length > maxEnvelopeBytes) return { status: 413, code: "too_large" };
    const q = fromJson(proto.IngestVerificationRequestSchema, JSON.parse(body.toString()) as JsonValue);
    const { status, code } = this.post(q);
    return { status, code };
  }

  /** The object that a link to the evidence is signed for, for somebody who may read the record. */
  link(runId: string, attemptId: string, evidenceId: string): { status: number; code?: string; object?: JsonValue } {
    const request = this.stored.get(JSON.stringify([runId, attemptId]))?.request;
    const e = request && parseReportBytes(request.report)?.evidence.find((other) => other.id === evidenceId);
    if (!request || !e?.object) return { status: 404, code: "not_found" };
    if (!request.boundEvidence.some((b) => binds(b, e))) return { status: 409, code: "evidence_unavailable" };
    return { status: 200, object: proto.toWireJson(proto.VerificationStorageObjectSchema, e.object) as JsonValue };
  }

  post(q: proto.IngestVerificationRequest): { status: number; code?: string; record?: JsonObject } {
    const complete = q.submissionId && q.expectedRevision && q.runId && q.attemptId && q.reportType && q.report.length;
    if (!complete || q.report.length > maxReportBytes || q.reportDigest !== digestOf(q.report)) {
      return { status: 422, code: "invalid_request" };
    }
    const key = JSON.stringify([q.runId, q.attemptId]);
    const first = this.stored.get(key);
    if (first) {
      return equals(proto.IngestVerificationRequestSchema, byEvidenceId(first.request), byEvidenceId(q))
        ? { status: 200, record: first.record }
        : { status: 409, code: "conflicting_retry" };
    }
    if (q.reportType !== reportSchema.typeName) return { status: 422, code: "unsupported_report" };
    const r = parseReportBytes(q.report);
    if (!r || !validReport(r)) return { status: 422, code: "invalid_report" };
    if (
      r.run?.runId !== q.runId ||
      r.run.attemptId !== q.attemptId ||
      r.target?.kind !== "armory.submission" ||
      r.target.id !== q.submissionId ||
      r.target.revision !== q.expectedRevision
    ) {
      return { status: 422, code: "binding_mismatch" };
    }
    if (q.boundEvidence.length > 0 && !bindsAll(q.boundEvidence, r.evidence)) {
      return { status: 422, code: "evidence_mismatch" };
    }
    const s = this.submissions.get(q.submissionId);
    if (!s) return { status: 404 };
    if (s.revision !== q.expectedRevision) return { status: 409, code: "stale_revision" };
    if (s.status !== "pending" && s.status !== "approved") return { status: 409, code: "submission_closed" };
    const artifact = r.subject?.artifact;
    const tested =
      artifact?.case === "image" ? (artifact.value.indexDigest ?? artifact.value.platformManifestDigest) : undefined;
    if (tested === undefined || s.image.split("@")[1] !== tested || digestOf(s.manifest) !== r.subject?.manifestDigest) {
      return { status: 422, code: "subject_mismatch" };
    }
    const record = {
      submission_id: q.submissionId,
      revision: q.expectedRevision,
      run_id: q.runId,
      attempt_id: q.attemptId,
      report_type: q.reportType,
      report_digest: q.reportDigest,
      outcome: (proto.VerificationOutcome[r.outcome] as string).toLowerCase(),
      shell_channel: (proto.ShellChannel[r.verifier?.shellChannel ?? 0] as string).toLowerCase(),
    };
    this.stored.set(key, { request: q, record });
    return { status: 201, record };
  }
}

interface BoundVectors {
  limits: { report: number; envelope: number };
  report_texts: Record<string, string>;
  submissions: Submission[];
  steps: BoundStep[];
}
interface BoundStep {
  id: string;
  submission?: Submission;
  link?: { run_id: string; attempt_id: string; evidence_id: string };
  object?: JsonValue;
  report_text: string;
  report_attempt?: string;
  repeat?: { count: number; after: string; report: string; bound_evidence: JsonObject };
  report_size?: number;
  min_body_size?: number;
  body_size?: number;
  request: JsonObject & { attempt_id: string; bound_evidence?: JsonObject[] };
  status: number;
  code?: string;
}

const boundVectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_verification_bound_evidence_v1.json", import.meta.url), "utf8"),
) as BoundVectors;

const padded = (b: Buffer, size: number | undefined) =>
  size === undefined ? b : Buffer.concat([b, Buffer.alloc(size - b.length, " ")]);

/** The HTTP body of a step. */
function boundBody(step: BoundStep): Buffer {
  let text = boundVectors.report_texts[step.report_text];
  if (text === undefined) throw new Error(`${step.id}: no report ${step.report_text}`);
  text = text.replaceAll("{attempt_id}", step.report_attempt ?? step.request.attempt_id);
  const request: JsonObject = { ...step.request };
  if (step.repeat) {
    const { count, after, report, bound_evidence } = step.repeat;
    const parts = text.split(after);
    if (parts.length !== 2) throw new Error(`${step.id}: bad repeat`);
    const numbers = Array.from({ length: count }, (_, n) => String(n));
    text = parts[0] + after + numbers.map((n) => report.replaceAll("{n}", n)).join("") + parts[1];
    const item = JSON.stringify(bound_evidence);
    request.bound_evidence = [
      ...(step.request.bound_evidence ?? []),
      ...numbers.map((n) => JSON.parse(item.replaceAll("{n}", n)) as JsonObject),
    ];
  }
  request.report = padded(Buffer.from(text), step.report_size).toString("base64");
  const body = Buffer.from(JSON.stringify(request));
  if (body.length < (step.min_body_size ?? 0)) throw new Error(`${step.id}: the body has only ${body.length} bytes`);
  return padded(body, step.body_size);
}

describe("bound evidence vectors", () => {
  it("has the limits of the contract", () => {
    expect(boundVectors.limits).toEqual({ report: maxReportBytes, envelope: maxEnvelopeBytes });
  });

  it("ingest and links", () => {
    const armory = new Ingest(boundVectors.submissions);
    let created = 0;
    for (const step of boundVectors.steps) {
      if (step.submission) {
        armory.submissions.set(step.submission.id, step.submission);
        continue;
      }
      const { link } = step;
      const answer: { status: number; code?: string; object?: JsonValue } = link
        ? armory.link(link.run_id, link.attempt_id, link.evidence_id)
        : armory.receive(boundBody(step));
      expect({ step: step.id, status: answer.status, code: answer.code, object: answer.object }).toEqual({
        step: step.id,
        status: step.status,
        code: step.code,
        object: step.object,
      });
      if (answer.status === 201) created++;
    }
    expect(created).toBeGreaterThan(0);
    expect(armory.stored.size).toBe(created);
  });

  it("round trip", () => {
    const schema = proto.IngestVerificationRequestSchema;
    const step = boundVectors.steps.find((s) => s.id === "bound");
    if (!step) throw new Error("no step");
    const body = JSON.parse(boundBody(step).toString()) as JsonValue;
    expect(proto.toWireJson(schema, fromBinary(schema, toBinary(schema, fromJson(schema, body))))).toEqual(body);
  });
});

describe("microfrontend verification vectors", () => {
  it.each(vectors.file_sets)("file set $id", ({ files, digest }) => {
    expect(fileSetDigest(files)).toBe(digest);
  });

  it.each(vectors.requests)("request $id", ({ body }) => {
    const schema = proto.MicrofrontendVerificationRequestSchema;
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, msg)).toEqual(body);
    expect(msg.schemaVersion === 1 && validRun(msg) && validSubject(msg.subject) && validVerifier(msg.verifier)).toBe(true);
  });

  it.each(vectors.suites)("suite $id", ({ valid, suite }) => {
    const schema = proto.MicrofrontendVerificationSuiteSchema;
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, suite)));
    expect(proto.toWireJson(schema, msg)).toEqual(suite);
    expect(validSuite(msg)).toBe(valid);
  });

  it.each(vectors.reports)("report $id", ({ valid, outcome, changes }) => {
    const body = changed(changes);
    const report = parseReport(body);
    expect(validReport(report)).toBe(valid);
    const follows = reportOutcome(report);
    expect(follows === undefined ? null : proto.VerificationOutcome[follows]).toBe(outcome);
    if (!valid || !report) return;
    const again = fromBinary(reportSchema, toBinary(reportSchema, report));
    expect(proto.toWireJson(reportSchema, again)).toEqual(body);
  });

  it("ingest", () => {
    const armory = new Ingest(vectors.ingest.submissions);
    let created = 0;
    for (const step of vectors.ingest.steps) {
      if (step.submission) {
        armory.submissions.set(step.submission.id, step.submission);
        continue;
      }
      const body = { ...step.request, report: reportBytes(step).toString("base64") };
      const answer = armory.post(fromJson(proto.IngestVerificationRequestSchema, body));
      expect({ step: step.id, status: answer.status, code: answer.code }).toEqual({
        step: step.id,
        status: step.status,
        code: step.code,
      });
      if (step.record === undefined) {
        expect(answer.record, step.id).toBeUndefined();
        continue;
      }
      if (answer.status === 201) created++;
      const schema = proto.VerificationRecordSchema;
      expect(proto.toWireJson(schema, fromJson(schema, step.record)), step.id).toEqual(step.record);
      // id and created_at are examples.
      expect({ ...(step.record as JsonObject), ...answer.record }, step.id).toEqual(step.record);
    }
    expect(armory.stored.size).toBe(created);
  });
});
