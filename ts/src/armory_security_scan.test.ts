import {
  equals,
  fromBinary,
  fromJson,
  toBinary,
  toJson,
  type DescEnum,
  type DescMessage,
  type JsonObject,
  type JsonValue,
} from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Submission {
  id: string;
  revision: number;
  status: string;
  target_kind: string;
  entry_digest: string;
  image?: string;
  platforms?: string[];
  bundle_digest?: string;
  preview_digests?: string[];
}
interface Waiver {
  entry_digest: string;
  disclosure: string;
}
interface Vectors {
  now: string;
  policies: Record<string, { blocks: string[]; needs: Record<string, string[]> }>;
  base_reports: Record<string, JsonObject>;
  report_cases: {
    id: string;
    base: string;
    changes: { path: (string | number)[]; value?: JsonValue }[];
    valid: boolean;
    status: string | null;
  }[];
  report_texts: Record<string, string>;
  encodings: { id: string; base: string; replace?: string; with?: string; with_hex?: string; prefix_hex?: string }[];
  ingest: {
    submissions: Submission[];
    steps: {
      id: string;
      submission?: Submission;
      report_text: string;
      report_size?: number;
      request: JsonObject;
      status: number;
      code?: string;
      record?: JsonObject;
    }[];
  };
  supersession: {
    id: string;
    input: { submission_id: string; revision: number; entry_digest: string };
    records: JsonObject[];
    current: string | null;
  }[];
  summaries: {
    id: string;
    report_text: string;
    waiver?: Waiver;
    advisory?: { id: string; summary: string };
    security_scan: JsonObject;
  }[];
  catalogs: { id: string; body: JsonObject }[];
}

const read = (name: string): unknown =>
  JSON.parse(readFileSync(new URL(`../../contract-tests/${name}`, import.meta.url), "utf8"));
const vectors = read("armory_security_scan_v1.json") as Vectors;

const digestOf = (b: string | Uint8Array) => `sha256:${createHash("sha256").update(b).digest("hex")}`;
const isDigest = (s: string) => /^sha256:[0-9a-f]{64}$/.test(s);
const semver =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+[0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*)?$/;
const openKey = (s: string) => /^[a-z][a-z0-9_]{0,63}$/.test(s);
const unique = (items: string[]) => new Set(items).size === items.length;
const byBytes = (a: string, b: string) => Buffer.compare(Buffer.from(a), Buffer.from(b));
const nameOf = (desc: DescEnum, value: number) => desc.value[value]?.localName ?? "";

/** A time in the only form of a report; NaN if it has another one. */
const timeOf = (s: string) => {
  const at = Date.parse(s);
  return !Number.isNaN(at) && new Date(at).toISOString().replace(".000Z", "Z") === s ? at : NaN;
};

/** Whether an object in the JSON text has the same key twice, which JSON.parse hides. */
function hasKeyTwice(text: string): boolean {
  const open: Set<string>[] = [];
  const tokens = text.match(/"(?:[^"\\]|\\.)*"|[{}:]/g) ?? [];
  return tokens.some((token, i) => {
    if (token === "{") open.push(new Set());
    else if (token === "}") open.pop();
    else if (token !== ":" && tokens[i + 1] === ":") {
      const key = JSON.parse(token) as string;
      const keys = open[open.length - 1]!;
      if (keys.has(key)) return true;
      keys.add(key);
    }
    return false;
  });
}

/** Whether every enum is a string; ProtoJSON also reads numbers. */
function enumsAreNames(value: JsonValue): boolean {
  if (value === null || typeof value !== "object") return true;
  return Object.entries(value).every(
    ([key, member]) =>
      (!["target_kind", "status", "severity", "reason"].includes(key) || typeof member === "string") &&
      enumsAreNames(member as JsonValue),
  );
}

/** Reads the bytes of a report as strictly as "Format of a report" demands. */
function parseScan(bytes: Uint8Array): proto.SecurityScanReport | undefined {
  try {
    const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
    const json = JSON.parse(text) as JsonValue;
    return hasKeyTwice(text) || !enumsAreNames(json) ? undefined : fromJson(proto.SecurityScanReportSchema, json);
  } catch {
    return undefined;
  }
}

const within = (s: string | undefined, limit: number) => s === undefined || (s !== "" && [...s].length <= limit);

