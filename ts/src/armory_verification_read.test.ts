import {
  create,
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonObject,
  type JsonValue,
  type MessageShape,
} from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Binding {
  run_id: string;
  attempt_id: string;
}
/** An object that the trusted coordinator bound to an attempt. */
interface EvidenceBinding extends Binding {
  evidence_id: string;
  store: string;
  key: string;
  digest: string;
  size_bytes: string;
  media_type: string;
}
/** A stored result with what Armory takes from its report. */
interface Stored extends Binding {
  id: string;
  submission_id: string;
  submission_revision_id: string;
  revision: number;
  report_type: string;
  report_digest: string;
  report_text?: string;
  outcome: string;
  shell_channel: string;
  shell_version: string;
  shell_digest: string;
  suite_version: string;
  suite_digest: string;
  platform: string;
  platform_manifest_digest: string;
  journeys_digest?: string | null;
  fixtures_digest?: string | null;
  created_at: string;
  missing_coverage: { check: string; detail: string }[];
  findings: string[];
  shared_packages: { name: string; loaded: string[] }[];
}
interface App {
  id: string;
  owner: number;
  status?: string;
  published_revision_id: string;
}
interface Submission {
  id: string;
  app_id: string;
  submitter: number;
  status: string;
  revision: number;
}
interface Request {
  id: string;
  now: string;
  caller: number | null;
  method: string;
  path: string;
  origin?: string;
  body?: string;
  status: number;
  code?: string;
  cache_control: string;
  response?: JsonObject;
}
type Step =
  | Request
  | { id: string; view: string; caller: number; submission_id: string; verifications: string[] }
  | { id: string; transfer: { app_id: string; owner: number } }
  | { id: string; follow: string; now: string; works: boolean };
interface Vectors {
  report_texts: Record<string, string>;
  base_record: Partial<Stored>;
  requests: { id: string; type: string; body: JsonValue }[];
  reads: {
    state: {
      origin: string;
      default_limit: number;
      admins: number[];
      blocked: number[];
      apps: App[];
      submissions: Submission[];
      records: Partial<Stored>[];
      bindings: EvidenceBinding[];
    };
    steps: Step[];
  };
  comparisons: {
    id: string;
    revision: number;
    platforms: string[];
    records: Partial<Stored>[];
    verifications: string[];
    comparisons: { candidate: string; baseline?: string; result: string }[];
    warnings: { code: string; platform: string }[];
    review?: JsonValue;
  }[];
  regressions: { apps: App[]; records: Partial<Stored>[]; queries: { id: string; query: string; response: JsonValue }[] };
  catalog: {
    published_revision_id: string;
    version: number;
    suites: { digest: string; shared_packages: string[] }[];
    semantic_versions: { valid: string[]; invalid: string[] };
    steps: {
      id: string;
      record?: Partial<Stored>;
      retry?: string;
      publish?: { revision_id: string };
      delist?: boolean;
      verification: JsonValue;
      version: number;
    }[];
  };
  manifests: {
    manifest_text: string;
    manifest_digest: string;
    published: JsonObject;
    inputs: { id: string; request: string; app: JsonObject; status: number; code?: string }[];
  };
  scope_catalog: { with: JsonObject; without: JsonObject };
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_verification_read_v1.json", import.meta.url), "utf8"),
) as Vectors;

const digestOf = (b: string | Uint8Array) => `sha256:${createHash("sha256").update(b).digest("hex")}`;
const stored = (records: Partial<Stored>[]) => records.map((r) => ({ ...vectors.base_record, ...r }) as Stored);
const compareText = (a: string, b: string) => Buffer.compare(Buffer.from(a), Buffer.from(b));
const sortText = (items: Iterable<string>) => [...new Set(items)].sort(compareText);

/** "Order" in verification.proto. */
const latestFirst = (a: Stored, b: Stored) =>
  Date.parse(b.created_at) - Date.parse(a.created_at) || compareText(b.id, a.id);

