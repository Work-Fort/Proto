import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Change {
  path: (string | number)[];
  value?: JsonValue;
}

interface Authority {
  grants: string[];
  enrolled_catalogs: string[];
  writable_repositories: string[];
  unavailable?: boolean;
}

interface Request {
  id: string;
  type: string;
  body: JsonValue;
  status: number;
  transfers: JsonValue[];
}

interface Refusal {
  id: string;
  base: string;
  changes?: Change[];
  authority?: Partial<Authority>;
  status: number;
  error: string;
  field?: string;
}

interface Call {
  changes?: Change[];
  authority?: Partial<Authority>;
  delivery_links?: string[];
  status: number;
  operation_id?: string;
  error?: string;
  field?: string;
  transfers: number;
}

interface Transfer {
  id: string;
  base: string;
  changes?: Change[];
  catalog: { release_id: string; entry_digest: string; objects: Record<string, string> };
  links_expire_after?: number;
  factory: Record<string, string>;
  calls: string[];
  state: string;
  error?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/starport_catalog_import_intent_v1.json", import.meta.url), "utf8"),
) as {
  authority: Authority;
  requests: Request[];
  refusals: Refusal[];
  replays: { id: string; base: string; calls: Call[] }[];
  refused_bodies: ({ id: string; base: string } & Change)[];
  transfers: Transfer[];
};

const Code = proto.StarportErrorCode;

const statuses: Partial<Record<proto.StarportErrorCode, number>> = {
  [Code.INVALID_ARGUMENT]: 400,
  [Code.PERMISSION_DENIED]: 403,
  [Code.IDEMPOTENCY_CONFLICT]: 409,
};

const schemaOf = (type: string) =>
  type === "workfort.starport.v1.RolloutRequest" ? proto.RolloutRequestSchema : proto.CreateInstallationRequestSchema;

/** Decodes strictly and checks that JSON and binary both keep the message. */
function decode(type: string, body: JsonValue) {
  const schema = schemaOf(type);
  expect(schema.typeName).toBe(type);
  const copy = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, copy)).toEqual(body);
  return copy;
}

/** The base request with members set, or removed if there is no value. */
function patched(base: string, changes: Change[] = []) {
  const { type, body: original } = vectors.requests.find((v) => v.id === base)!;
  const body = structuredClone(original);
  for (const { path, value } of changes) {
    const parent = path.slice(0, -1).reduce((node, key) => (node as Record<string | number, JsonValue>)[key], body);
    const key = path.at(-1) as string;
    if (value === undefined) delete (parent as JsonObject)[key];
    else (parent as JsonObject)[key] = value;
  }
  return { type, body };
}

const isDigest = (s: string) => /^sha256:[0-9a-f]{64}$/.test(s);
const isId = (s: string) => s !== "" && !s.includes("://");
const isPlatform = (s: string) => /^[a-z0-9]+\/[a-z0-9_]+(\/[a-z0-9.]+)?$/.test(s);

type ImportRequest = proto.CreateInstallationRequest | proto.RolloutRequest;
type Check = { code: proto.StarportErrorCode; field?: string } | undefined;

/** Whether the caller and the project may do all of the request. */
function denied({ artifactImports }: ImportRequest, authority: Authority): Check {
  if (authority.unavailable) return { code: Code.UNAVAILABLE };
  if (!authority.grants.includes("starport:write")) return { code: Code.PERMISSION_DENIED };
  for (const [i, { catalogId, targetImageRepoId }] of artifactImports.entries()) {
    const deny = (field: string) => ({ code: Code.PERMISSION_DENIED, field: `artifact_imports[${i}].${field}` });
    if (isId(catalogId) && !authority.enrolled_catalogs.includes(catalogId)) return deny("catalog_id");
    if (targetImageRepoId !== "" && !authority.writable_repositories.includes(targetImageRepoId)) {
      return deny("target_image_repo_id");
    }
  }
  return undefined;
}

