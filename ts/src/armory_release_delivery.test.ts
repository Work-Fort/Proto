import { create, fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { FieldOptionsSchema } from "@bufbuild/protobuf/wkt";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Platform {
  platform: string;
  manifest: string;
  config: string;
}
interface Release {
  release_id: string;
  app_id: string;
  entry_digest: string;
  /** Absent if the source image has no index. */
  source_index?: string;
  delisted_at?: string;
  platforms: Platform[];
}
interface Call {
  id: string;
  at: string;
  release_id: string;
  query?: string;
  request: JsonObject;
  status: number;
  body: JsonObject;
}
interface Vectors {
  max_ttl_seconds: number;
  releases: Release[];
  catalog: JsonObject & { apps: JsonObject[] };
  inputs: { id: string; app: JsonObject; status: number; code?: string }[];
  calls: Call[];
  links: { id: string; call: string; at: string; works: boolean }[];
  answers: {
    id: string;
    at: string;
    pinned_release_id: string;
    follow: boolean;
    refresh?: string;
    body: JsonObject;
  }[];
  texts: { id: string; text: string; has_link: boolean }[];
}
interface Descriptor {
  mediaType: string;
  digest: string;
  size: number;
}

const load = (name: string): unknown =>
  JSON.parse(readFileSync(new URL(`../../contract-tests/${name}`, import.meta.url), "utf8"));
const vectors = load("armory_release_delivery_v1.json") as Vectors;
const manifestKeys = (load("armory_catalog_entry_v1.json") as { manifest_keys: { app: string[] } }).manifest_keys.app;

const Role = proto.ArtifactObjectRole;
const digestRE = /^sha256:[0-9a-f]{64}$/;
const platformRE = /^[a-z0-9]+\/[a-z0-9_]+(\/[a-z0-9.]+)?$/;
const digestOf = (text: string) => `sha256:${createHash("sha256").update(text, "utf8").digest("hex")}`;
const secondsBetween = (from: string, to: string) => (Date.parse(to) - Date.parse(from)) / 1000;
/** Finds a presigned link, or the part of one that is the secret. */
const hasLink = (text: string) => text.toLowerCase().includes("x-amz-");

/** RFC 8785, as in armory_catalog_entry.test.ts. */
function jcs(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(jcs).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const members = Object.keys(value).sort();
  return `{${members.map((key) => `${JSON.stringify(key)}:${jcs(value[key] as JsonValue)}`).join(",")}}`;
}
const entryDigest = (app: JsonObject) =>
  digestOf(jcs(Object.fromEntries(Object.entries(app).filter(([key]) => manifestKeys.includes(key)))));

/** Reads a body, refusing unknown keys, and writes it as Armory does (catalog.proto). */
function rewrite(schema: DescMessage, body: JsonValue): JsonValue {
  const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  return toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true });
}

/** The full set of a platform, in the order of a response, without links. */
function objectsOf({ manifest, config }: Platform): proto.SignedArtifactObject[] {
  const parsed = JSON.parse(manifest) as { mediaType: string; config: Descriptor; layers: Descriptor[] };
  expect(parsed.config).toMatchObject({ digest: digestOf(config), size: Buffer.byteLength(config) });
  const all: [Descriptor, proto.ArtifactObjectRole][] = [
    [{ mediaType: parsed.mediaType, digest: digestOf(manifest), size: Buffer.byteLength(manifest) }, Role.MANIFEST],
    [parsed.config, Role.CONFIG],
    ...parsed.layers.map((layer): [Descriptor, proto.ArtifactObjectRole] => [layer, Role.LAYER]),
  ];
  return all
    .filter(([{ digest }], i) => all.findIndex(([other]) => other.digest === digest) === i)
    .map(([{ mediaType, digest, size }, role]) =>
      create(proto.SignedArtifactObjectSchema, { digest, role, mediaType, sizeBytes: BigInt(size) }),
    );
}

/** Undefined without a source index, never the digest of no bytes. */
const sourceIndexDigestOf = ({ source_index: index }: Release) => (index ? digestOf(index) : undefined);

/** What the public catalog has about a release. */
function bindingOf(release: Release): JsonObject {
  return {
    release_id: release.release_id,
    source_index_digest: sourceIndexDigestOf(release) ?? "",
    platforms: release.platforms.map((platform) => {
      const objects = objectsOf(platform);
      const [manifest, config] = objects;
      return {
        platform: platform.platform,
        platform_manifest_digest: manifest!.digest,
        manifest_media_type: manifest!.mediaType,
        manifest_size_bytes: String(manifest!.sizeBytes),
        config_digest: config!.digest,
        config_size_bytes: String(config!.sizeBytes),
        total_size_bytes: String(objects.reduce((sum, { sizeBytes }) => sum + sizeBytes, 0n)),
      };
    }),
  };
}

