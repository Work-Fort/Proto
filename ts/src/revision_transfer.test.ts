import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Bundle {
  sha256: string;
  size_bytes: number;
  decompressed_bytes: number;
  object_count: number;
  verification_seconds: number;
  refs: string[];
  prerequisites: string[];
  unexpected_objects?: boolean;
  commits: { sha: string; parents: string[]; tree: string; unsafe?: string }[];
}

interface Call {
  route: string;
  caller: string;
  grants: string[];
  now: string;
  repo?: string;
  offer_id?: string;
  request?: JsonObject;
  export?: string;
  upload?: string;
  source?: "unavailable" | JsonObject;
  status: number;
  type?: string;
  body?: JsonObject;
  bytes?: string;
}

interface Sequence {
  id: string;
  after?: string;
  calls: Call[];
  target: { branches: Record<string, string>; served_commits: string[] };
}

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

const { requests, refused_json, errors, world, sequences } = JSON.parse(
  readFileSync(new URL("../../contract-tests/revision_transfer.json", import.meta.url), "utf8"),
) as {
  requests: (Vector & { field: string })[];
  refused_json: Vector[];
  errors: { status: number; body: JsonObject }[];
  world: {
    limits: Record<"bundle_size_bytes" | "decompressed_bytes" | "object_count" | "commits" | "verification_seconds", number>;
    source: { fort_id: string; repositories: Record<string, string>; peers: Record<string, string> };
    target: {
      fort_id: string;
      peers: Record<string, string>;
      repositories: Record<
        string,
        {
          id: string;
          default_branch: string;
          protected_branches: string[];
          approved_base_refs: string[];
          branches: Record<string, string>;
          reachable: Record<string, string[]>;
        }
      >;
    };
    bundles: Record<string, Bundle>;
  };
  sequences: Sequence[];
};

const schemas = new Map<string, DescMessage>(
  [
    proto.CreateRevisionOfferRequestSchema,
    proto.RevisionOfferSchema,
    proto.RevokeRevisionOfferRequestSchema,
    proto.RevokeRevisionOfferResponseSchema,
    proto.ImportRevisionRequestSchema,
    proto.RevisionImportReceiptSchema,
    proto.ListRevisionImportsResponseSchema,
    proto.PromoteRevisionImportRequestSchema,
    proto.PromoteRevisionImportResponseSchema,
    proto.RevisionTransferErrorSchema,
  ].map((s) => [s.typeName, s]),
);

/** Reads a body strictly and checks that it stays the same on the wire. */
function check(type: string, body: JsonValue) {
  const desc = schemas.get(type)!;
  const copy = fromBinary(desc, toBinary(desc, fromJson(desc, body)));
  expect(proto.toWireJson(desc, copy)).toEqual(body);
}