/** Applies "Imports" of starport.proto: who may do what comes before the values. */
function refused(request: ImportRequest, authority: Authority): Check {
  const access = denied(request, authority);
  if (access) return access;
  const { release, artifactImports } = request;
  const source = release!.catalogSource;
  for (const [i, m] of artifactImports.entries()) {
    const rules: [boolean, string][] = [
      [isId(m.catalogId), ".catalog_id"],
      [isId(m.entryId), ".entry_id"],
      [isId(m.releaseId), ".release_id"],
      [isDigest(m.entryDigest), ".entry_digest"],
      [isPlatform(m.platform), ".platform"],
      [isDigest(m.platformManifestDigest), ".platform_manifest_digest"],
      [isId(m.targetImageRepoId), ".target_image_repo_id"],
      [
        m.sourceIndexDigest === "" ||
          (isDigest(m.sourceIndexDigest) && m.sourceIndexDigest !== m.platformManifestDigest),
        ".source_index_digest",
      ],
      [
        release!.components.some(
          ({ image }) =>
            image!.factoryRepositoryId === m.targetImageRepoId && image!.digest === m.platformManifestDigest,
        ),
        "",
      ],
      [
        !artifactImports
          .slice(0, i)
          .some(
            (other) =>
              other.targetImageRepoId === m.targetImageRepoId &&
              other.platformManifestDigest === m.platformManifestDigest,
          ),
        "",
      ],
      [!source || m.catalogId === source.catalogId, ".catalog_id"],
      [!source || m.entryId === source.entryId, ".entry_id"],
      [!source || m.entryDigest === source.entryDigest, ".entry_digest"],
    ];
    const broken = rules.find(([ok]) => !ok);
    if (broken) return { code: Code.INVALID_ARGUMENT, field: `artifact_imports[${i}]${broken[1]}` };
  }
  return undefined;
}

/** A small model of how Starport imports one image: its calls, and the field that doesn't fit. */
function run(m: proto.CatalogArtifactImportIntent, v: Transfer): { calls: string[]; field?: string } {
  const calls: string[] = [];
  const content: Record<string, string> = {};
  const fetch = (digests: string[]) => {
    for (const d of digests) if (d in v.factory) content[d] = v.factory[d];
    let missing = digests.filter((d) => !(d in v.factory));
    while (missing.length > 0) {
      calls.push(`links ${m.releaseId} ${missing.join(",")}`);
      const batch = missing.slice(0, v.links_expire_after ?? missing.length);
      for (const d of batch) {
        calls.push(`download ${d}`);
        content[d] = v.catalog.objects[d];
      }
      missing = missing.slice(batch.length);
    }
  };
  const fits = (d: string) => `sha256:${createHash("sha256").update(content[d]).digest("hex")}` === d;

  if (v.catalog.entry_digest !== m.entryDigest) return { calls, field: "entry_digest" };
  const digest = m.platformManifestDigest;
  fetch([digest]);
  if (!fits(digest)) return { calls, field: "platform_manifest_digest" };
  const manifest = JSON.parse(content[digest]);
  if (manifest.mediaType !== "application/vnd.oci.image.manifest.v1+json") {
    return { calls, field: "platform_manifest_digest" };
  }
  const blobs: { digest: string; size: number }[] = [manifest.config, ...manifest.layers];
  fetch(blobs.map((b) => b.digest));
  if (!blobs.every((b) => fits(b.digest) && Buffer.byteLength(content[b.digest]) === b.size)) {
    return { calls, field: "platform_manifest_digest" };
  }
  const { os, architecture, variant } = JSON.parse(content[manifest.config.digest]);
  if (![`${os}/${architecture}`, `${os}/${architecture}/${variant}`].includes(m.platform)) {
    return { calls, field: "platform" };
  }
  const repo = m.targetImageRepoId;
  for (const b of blobs) if (!(b.digest in v.factory)) calls.push(`upload blob ${repo} ${b.digest}`);
  if (!(digest in v.factory)) calls.push(`upload manifest ${repo} ${digest}`);
  calls.push(`pin ${repo} ${digest}`);
  return { calls };
}