const validFinding = (f: proto.SecurityScanFinding) =>
  /^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/.test(f.code) &&
  openKey(f.category) &&
  f.severity !== 0 &&
  within(f.summary, 500) &&
  within(f.component, 200) &&
  within(f.location, 500) &&
  within(f.remediation, 500) &&
  !/^[a-zA-Z][a-zA-Z0-9+.-]*:\/\/[^?#]*[@?#]/.test(f.location ?? "");

/** Whether the digests fit the kind of target (rule 3). */
function validContent(r: proto.SecurityScanReport): boolean {
  const count = (kind: string) => r.contentDigests.filter((c) => c.kind === kind).length;
  const all = r.contentDigests.length;
  const isContainer = r.targetKind === proto.SecurityScanTargetKind.CONTAINER;
  const kindsFit = {
    [proto.SecurityScanTargetKind.UNSPECIFIED]: false,
    [proto.SecurityScanTargetKind.CONTAINER]: all === count("image_index") && all <= 1,
    [proto.SecurityScanTargetKind.WORKFLOW]: count("bundle") === 1 && all === 1 + count("preview_asset"),
    [proto.SecurityScanTargetKind.REMOTE_MCP]: all === count("server_metadata"),
  }[r.targetKind];
  return (
    kindsFit &&
    r.contentDigests.every((c) => isDigest(c.digest)) &&
    unique(r.contentDigests.map((c) => `${c.kind} ${c.digest}`)) &&
    r.platformDigests.every((p) => p.platform !== "" && isDigest(p.platformManifestDigest)) &&
    unique(r.platformDigests.map((p) => p.platform)) &&
    (isContainer || r.platformDigests.length === 0)
  );
}

const severities = ["critical", "high", "medium", "low", "info"] as const;

/** The status that follows from a report ("Status"); undefined if it breaks another rule. */
function scanStatus(r: proto.SecurityScanReport): string | undefined {
  const policy = vectors.policies[r.policyVersion];
  const [db, at] = [timeOf(r.dbVersion), timeOf(r.scannedAt)];
  const needs = policy?.needs[nameOf(proto.SecurityScanTargetKindSchema, r.targetKind)] ?? [];
  const missing = r.missingCoverage.map((m) => m.check);
  const counts = r.severityCounts;
  const valid =
    policy !== undefined &&
    counts !== undefined &&
    r.schemaVersion === 1 &&
    Boolean(r.submissionId && r.submissionRevision && r.runId && r.attemptId) &&
    isDigest(r.entryDigest) &&
    semver.test(r.scannerVersion) &&
    at >= db &&
    at <= timeOf(vectors.now) + 5 * 60_000 &&
    validContent(r) &&
    r.missingCoverage.every(
      (m) =>
        openKey(m.check) &&
        m.reason !== 0 &&
        (m.platform === undefined || (m.platform !== "" && r.targetKind === proto.SecurityScanTargetKind.CONTAINER)),
    ) &&
    unique(r.missingCoverage.map((m) => `${m.check} ${m.platform ?? ""}`)) &&
    unique(r.completedChecks) &&
    r.completedChecks.every((check) => openKey(check) && !missing.includes(check)) &&
    needs.every((check) => r.completedChecks.includes(check) || missing.includes(check)) &&
    r.findings.every(validFinding) &&
    severities.every((name) => {
      const level = proto.SecurityScanSeverity[name.toUpperCase() as "CRITICAL"];
      const listed = r.findings.filter((f) => f.severity === level).length;
      return name === "critical" || name === "high" ? counts[name] === listed : counts[name] >= listed;
    }) &&
    unique(r.boundEvidence.map((e) => e.evidenceId)) &&
    r.boundEvidence.every(
      (e) => e.evidenceId !== "" && openKey(e.kind) && isDigest(e.digest) && e.sizeBytes > 0n && e.mediaType !== "",
    );
  if (!valid) return undefined;
  const found = severities.filter((name) => counts[name] > 0);
  if (found.some((name) => policy.blocks.includes(name.toUpperCase()))) return "FAILED";
  if (needs.some((check) => missing.includes(check))) return "INCONCLUSIVE";
  return found.length > 0 ? "ADVISORIES" : "PASSED";
}

const statusOf = (r: proto.SecurityScanReport) => nameOf(proto.SecurityScanStatusSchema, r.status);
const validScan = (r: proto.SecurityScanReport | undefined): r is proto.SecurityScanReport =>
  r !== undefined && scanStatus(r) === statusOf(r);

describe("SecurityScanReport", () => {
  it.each(vectors.report_cases)("$id", ({ base, changes, valid, status }) => {
    const doc = structuredClone(vectors.base_reports[base]!);
    for (const { path, value } of changes) {
      const last = path[path.length - 1] as string;
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const parent = path.slice(0, -1).reduce<any>((v, key) => v[key], doc);
      if (value !== undefined) parent[last] = value;
      else if (Array.isArray(parent)) parent.splice(Number(last), 1);
      else delete parent[last];
    }
    const report = parseScan(Buffer.from(JSON.stringify(doc)))!;
    expect(report).toBeDefined();
    expect(scanStatus(report) ?? null).toBe(status);
    expect(validScan(report)).toBe(valid);
  });

  it.each(vectors.encodings)("refuses $id", ({ base, replace, with: text, with_hex, prefix_hex }) => {
    const source = Buffer.from(vectors.report_texts[base]!);
    expect(validScan(parseScan(source))).toBe(true);
    let bytes = source;
    if (replace !== undefined) {
      const at = bytes.indexOf(replace);
      expect(at).toBeGreaterThan(-1);
      expect(bytes.lastIndexOf(replace)).toBe(at);
      bytes = Buffer.concat([
        bytes.subarray(0, at),
        Buffer.from(text ?? ""),
        Buffer.from(with_hex ?? "", "hex"),
        bytes.subarray(at + Buffer.byteLength(replace)),
      ]);
    }
    bytes = Buffer.concat([Buffer.from(prefix_hex ?? "", "hex"), bytes]);
    expect(bytes.equals(source)).toBe(false);
    expect(parseScan(bytes)).toBeUndefined();
  });
});

/** Whether the report is about what the submission has. */
function isOf(r: proto.SecurityScanReport, s: Submission): boolean {
  if (nameOf(proto.SecurityScanTargetKindSchema, r.targetKind) !== s.target_kind) return false;
  if (r.entryDigest !== s.entry_digest) return false;
  const content = (kind: string) => r.contentDigests.filter((c) => c.kind === kind).map((c) => c.digest);
  if (s.target_kind === "REMOTE_MCP") return true;
  if (s.target_kind === "WORKFLOW") {
    return (
      content("bundle")[0] === s.bundle_digest &&
      JSON.stringify(content("preview_asset").sort()) === JSON.stringify([...s.preview_digests!].sort())
    );
  }
  const platforms = s.platforms!;
  const wasRead = (platform: string) => r.platformDigests.some((p) => p.platform === platform);
  const needs = vectors.policies[r.policyVersion]!.needs[s.target_kind]!;
  const pinned = s.image!.split("@")[1];
  const [index] = content("image_index");
  return (
    r.platformDigests.every((p) => platforms.includes(p.platform)) &&
    r.missingCoverage.every((m) => m.platform === undefined || platforms.includes(m.platform)) &&
    platforms.every(
      (platform) =>
        wasRead(platform) ||
        needs.every((check) =>
          r.missingCoverage.some((m) => m.check === check && (m.platform === undefined || m.platform === platform)),
        ),
    ) &&
    pinned !== undefined &&
    (index !== undefined
      ? index === pinned
      : r.platformDigests.length === 0 ||
        (r.platformDigests.length === 1 && r.platformDigests[0]!.platformManifestDigest === pinned))
  );
}

const sorted = (q: proto.IngestSecurityScanRequest): proto.IngestSecurityScanRequest => ({
  ...q,
  boundEvidence: [...q.boundEvidence].sort((a, b) => byBytes(a.evidenceId, b.evidenceId)),
});

describe("POST /api/v1/security-scans", () => {
  it("gives the answers of the steps, in one run", () => {
    const submissions = new Map(vectors.ingest.submissions.map((s) => [s.id, s]));
    const stored = new Map<string, { request: proto.IngestSecurityScanRequest; record: JsonObject }>();
    const post = (q: proto.IngestSecurityScanRequest): { status: number; code?: string; record?: JsonObject } => {
      const complete = q.submissionId && q.expectedRevision && q.runId && q.attemptId && q.reportType && q.report.length;
      if (!complete || q.report.length > 1024 * 1024 || q.reportDigest !== digestOf(q.report)) {
        return { status: 422, code: "invalid_request" };
      }
      const key = JSON.stringify([q.runId, q.attemptId]);
      const first = stored.get(key);
      if (first) {
        return equals(proto.IngestSecurityScanRequestSchema, sorted(first.request), sorted(q))
          ? { status: 200, record: first.record }
          : { status: 409, code: "conflicting_retry" };
      }
      if (q.reportType !== proto.SecurityScanReportSchema.typeName) return { status: 422, code: "unsupported_report" };
      const r = parseScan(q.report);
      if (!validScan(r)) return { status: 422, code: "invalid_report" };
      const bound =
        r.submissionId === q.submissionId &&
        r.submissionRevision === q.expectedRevision &&
        r.runId === q.runId &&
        r.attemptId === q.attemptId;
      if (!bound) return { status: 422, code: "binding_mismatch" };
      const places = new Map(q.boundEvidence.map((b) => [b.evidenceId, b]));
      const bindsAll =
        places.size === q.boundEvidence.length &&
        places.size === r.boundEvidence.length &&
        r.boundEvidence.every((e) => {
          const b = places.get(e.evidenceId);
          return (
            Boolean(b?.store && b.key) &&
            b?.digest === e.digest &&
            b.sizeBytes === e.sizeBytes &&
            b.mediaType === e.mediaType
          );
        });
      if (q.boundEvidence.length > 0 && !bindsAll) return { status: 422, code: "evidence_mismatch" };
      const s = submissions.get(q.submissionId);
      if (!s) return { status: 404 };
      if (s.revision !== q.expectedRevision) return { status: 409, code: "stale_revision" };
      if (s.status !== "pending" && s.status !== "approved") return { status: 409, code: "submission_closed" };
      if (!isOf(r, s)) return { status: 422, code: "subject_mismatch" };
      const record = {
        submission_id: q.submissionId,
        revision: q.expectedRevision,
        entry_digest: r.entryDigest,
        run_id: q.runId,
        attempt_id: q.attemptId,
        report_type: q.reportType,
        report_digest: q.reportDigest,
        status: statusOf(r).toLowerCase(),
        scanner_version: r.scannerVersion,
        policy_version: r.policyVersion,
        db_version: r.dbVersion,
        scanned_at: r.scannedAt,
      };
      stored.set(key, { request: q, record });
      return { status: 201, record };
    };

    for (const step of vectors.ingest.steps) {
      if (step.submission) {
        submissions.set(step.submission.id, step.submission);
        continue;
      }
      let report = Buffer.from(vectors.report_texts[step.report_text]!);
      if (step.report_size) report = Buffer.concat([report, Buffer.alloc(step.report_size - report.length, " ")]);
      const q = fromJson(proto.IngestSecurityScanRequestSchema, { ...step.request, report: report.toString("base64") });
      const { status, code, record } = post(q);
      expect({ step: step.id, status, code }).toEqual({ step: step.id, status: step.status, code: step.code });
      expect(record === undefined, step.id).toBe(step.record === undefined);
      if (step.record) {
        const { id: _id, created_at: _at, ...expected } = step.record;
        expect(record, step.id).toEqual(expected);
        const answer = { security_scan: step.record };
        const message = proto.fromWireJson(proto.IngestSecurityScanResponseSchema, answer);
        expect(proto.toWireJson(proto.IngestSecurityScanResponseSchema, message)).toEqual(answer);
      }
    }
    expect(stored.size).toBe(vectors.ingest.steps.filter((step) => step.status === 201).length);
    expect(stored.size).toBeGreaterThan(0);
  });
});

/** The precedence of SemVer 2.0.0. */
function compareSemver(a: string, b: string): number {
  const [x, y] = [semver.exec(a)!, semver.exec(b)!];
  for (const i of [1, 2, 3]) if (x[i] !== y[i]) return Number(x[i]) - Number(y[i]);
  const [p, q] = [x[4], y[4]];
  if (p === q) return 0;
  if (p === undefined || q === undefined) return p === undefined ? 1 : -1;
  const [ps, qs] = [p.split("."), q.split(".")];
  for (let i = 0; i < Math.min(ps.length, qs.length); i++) {
    const [m, n] = [ps[i]!, qs[i]!];
    if (m === n) continue;
    const [isM, isN] = [/^\d+$/.test(m), /^\d+$/.test(n)];
    if (isM && isN) return Number(m) - Number(n);
    return isM !== isN ? (isM ? -1 : 1) : byBytes(m, n);
  }
  return ps.length - qs.length;
}

const compareScans = (a: proto.SecurityScanRecord, b: proto.SecurityScanRecord) =>
  compareSemver(a.policyVersion, b.policyVersion) ||
  compareSemver(a.scannerVersion, b.scannerVersion) ||
  timeOf(a.dbVersion) - timeOf(b.dbVersion) ||
  timeOf(a.scannedAt) - timeOf(b.scannedAt) ||
  byBytes(a.id, b.id);

describe("which scan is current", () => {
  it.each(vectors.supersession)("$id", ({ input, records, current }) => {
    const counted = records
      .map((record) => fromJson(proto.SecurityScanRecordSchema, record))
      .filter(
        (r) =>
          r.submissionId === input.submission_id &&
          r.revision === input.revision &&
          r.entryDigest === input.entry_digest &&
          vectors.policies[r.policyVersion] !== undefined,
      );
    // The same for any order of arrival.
    for (const order of [counted, [...counted].reverse()]) {
      expect([...order].sort(compareScans).pop()?.id ?? null).toBe(current);
    }
  });
});

/** Reads a body, refusing unknown keys, and writes it as Armory does (catalog.proto). */
function rewrite(schema: DescMessage, body: JsonValue): JsonObject {
  const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  return toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true }) as JsonObject;
}