type Answer = { status: number; code?: string; response?: proto.CreateDeliveryLinksResponse };

/** The checks of delivery.proto in their order. The response has no links and no time yet. */
function deliver(call: Call): Answer {
  const invalid = { status: 422, code: "invalid_request" };
  let request: proto.CreateDeliveryLinksRequest;
  try {
    request = fromJson(proto.CreateDeliveryLinksRequestSchema, call.request); // refuses unknown keys
  } catch {
    return invalid;
  }
  const { releaseId, entryDigest: entry, platform, missingDigests: missing } = request;
  // The key is what counts, so look at the JSON: ProtoJSON reads "" and null as absent.
  const named = Object.hasOwn(call.request, "release_id");
  if (call.query || (named && releaseId !== call.release_id)) return invalid;
  if (!digestRE.test(entry) || !platformRE.test(platform)) return invalid;
  if (!missing.every((digest) => digestRE.test(digest)) || new Set(missing).size !== missing.length) return invalid;
  const release = vectors.releases.find((r) => r.release_id === call.release_id);
  if (!release) return { status: 404, code: "not_found" };
  if (release.delisted_at && secondsBetween(release.delisted_at, call.at) >= 0) {
    return { status: 409, code: "release_unavailable" };
  }
  if (entry !== release.entry_digest) return { status: 409, code: "entry_digest_mismatch" };
  const found = release.platforms.find((p) => p.platform === platform);
  if (!found) return { status: 422, code: "platform_not_in_release" };
  const all = objectsOf(found);
  const objects = missing.length ? all.filter(({ digest }) => missing.includes(digest)) : all;
  if (missing.length && objects.length !== missing.length) return { status: 422, code: "digest_not_in_release" };
  const response = create(proto.CreateDeliveryLinksResponseSchema, {
    releaseId: release.release_id,
    entryDigest: release.entry_digest,
    platform,
    platformManifestDigest: all[0]!.digest,
    sourceIndexDigest: sourceIndexDigestOf(release),
    objects,
  });
  return { status: 200, response };
}

const readResponse = (body: JsonObject) => {
  const schema = proto.CreateDeliveryLinksResponseSchema;
  expect(rewrite(schema, body)).toEqual(body);
  return fromJson(schema, body);
};