/** The latest record for each platform manifest and channel, in the order of Submission.verifications. */
function latestPerPlatform(records: Stored[]): Stored[] {
  const latest = new Map<string, Stored>();
  for (const r of [...records].sort(latestFirst)) {
    const key = JSON.stringify([r.platform, r.platform_manifest_digest, r.shell_channel]);
    if (!latest.has(key)) latest.set(key, r);
  }
  return [...latest.values()].sort(
    (a, b) =>
      compareText(a.platform, b.platform) ||
      compareText(a.platform_manifest_digest, b.platform_manifest_digest) ||
      compareText(a.shell_channel, b.shell_channel),
  );
}

const record = (r: Stored) =>
  create(proto.VerificationRecordSchema, {
    id: r.id,
    submissionId: r.submission_id,
    revision: r.revision,
    runId: r.run_id,
    attemptId: r.attempt_id,
    reportType: r.report_type,
    reportDigest: r.report_digest,
    outcome: r.outcome,
    shellChannel: r.shell_channel,
    createdAt: r.created_at,
  });

const summary = (r: Stored) =>
  create(proto.VerificationSummarySchema, {
    id: r.id,
    revision: r.revision,
    outcome: r.outcome,
    shellChannel: r.shell_channel,
    shellVersion: r.shell_version,
    shellDigest: r.shell_digest,
    suiteVersion: r.suite_version,
    suiteDigest: r.suite_digest,
    platform: r.platform,
    platformManifestDigest: r.platform_manifest_digest,
    missingCoverageChecks: sortText(r.missing_coverage.map((m) => m.check)),
    repeatableFailureCount: r.findings.filter((kind) => kind === "REPEATABLE_FAILURE").length,
    warningCount: r.findings.filter((kind) => kind === "VERSION_WARNING" || kind === "COMPONENT_DIAGNOSTIC").length,
    createdAt: r.created_at,
  });

const inputs = (r: Stored) =>
  JSON.stringify([
    r.submission_revision_id,
    r.platform,
    r.platform_manifest_digest,
    r.suite_digest,
    r.journeys_digest ?? null,
    r.fixtures_digest ?? null,
  ]);

/** The comparison of a candidate record with its baseline among all records. */
function compare(candidate: Stored, all: Stored[]): proto.VerificationComparison {
  const [baseline] = all
    .filter((r) => r.shell_channel === "stable" && inputs(r) === inputs(candidate))
    .sort(latestFirst);
  let result = "not_compared";
  if (baseline) {
    if (baseline.outcome !== "passed") result = "baseline_not_passed";
    else if (candidate.outcome === "passed") result = "unchanged";
    else result = candidate.outcome === "failed" ? "passed_to_failed" : "passed_to_inconclusive";
  }
  return create(proto.VerificationComparisonSchema, {
    candidate: summary(candidate),
    baseline: baseline && summary(baseline),
    result,
  });
}
const isRegression = (c: proto.VerificationComparison) =>
  c.result === "passed_to_failed" || c.result === "passed_to_inconclusive";

/** An optional positive integer of a query; NaN if it is wrong. */
function positive(q: URLSearchParams, name: string, absent: number): number {
  const value = q.get(name);
  if (value === null) return absent;
  return /^[1-9]\d*$/.test(value) ? Number(value) : NaN;
}
const pageOf = <T>(items: T[], page: number, limit: number) => items.slice((page - 1) * limit, page * limit);

interface Answer {
  status: number;
  code?: string;
  schema?: DescMessage;
  message?: MessageShape<DescMessage>;
}
const ok = <Desc extends DescMessage>(schema: Desc, message: MessageShape<Desc>): Answer => ({ status: 200, schema, message });
const notFound: Answer = { status: 404, code: "not_found" };

/** Armory's side of "Reading results". */
class Reads {
  readonly state = structuredClone(vectors.reads.state);
  readonly records = stored(this.state.records);