describe("CatalogSecurityScan", () => {
  it.each(vectors.summaries)("$id", ({ report_text, waiver, advisory, security_scan }) => {
    const r = parseScan(Buffer.from(vectors.report_texts[report_text]!))!;
    expect(validScan(r)).toBe(true);
    const status = statusOf(r).toLowerCase();
    const waived = status === "failed" && waiver?.entry_digest === r.entryDigest;
    const summary = {
      status,
      scanner_version: r.scannerVersion,
      policy_version: r.policyVersion,
      db_version: r.dbVersion,
      scanned_at: r.scannedAt,
      severity_counts: toJson(proto.SecurityScanSeverityCountsSchema, r.severityCounts!, { alwaysEmitImplicit: true }),
      missing_coverage: [...new Set(r.missingCoverage.map((m) => m.check))].sort(byBytes),
      waived,
      ...(waived ? { waiver_disclosure: waiver!.disclosure } : {}),
      installs_paused: r.severityCounts!.critical > 0 && !waived,
      ...(advisory ? { advisory_id: advisory.id, advisory_summary: advisory.summary } : {}),
      // The numbers of the severities go from CRITICAL to INFO, and sort() is stable.
      findings: [...r.findings]
        .sort((a, b) => a.severity - b.severity)
        .slice(0, 50)
        .map((f) => toJson(proto.SecurityScanFindingSchema, f, { useProtoFieldName: true })),
    };
    expect(summary).toEqual(security_scan);
    expect(rewrite(proto.CatalogSecurityScanSchema, security_scan)).toEqual(security_scan);
  });

  it("is in no entry_digest, and changes nothing else in the catalog", () => {
    const appKeys = (read("armory_catalog_entry_v1.json") as { manifest_keys: { app: string[] } }).manifest_keys.app;
    const workflowKeys = (read("armory_workflows_v1.json") as { manifest_keys: { workflow: string[] } }).manifest_keys
      .workflow;
    expect([...appKeys, ...workflowKeys]).not.toContain("security_scan");
    const withoutScans = vectors.catalogs.map(({ id, body }) => {
      expect(rewrite(proto.CatalogSchema, body), id).toEqual(body);
      const entries = [...(body.apps as JsonObject[]), ...(body.workflows as JsonObject[])];
      for (const entry of entries) expect(Object.hasOwn(entry, "security_scan"), id).toBe(id !== "unscanned");
      return entries.map(({ security_scan: _, ...entry }) => entry);
    });
    expect(withoutScans.length).toBeGreaterThan(1);
    for (const entries of withoutScans) expect(entries).toEqual(withoutScans[0]);
  });
});