const CODE = "REVISION_TRANSFER_ERROR_CODE_";
const sha1 = /^[0-9a-f]{40}$/;
const sha256 = /^[0-9a-f]{64}$/;
const invalidBranch =
  /^$|^HEAD$|^@$|^-|^\/|\/$|^\.|\/\.|\/\/|\.\.|@\{|[\x00-\x20\x7f~^:?*[\\]|\.lock(\/|$)|\.$|^refs\//;
const present = (s: string) => s !== "";
const key = (s: string) => s !== "" && new TextEncoder().encode(s).length <= 128;

/** The rules on the fields of each request, in the order they are checked. */
const rules: Record<string, [string, (s: string) => boolean][]> = {
  CreateRevisionOfferRequest: [
    ["idempotency_key", key],
    ["target_fort_id", present],
    ["target_repo_id", present],
    ["peer_principal", present],
    ["base_sha", (s) => sha1.test(s)],
    ["head_sha", (s) => sha1.test(s)],
  ],
  ImportRevisionRequest: [
    ["source_fort_id", present],
    ["offer_id", present],
    ["approved_base_ref", (s) => s.startsWith("refs/heads/")],
    ["expected_bundle_sha256", (s) => sha256.test(s)],
    ["expected_head_sha", (s) => sha1.test(s)],
    ["idempotency_key", key],
  ],
  PromoteRevisionImportRequest: [
    ["target_branch", (s) => !invalidBranch.test(s)],
    ["expected_head_sha", (s) => sha1.test(s)],
  ],
  RevokeRevisionOfferRequest: [],
};

/** The rules of "The bundle": the code that refuses it, and for a limit which one. */
function bundleRefusal(b: Bundle, base: string, head: string): string | undefined {
  const l = world.limits;
  if (b.size_bytes > l.bundle_size_bytes) return "LIMIT_EXCEEDED bundle_size_bytes";
  if (b.refs.length !== 1 || b.refs[0] !== head) return "EXTRA_REFS";
  if (b.prerequisites.length !== 1 || b.prerequisites[0] !== base) return "UNEXPECTED_PREREQUISITE";
  if (b.commits.length === 0) return "EMPTY_RANGE";
  if (b.commits.length > l.commits) return "LIMIT_EXCEEDED commit_shas";
  if (b.decompressed_bytes > l.decompressed_bytes) return "LIMIT_EXCEEDED decompressed_bytes";
  if (b.object_count > l.object_count) return "LIMIT_EXCEEDED object_count";
  if (b.verification_seconds > l.verification_seconds) return "LIMIT_EXCEEDED verification_time";
  const chain = [base, ...b.commits.map((c) => c.sha)];
  const linear = b.commits.every((c, i) => c.parents.length === 1 && c.parents[0] === chain[i]);
  if (!linear || chain.at(-1) !== head) return "NON_LINEAR_HISTORY";
  if (b.unexpected_objects) return "UNEXPECTED_OBJECTS";
  if (b.commits.some((c) => c.unsafe)) return "UNSAFE_CONTENT";
  return undefined;
}

const byId = new Map(sequences.map((s) => [s.id, s]));
/** All calls of a sequence, with those that come first. */
const history = (s: Sequence): Call[] => [...(s.after ? history(byId.get(s.after)!) : []), ...s.calls];

const is = (c: Call, method: string, end: string) => c.route.startsWith(method) && c.route.endsWith(end);
const refusal = (c: Call) => [String(c.body!.code).replace(CODE, ""), c.body!.field].filter(Boolean).join(" ");
const shared = [
  "offer_id",
  "source_fort_id",
  "source_repo_id",
  "target_fort_id",
  "target_repo_id",
  "peer_principal",
  "base_sha",
  "head_sha",
  "head_tree_sha",
  "commit_shas",
  "bundle_sha256",
  "bundle_size_bytes",
  "decompressed_bytes",
  "object_count",
];
const pick = (o: JsonObject) => Object.fromEntries(shared.map((f) => [f, o[f]]));

describe("revision transfer vectors", () => {
  it.each(requests)("request $id", ({ type, body, field }) => {
    check(type, body);
    const broken = rules[type.split(".").at(-1)!].find(([f, ok]) => !ok(String((body as JsonObject)[f] ?? "")));
    expect(broken?.[0] ?? "").toBe(field);
  });

  it.each(refused_json)("refuses unknown field: $id", ({ type, body }) => {
    expect(() => fromJson(schemas.get(type)!, body)).toThrow(/unknown/);
  });

  it("has every error code with one status", () => {
    const codes = errors.map(({ body }) => {
      check(proto.RevisionTransferErrorSchema.typeName, body);
      return fromJson(proto.RevisionTransferErrorSchema, body).code;
    });
    const all = proto.RevisionTransferErrorCodeSchema.values.map((v) => v.number).filter((n) => n !== 0);
    expect([...codes].sort((a, b) => a - b)).toEqual(all);
    const status = new Map(errors.map((e) => [e.body.code, e.status]));
    for (const c of sequences.flatMap((s) => s.calls).filter((c) => c.status >= 400)) {
      expect(c.status).toBe(status.get(c.body!.code));
    }
  });

  it.each(sequences)("sequence $id: bodies", ({ calls }) => {
    for (const c of calls) {
      if (c.type) check(c.type, c.body!);
      if (!c.request) continue;
      const type = is(c, "POST", "/revision-offers")
        ? "CreateRevisionOfferRequest"
        : is(c, "POST", "/revision-imports")
          ? "ImportRevisionRequest"
          : is(c, "POST", "/promote")
            ? "PromoteRevisionImportRequest"
            : "RevokeRevisionOfferRequest";
      check(`workfort.combine.v1.${type}`, c.request);
    }
  });

  it.each(sequences)("sequence $id: offers", (s) => {
    for (const c of s.calls) {
      if (is(c, "POST", "/revision-offers")) {
        const { base_sha, head_sha, ...request } = c.request! as Record<string, string>;
        const refused = bundleRefusal(world.bundles[c.export!], base_sha, head_sha);
        if (c.status >= 400) continue;
        expect(refused).toBeUndefined();
        expect(c.grants).toContain(`revision_transfer:offer:${c.body!.source_repo_id}`);
        expect(world.source.peers[request.target_fort_id]).toBe(request.peer_principal);
        const { idempotency_key, ...bound } = c.request!;
        expect(c.body).toMatchObject({ ...bound, source_fort_id: world.source.fort_id });
        // The peer never sees the key, also not of its own offer.
        const seen = c.caller === request.peer_principal ? undefined : idempotency_key;
        expect(c.body!.idempotency_key).toBe(seen);
      } else if (is(c, "POST", "/revoke") && c.status === 200) {
        const offer = c.body!.offer as JsonObject;
        expect(c.grants).toContain(`revision_transfer:offer:${offer.source_repo_id}`);
        expect("idempotency_key" in offer).toBe(c.caller !== offer.peer_principal);
      } else if (c.route.startsWith("GET /api/v1/revision-offers/") && c.status === 200) {
        const offer = history(s).find((o) => o.status === 201 && o.body?.offer_id === c.offer_id)!.body!;
        const peer = c.caller === offer.peer_principal && c.grants.includes("revision_transfer:fetch");
        const offerer = c.grants.includes(`revision_transfer:offer:${offer.source_repo_id}`);
        if (c.bytes) {
          expect(peer).toBe(true);
          expect(world.bundles[c.bytes].sha256).toBe(offer.bundle_sha256);
        } else {
          expect(peer || offerer).toBe(true);
          expect("idempotency_key" in c.body!).toBe(c.caller !== offer.peer_principal);
          expect(pick(c.body!)).toEqual(pick(offer));
        }
      }
    }
  });

  it.each(sequences)("sequence $id: imports", (s) => {
    const calls = history(s);
    calls.forEach((c, n) => {
      if (!is(c, "POST", "/revision-imports") || c.status >= 400) return;
      const receipt = c.body!;
      const request = c.request!;
      const upload = world.bundles[c.upload!];
      const repo = world.target.repositories[c.repo!];
      const before = calls.slice(0, n);
      expect(c.grants).toContain(`revision_transfer:import:${repo.id}`);
      expect(receipt).toMatchObject({
        source_fort_id: request.source_fort_id,
        offer_id: request.offer_id,
        head_sha: request.expected_head_sha,
        bundle_sha256: upload.sha256,
        target_fort_id: world.target.fort_id,
        target_repo_id: repo.id,
        peer_principal: world.target.peers[String(request.source_fort_id)],
        quarantine_ref: `refs/workfort/imports/${receipt.import_id}`,
      });
      const first = before.find((b) => b.status === 201 && b.body!.import_id === receipt.import_id);
      expect(c.status).toBe(first ? 200 : 201);
      if (first) return expect(pick(receipt)).toEqual(pick(first.body!));

      // A new import: the source vouches for it now, and the target checked it.
      expect(c.source).toBeUndefined();
      const offer = before.find((b) => b.status === 201 && b.body!.offer_id === request.offer_id)!.body!;
      expect(pick(receipt)).toEqual(pick(offer));
      expect(before.some((b) => is(b, "POST", "/revoke") && b.status === 200)).toBe(false);
      expect(Date.parse(c.now)).toBeLessThan(Date.parse(String(offer.expires_at)));
      expect(bundleRefusal(upload, String(offer.base_sha), String(offer.head_sha))).toBeUndefined();
      const ref = String(request.approved_base_ref);
      expect(repo.approved_base_refs).toContain(ref);
      expect(repo.reachable[ref]).toContain(offer.base_sha);
      expect(receipt.status).toBe("REVISION_IMPORT_STATUS_QUARANTINED");
    });
  });

  it.each(sequences)("sequence $id: a key stays bound to its import", (s) => {
    const bound = new Map<string, { request: JsonObject; id: JsonValue }>();
    for (const c of history(s)) {
      if (!is(c, "POST", "/revision-imports")) continue;
      const repo = world.target.repositories[c.repo!];
      // Access and the digest of the upload come before the key.
      if (!c.caller || !c.grants.includes(`revision_transfer:import:${repo.id}`)) continue;
      if (world.bundles[c.upload!].sha256 !== c.request!.expected_bundle_sha256) continue;
      const name = JSON.stringify([c.caller, repo.id, c.request!.idempotency_key]);
      const first = bound.get(name);
      if (!first) {
        // Also a 200, which found the import by its offer.
        if (c.status < 400) bound.set(name, { request: c.request!, id: c.body!.import_id });
        continue;
      }
      if (isDeepStrictEqual(c.request, first.request)) {
        expect([c.status, c.body!.import_id]).toEqual([200, first.id]);
      } else {
        expect([c.status, refusal(c), c.body!.existing_import_id]).toEqual([409, "CONFLICT", first.id]);
      }
    }
  });

  const structural = Object.entries(world.bundles).flatMap(([name, b]) => {
    const calls = sequences.flatMap((s) => (["offer", "import"].some((p) => s.id === `${p}-${name}`) ? s.calls : []));
    return calls.map((c) => ({ name, b, c }));
  });
  it("has a bad bundle for every rule", () => expect(structural.length).toBeGreaterThan(30));
  it.each(structural)("bundle $name: $c.route", ({ b, c }) => {
    const base = String(history(byId.get("offer")!)[0].body!.base_sha);
    const head = String(c.request!.head_sha ?? c.request!.expected_head_sha);
    expect(c.status >= 400 ? refusal(c) : undefined).toBe(bundleRefusal(b, base, head));
  });

  it.each(sequences)("sequence $id: only promoting changes what the target serves", (s) => {
    const app = world.target.repositories.app;
    const branches = { ...app.branches };
    const served: string[] = [];
    for (const c of history(s)) {
      if (!is(c, "POST", "/promote") || c.status !== 200) continue;
      const receipt = c.body!.receipt as Record<string, string> & { commit_shas: string[] };
      expect(c.grants).toContain(`revision_transfer:promote:${receipt.target_repo_id}`);
      expect([app.default_branch, ...app.protected_branches]).not.toContain(receipt.promoted_branch);
      expect(receipt).toMatchObject({
        status: "REVISION_IMPORT_STATUS_PROMOTED",
        head_sha: c.request!.expected_head_sha,
        promoted_branch: c.request!.target_branch,
      });
      if (!(receipt.promoted_branch in branches)) served.push(...receipt.commit_shas);
      branches[receipt.promoted_branch] = receipt.head_sha;
    }
    expect(s.target).toEqual({ branches, served_commits: served });
  });

  it("reads unknown enum values as unspecified", () => {
    const { code } = proto.fromWireJson(proto.RevisionTransferErrorSchema, { code: `${CODE}FUTURE` });
    expect(code).toBe(proto.RevisionTransferErrorCode.UNSPECIFIED);
    const { status } = proto.fromWireJson(proto.RevisionOfferSchema, { status: "REVISION_OFFER_STATUS_FUTURE" });
    expect(status).toBe(proto.RevisionOfferStatus.UNSPECIFIED);
  });
});