  mayRead(caller: number, s: Submission | undefined): s is Submission {
    if (!s) return false;
    const owner = s.status === "approved" ? this.state.apps.find((app) => app.id === s.app_id)?.owner : s.submitter;
    return caller === owner || this.state.admins.includes(caller);
  }

  submission(id: string | undefined) {
    return this.state.submissions.find((s) => s.id === id);
  }

  /** Submission.verifications in a response to the caller, on any route. */
  view(caller: number, id: string): Stored[] {
    const s = this.submission(id);
    if (!this.mayRead(caller, s)) return [];
    return latestPerPlatform(this.records.filter((r) => r.submission_id === id && r.revision === s.revision));
  }

  answer(step: Request): Answer {
    const { pathname, search, searchParams: q } = new URL(step.path, this.state.origin);
    const evidencePath = /^\/api\/v1\/verifications\/([^/]+)\/evidence\/([^/]+)\/url$/.exec(pathname);
    if (step.method !== (evidencePath ? "POST" : "GET")) return { status: 405, code: "method_not_allowed" };
    if (step.method === "POST" && step.origin !== this.state.origin) return { status: 403, code: "origin_mismatch" };
    const { caller } = step;
    if (caller === null) return { status: 401, code: "unauthenticated" };
    if (pathname.startsWith("/api/v1/admin/")) {
      if (!this.state.admins.includes(caller)) return { status: 403, code: "not_admin" };
    } else if (this.state.blocked.includes(caller)) {
      return { status: 403, code: "blocked" };
    }

    const listPath = /^\/api\/v1\/(?:admin\/)?submissions\/([^/]+)\/verifications$/.exec(pathname);
    if (listPath) {
      const revision = positive(q, "revision", 0);
      const page = positive(q, "page", 1);
      const limit = positive(q, "limit", this.state.default_limit);
      const channel = q.get("shell_channel");
      if ([revision, page, limit].some(Number.isNaN) || ![null, "stable", "candidate"].includes(channel)) {
        return { status: 400, code: "invalid_query" };
      }
      if (!this.mayRead(caller, this.submission(listPath[1]))) return notFound;
      const found = this.records
        .filter(
          (r) =>
            r.submission_id === listPath[1] &&
            (revision === 0 || r.revision === revision) &&
            (channel === null || r.shell_channel === channel),
        )
        .sort(latestFirst);
      const items = pageOf(found, page, limit).map(record);
      const schema = proto.ListVerificationsResponseSchema;
      return ok(schema, create(schema, { items, total: found.length, page, limit }));
    }

    if (evidencePath && search !== "") return { status: 400, code: "invalid_query" };
    if (evidencePath && step.body) return { status: 422, code: "invalid_request" };
    const id = (evidencePath ?? /^\/api\/v1\/verifications\/([^/]+)$/.exec(pathname))?.[1];
    const r = this.records.find((other) => other.id === id);
    if (!r || !this.mayRead(caller, this.submission(r.submission_id))) return notFound;
    const report = Buffer.from(vectors.report_texts[r.report_text ?? ""] ?? "");
    if (report.length === 0 || digestOf(report) !== r.report_digest) return { status: 500, code: "report_corrupt" };
    if (!evidencePath) {
      const schema = proto.GetVerificationResponseSchema;
      return ok(schema, create(schema, { verification: record(r), report: new Uint8Array(report) }));
    }
    const { evidence } = fromJson(proto.MicrofrontendVerificationReportSchema, JSON.parse(report.toString()) as JsonValue);
    const found = evidence.find((other) => other.id === evidencePath[2]);
    if (!found) return notFound;
    const e = found.object;
    const bound =
      e !== undefined &&
      this.state.bindings.some(
        (b) =>
          b.run_id === r.run_id &&
          b.attempt_id === r.attempt_id &&
          b.evidence_id === found.id &&
          b.store === e.store &&
          b.key === e.key &&
          b.digest === e.digest &&
          BigInt(b.size_bytes) === e.sizeBytes &&
          b.media_type === e.mediaType,
      );
    if (!bound) return { status: 409, code: "evidence_unavailable" };
    const expiresAt = new Date(Date.parse(step.now) + 5 * 60_000).toISOString().replace(".000Z", "Z");
    const schema = proto.EvidenceDownloadUrlResponseSchema;
    return ok(
      schema,
      create(schema, {
        url: `https://storage.example/${e.store}/${e.key}?expires=${expiresAt}`,
        expiresAt,
        mediaType: e.mediaType,
        sizeBytes: e.sizeBytes,
        digest: e.digest,
      }),
    );
  }
}