describe("starport catalog import intent vectors", () => {
  it.each(vectors.requests)("request $id", ({ type, body, status, transfers }) => {
    const request = decode(type, body);
    expect(status).toBe(202);
    expect(refused(request, vectors.authority)).toBeUndefined();
    // What is transferred follows from artifact_imports alone.
    const pinned = request.artifactImports.map((m) =>
      proto.toWireJson(proto.CatalogArtifactImportIntentSchema, { ...m, sourceIndexDigest: "" }),
    );
    expect(pinned).toEqual(transfers);
  });

  it.each(["create-source-only", "rollout-source-only"])("%s transfers nothing", (id) => {
    const { type, body, transfers } = vectors.requests.find((v) => v.id === id)!;
    const { release, artifactImports } = decode(type, body);
    expect(release!.catalogSource!.entryDigest).not.toBe("");
    expect([artifactImports, transfers]).toEqual([[], []]);
  });

  it.each(vectors.refusals)("refusal $id", ({ base, changes, authority, error, field }) => {
    const { type, body } = patched(base, changes);
    const { code } = fromJson(proto.StarportErrorSchema, { code: error });
    expect(refused(decode(type, body), { ...vectors.authority, ...authority })).toEqual({ code, field });
  });

  it.each(vectors.replays)("replay $id", ({ base, calls }) => {
    // All calls have the same key, so there is at most one operation.
    let stored: { fingerprint: string; operation_id: string } | undefined;
    const refuse = ({ code, field }: NonNullable<Check>) => ({
      status: statuses[code],
      error: `STARPORT_ERROR_CODE_${Code[code]}`,
      ...(field === undefined ? {} : { field }),
      transfers: 0,
    });
    const call = ({ changes, authority: override, delivery_links = [] }: Call) => {
      const { type, body } = patched(base, changes);
      const request = decode(type, body);
      const authority = { ...vectors.authority, ...override };
      const access = denied(request, authority);
      if (access) return refuse(access);
      const canonical = Buffer.from(toBinary(schemaOf(type), request));
      for (const link of delivery_links) expect(canonical.includes(link)).toBe(false);
      const fingerprint = createHash("sha256").update(canonical).digest("hex");
      if (stored) {
        if (stored.fingerprint !== fingerprint) return refuse({ code: Code.IDEMPOTENCY_CONFLICT });
        return { status: 202, operation_id: stored.operation_id, transfers: 0 };
      }
      const invalid = refused(request, authority);
      if (invalid) return refuse(invalid);
      stored = { fingerprint, operation_id: "spo_1" };
      return { status: 202, operation_id: "spo_1", transfers: request.artifactImports.length };
    };
    for (const c of calls) {
      const { changes, authority, delivery_links, ...answer } = c;
      expect(call(c)).toEqual(answer);
    }
  });

  it.each(vectors.refused_bodies)("refused body $id", ({ base, path, value }) => {
    const { type, body } = patched(base, [{ path, value }]);
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it.each(vectors.transfers)("transfer $id", (v) => {
    const { type, body } = patched(v.base, v.changes);
    const request = decode(type, body);
    expect(refused(request, vectors.authority)).toBeUndefined();
    expect(request.artifactImports[0].releaseId).toBe(v.catalog.release_id);
    const { calls, field } = run(request.artifactImports[0], v);
    expect(calls).toEqual(v.calls);
    const { state, error } = fromJson(proto.OperationSchema, {
      state: v.state,
      ...(v.error === undefined ? {} : { error: v.error }),
    });
    if (field === undefined) {
      expect([state, error]).toEqual([proto.OperationState.RUNNING, undefined]);
    } else {
      expect(state).toBe(proto.OperationState.FAILED);
      expect([error!.code, error!.field]).toEqual([Code.INVALID_ARGUMENT, `artifact_imports[0].${field}`]);
      expect(calls.filter((c) => /^(upload|pin) /.test(c))).toEqual([]);
    }
  });
});