describe("release artifact delivery", () => {
  it.each(vectors.calls)("call $id", (call) => {
    const { status, code, response } = deliver(call);
    expect(status).toBe(call.status);
    if (!response) {
      const problem = fromJson(proto.ProblemSchema, call.body); // so no links either
      expect(problem).toMatchObject({ status, code });
      expect(hasLink(JSON.stringify(call.body))).toBe(false);
      expect(JSON.stringify(call.body)).not.toContain("://");
      return;
    }
    const got = readResponse(call.body);
    const ttl = secondsBetween(call.at, got.expiresAt);
    expect(ttl).toBeGreaterThan(0);
    expect(ttl).toBeLessThanOrEqual(vectors.max_ttl_seconds);
    expect(got.objects).not.toHaveLength(0);
    for (const object of got.objects) {
      expect(object.url).toMatch(/^https:\/\//);
      expect(hasLink(object.url)).toBe(true);
      object.url = "";
    }
    got.expiresAt = "";
    expect(got).toEqual(response);
  });

  it("takes back no link when an app is delisted", () => {
    const refusedNow = vectors.links.filter(({ call: id, at, works }) => {
      const call = vectors.calls.find((c) => c.id === id && c.status === 200)!;
      expect(secondsBetween(at, readResponse(call.body).expiresAt) > 0).toBe(works);
      return works && deliver({ ...call, at }).code === "release_unavailable";
    });
    expect(refusedNow).not.toHaveLength(0);
  });

  it("has the bindings in the public catalog, without links and not in entry_digest", () => {
    expect(manifestKeys).not.toContain("release_artifacts");
    expect(rewrite(proto.CatalogSchema, vectors.catalog)).toEqual(vectors.catalog);
    expect(hasLink(JSON.stringify(vectors.catalog))).toBe(false);
    expect(vectors.catalog.apps).toHaveLength(vectors.releases.length);
    const digests: string[] = [];
    vectors.catalog.apps.forEach((json, i) => {
      const release = vectors.releases[i]!;
      expect(json.id).toBe(release.app_id);
      expect(json.release_artifacts).toEqual(bindingOf(release));
      const { release_artifacts: _, ...without } = json;
      for (const app of [json, without]) expect(entryDigest(app)).toBe(release.entry_digest);
      expect(json.entry_digest).toBe(release.entry_digest);
      const app = fromJson(proto.CatalogAppSchema, json);
      const platforms = app.releaseArtifacts!.platforms;
      const names = platforms.map((p) => p.platform);
      expect(names).toEqual([...names].sort());
      expect(app.container!.platforms).toEqual(expect.arrayContaining(names));
      const sourceIndexDigest = app.releaseArtifacts!.sourceIndexDigest;
      digests.push(app.entryDigest!);
      if (release.source_index) {
        digests.push(sourceIndexDigest);
      } else {
        expect(sourceIndexDigest).toBe("");
        expect(platforms).toHaveLength(1);
      }
      digests.push(...platforms.flatMap((p) => [p.platformManifestDigest, p.configDigest]));
    });
    expect(vectors.releases.some((release) => !release.source_index)).toBe(true);
    for (const digest of digests) expect(digest).toMatch(digestRE);
    expect(new Set(digests).size).toBe(digests.length); // digests of different documents
  });

  it("has no field for a link or a storage key outside the response", () => {
    const names = (schema: DescMessage) => schema.fields.map((field) => field.name);
    expect(names(proto.ReleaseArtifactBindingSchema)).toEqual(["release_id", "source_index_digest", "platforms"]);
    expect(names(proto.ReleaseArtifactPlatformSchema)).toEqual([
      "platform",
      "platform_manifest_digest",
      "manifest_media_type",
      "manifest_size_bytes",
      "config_digest",
      "config_size_bytes",
      "total_size_bytes",
    ]);
    expect(names(proto.CreateDeliveryLinksRequestSchema)).toEqual([
      "release_id",
      "entry_digest",
      "platform",
      "missing_digests",
    ]);
    const options = proto.SignedArtifactObjectSchema.field.url.proto.options;
    expect(options && toJson(FieldOptionsSchema, options)).toMatchObject({ debugRedact: true });
  });

  it.each(vectors.inputs)("a publisher's manifest: $id", ({ app, status, code }) => {
    // The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
    const refused = Object.hasOwn(app, "release_artifacts");
    expect({ status, code }).toEqual(
      refused ? { status: 422, code: "invalid_manifest" } : { status: 201, code: undefined },
    );
    expect(() => fromJson(proto.CreateSubmissionRequestSchema, { app })).not.toThrow();
  });

  it.each(vectors.answers)("what the installer checks: $id", ({ at, pinned_release_id, follow, refresh, body }) => {
    const release = vectors.releases.find((r) => r.release_id === pinned_release_id)!;
    const binding = fromJson(proto.ReleaseArtifactBindingSchema, bindingOf(release));
    const pin = binding.platforms[0]!;
    const got = readResponse(body);
    const remaining = secondsBetween(at, got.expiresAt);
    const objectOK = ({ role, digest, url }: proto.SignedArtifactObject) =>
      url.startsWith("https://") &&
      ((role === Role.MANIFEST && digest === pin.platformManifestDigest) ||
        (role === Role.CONFIG && digest === pin.configDigest) ||
        role === Role.LAYER);
    expect(
      got.releaseId === binding.releaseId &&
        got.entryDigest === release.entry_digest &&
        got.platform === pin.platform &&
        got.platformManifestDigest === pin.platformManifestDigest &&
        remaining > 0 &&
        remaining <= vectors.max_ttl_seconds &&
        got.objects.length > 0 &&
        got.objects.every(objectOK),
    ).toBe(follow);
    expect(refresh !== undefined).toBe(remaining <= 0);
    if (refresh === undefined) return;
    // The next call is for the same pin, with only the objects that are still missing.
    const call = vectors.calls.find(({ id }) => id === refresh)!;
    expect(call).toMatchObject({ at, release_id: pinned_release_id, status: 200 });
    const request = fromJson(proto.CreateDeliveryLinksRequestSchema, call.request);
    expect(request).toMatchObject({ entryDigest: release.entry_digest, platform: pin.platform });
    expect(request.missingDigests).not.toHaveLength(0);
    expect(request.missingDigests.length).toBeLessThan(got.objects.length);
    const digests = readResponse(call.body).objects.map(({ digest }) => digest);
    expect(digests.sort()).toEqual([...request.missingDigests].sort());
  });

  it.each(vectors.texts)("a link in $id", ({ text, has_link }) => {
    expect(hasLink(text)).toBe(has_link);
  });
});