/** Reads and writes the message, also as binary, and returns its JSON. */
function wireJson<Desc extends DescMessage>(schema: Desc, message: MessageShape<Desc>): JsonValue {
  return proto.toWireJson(schema, fromBinary(schema, toBinary(schema, message))) as JsonValue;
}

/** SemVer 2.0.0. */
const SEMVER =
  /^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;
const PLATFORM = /^[a-z0-9]+\/[a-z0-9_]+(\/[a-z0-9.]+)?$/;
const PUBLIC_CHECKS = [
  "source",
  "journeys",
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

/** CatalogApp.verification for a published revision, as JSON; null if it is absent. */
function project(all: Stored[], revisionId: string | undefined): JsonValue {
  const platforms = latestPerPlatform(
    all.filter((r) => r.submission_revision_id === revisionId && r.shell_channel === "stable"),
  )
    .sort((a, b) => compareText(a.platform, b.platform) || latestFirst(a, b))
    .filter((r) => PLATFORM.test(r.platform) && SEMVER.test(r.shell_version) && SEMVER.test(r.suite_version))
    .map((r) => {
      const listed = vectors.catalog.suites.find((s) => s.digest === r.suite_digest)?.shared_packages ?? [];
      return {
        platform: r.platform,
        outcome: r.outcome,
        shellVersion: r.shell_version,
        suiteVersion: r.suite_version,
        sharedPackages: r.shared_packages
          .filter(({ name }) => listed.includes(name))
          .sort((a, b) => compareText(a.name, b.name))
          .flatMap(({ name, loaded }) =>
            sortText(loaded.filter((v) => SEMVER.test(v))).map((loadedVersion) => ({ name, loadedVersion })),
          ),
        missingCoverage: sortText(
          r.missing_coverage.map(({ check }) => (PUBLIC_CHECKS.includes(check) ? check : "other")),
        ),
        verifiedAt: r.created_at,
      };
    });
  if (platforms.length === 0) return null;
  const schema = proto.CatalogVerificationCompatibilitySchema;
  return wireJson(schema, create(schema, { platforms }));
}

describe("Armory verification reads", () => {
  it.each(vectors.requests)("request $id", ({ type, body }) => {
    const schema = (proto as unknown as Record<string, DescMessage>)[`${type}Schema`];
    if (!schema) throw new Error(`no ${type}`);
    expect(wireJson(schema, fromJson(schema, body))).toEqual(body);
  });

  it("reads", () => {
    const armory = new Reads();
    const links = new Map<string, string>();
    for (const step of vectors.reads.steps) {
      if ("transfer" in step) {
        const app = armory.state.apps.find(({ id }) => id === step.transfer.app_id);
        if (app) app.owner = step.transfer.owner;
        continue;
      }
      if ("follow" in step) {
        expect(Date.parse(step.now) < Date.parse(links.get(step.follow) ?? ""), step.id).toBe(step.works);
        continue;
      }
      if ("view" in step) {
        expect(armory.view(step.caller, step.submission_id).map(({ id }) => id), step.id).toEqual(step.verifications);
        continue;
      }
      expect(step.cache_control, step.id).toBe("no-store");
      const { status, code, schema, message } = armory.answer(step);
      expect({ step: step.id, status, code }).toEqual({ step: step.id, status: step.status, code: step.code });
      if (!schema || !message) {
        expect(step.response, step.id).toBeUndefined();
        continue;
      }
      const { report_text, ...want } = step.response ?? {};
      if (typeof report_text === "string") {
        want.report = Buffer.from(vectors.report_texts[report_text] ?? "").toString("base64");
      }
      expect(wireJson(schema, message), step.id).toEqual(want);
      expect(equals(schema, fromJson(schema, want), message), step.id).toBe(true);
      if (typeof want.expires_at === "string") links.set(step.id, want.expires_at);
    }
  });

  it("keeps the bytes of a report, and refuses others", () => {
    const text = vectors.report_texts.noncanonical ?? "";
    const r = stored(vectors.reads.state.records).find((other) => other.report_text === "noncanonical");
    if (!r) throw new Error("no record");
    const schema = proto.GetVerificationResponseSchema;
    const sent = create(schema, { verification: record(r), report: new Uint8Array(Buffer.from(text)) });
    const got = fromJson(schema, JSON.parse(JSON.stringify(proto.toWireJson(schema, sent))) as JsonValue);
    expect(Buffer.from(got.report ?? []).toString()).toBe(text);

    // What a client checks before it parses the report.
    const taken = ({ verification, report }: proto.GetVerificationResponse) =>
      verification?.reportType === proto.MicrofrontendVerificationReportSchema.typeName &&
      report !== undefined &&
      report.length > 0 &&
      digestOf(report) === verification.reportDigest;
    expect(taken(got)).toBe(true);
    const report = fromJson(proto.MicrofrontendVerificationReportSchema, JSON.parse(text) as JsonValue);
    expect(report.run?.runId).toBe(r.run_id);

    const again = JSON.stringify(proto.toWireJson(proto.MicrofrontendVerificationReportSchema, report));
    for (const bad of [again, vectors.report_texts.corrupt ?? "", ""]) {
      expect(taken({ ...got, report: new Uint8Array(Buffer.from(bad)) })).toBe(false);
    }
    expect(taken(create(schema, { verification: record(r) }))).toBe(false);
    expect(taken(create(schema, { ...got, verification: record({ ...r, report_type: "workfort.scope.v2.Later" }) }))).toBe(false);
  });

  it.each(vectors.comparisons)("comparison $id", (c) => {
    const current = stored(c.records).filter((r) => r.revision === c.revision);
    const latest = latestPerPlatform(current);
    expect(latest.map(({ id }) => id)).toEqual(c.verifications);

    const comparisons = latest.filter((r) => r.shell_channel === "candidate").map((r) => compare(r, current));
    expect(
      comparisons.map(({ candidate, baseline, result }) => ({
        candidate: candidate?.id,
        ...(baseline && { baseline: baseline.id }),
        result,
      })),
    ).toEqual(c.comparisons);

    const stable = latest.filter((r) => r.shell_channel === "stable");
    const warnings = [
      ...c.platforms
        .filter((platform) => !stable.some((r) => r.platform === platform))
        .map((platform) => `verification_missing ${platform}`),
      ...stable
        .filter((r) => r.outcome !== "passed")
        .map((r) => `verification_${r.outcome === "failed" ? "failed" : "inconclusive"} ${r.platform}`),
      ...comparisons.filter(isRegression).map((x) => `candidate_regression ${x.candidate?.platform ?? ""}`),
    ];
    expect(warnings.sort()).toEqual(c.warnings.map(({ code, platform }) => `${code} ${platform}`).sort());

    if (c.review !== undefined) {
      const schema = proto.AdminSubmissionReviewSchema;
      const review = create(schema, {
        submission: { verifications: latest.map(summary) },
        verificationComparisons: comparisons,
      });
      expect(wireJson(schema, review)).toEqual(c.review);
    }
  });

  it.each(vectors.regressions.queries)("regressions $id", ({ query, response }) => {
    const q = new URLSearchParams(query);
    const version = q.get("shell_version");
    const page = positive(q, "page", 1);
    const limit = positive(q, "limit", vectors.reads.state.default_limit);
    const all = stored(vectors.regressions.records);
    const compared = vectors.regressions.apps
      .filter((app) => app.status === "published")
      .flatMap((app) =>
        latestPerPlatform(
          all.filter(
            (r) =>
              r.submission_revision_id === app.published_revision_id &&
              r.shell_channel === "candidate" &&
              (version === null || r.shell_version === version),
          ),
        ).map((r) => ({ app, r, comparison: compare(r, all) })),
      )
      .sort((a, b) => latestFirst(a.r, b.r));
    const rows = compared.filter(({ comparison }) => isRegression(comparison));
    const schema = proto.ListCandidateRegressionsResponseSchema;
    const message = create(schema, {
      items: pageOf(rows, page, limit).map(({ app, r, comparison }) => ({
        appId: app.id,
        submissionId: r.submission_id,
        revision: r.revision,
        comparison,
      })),
      total: rows.length,
      page,
      limit,
      notCompared: compared.filter(({ comparison }) => comparison.result === "not_compared").length,
    });
    expect(wireJson(schema, message)).toEqual(response);
  });

  it("semantic versions", () => {
    const { valid, invalid } = vectors.catalog.semantic_versions;
    expect(valid.filter((v) => !SEMVER.test(v))).toEqual([]);
    expect(invalid.filter((v) => SEMVER.test(v))).toEqual([]);
  });

  it("catalog", () => {
    let published: string | undefined = vectors.catalog.published_revision_id;
    let { version } = vectors.catalog;
    const all: Stored[] = [];
    let current: JsonValue = null;
    for (const step of vectors.catalog.steps) {
      if (step.publish || step.delist) {
        published = step.publish?.revision_id;
        version++;
      } else if (step.retry !== undefined) {
        expect(all.map(({ id }) => id)).toContain(step.retry);
      } else if (step.record) {
        all.push(...stored([step.record]));
        if (JSON.stringify(project(all, published)) !== JSON.stringify(current)) version++;
      }
      current = project(all, published);
      expect({ step: step.id, verification: current, version }).toEqual({
        step: step.id,
        verification: step.verification,
        version: step.version,
      });
    }
  });

  it("the verification is no part of the manifest", () => {
    const { manifest_text, manifest_digest, published, inputs: requests } = vectors.manifests;
    expect(digestOf(manifest_text)).toBe(manifest_digest);
    const { verification, ...manifest } = published;
    expect(verification).toBeDefined();
    expect(manifest).toEqual(JSON.parse(manifest_text));
    for (const { id, app, status, code } of requests) {
      // The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
      const answer = Object.hasOwn(app, "verification") ? { status: 422, code: "invalid_manifest" } : { status: 201 };
      expect({ id, ...answer }).toEqual({ id, status, ...(code !== undefined && { code }) });
    }
  });

  it("an old reader reads the same catalog", () => {
    const { with: added, without } = vectors.scope_catalog;
    const schema = proto.CatalogSchema;
    const read = fromJson(schema, added);
    expect(wireJson(schema, read)).toEqual(added);
    // Scope copies the members that it knows.
    const known = [
      ...["id", "name", "label", "version", "tagline", "description", "category", "author", "license", "repo_url"],
      ...["docs_url", "icon_url", "min_voidable_ui", "min_scope_version", "commands", "container"],
    ];
    const apps = (catalog: JsonObject) =>
      (catalog.apps as JsonObject[]).map((app) => Object.fromEntries(known.map((key) => [key, app[key]])));
    expect(apps(added)).toEqual(apps(without));
    expect((added.apps as JsonObject[])[0]?.verification).toBeDefined();
    for (const app of read.apps) app.verification = undefined;
    expect(wireJson(schema, read)).toEqual(without);
  });
});
