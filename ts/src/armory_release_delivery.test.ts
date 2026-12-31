import { fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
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
  platforms: Platform[];
}
interface File {
  status: number;
  text: string;
}
interface Install {
  id: string;
  release_id: string;
  platform: string;
  binding?: JsonObject;
  cached?: string[];
  changed?: Record<string, File>;
  fetched: string[];
  result: string;
}
interface Vectors {
  layers: string[];
  releases: Release[];
  catalog: JsonObject & { apps: JsonObject[] };
  inputs: { id: string; app: JsonObject; status: number; code?: string }[];
  urls: { release_id: string; platform: string; urls: string[] }[];
  base_urls: { id: string; url: string; valid: boolean }[];
  installs: Install[];
  delistings: {
    id: string;
    published: Record<string, string>;
    delisted: string;
    deleted_manifests: string[];
    kept_blobs: string[];
  }[];
}
interface Descriptor {
  digest: string;
  size: number;
}
interface Manifest {
  mediaType: string;
  config: Descriptor;
  layers: Descriptor[];
}

const load = (name: string): unknown =>
  JSON.parse(readFileSync(new URL(`../../contract-tests/${name}`, import.meta.url), "utf8"));
const vectors = load("armory_release_delivery_v1.json") as Vectors;
const manifestKeys = (load("armory_catalog_entry_v1.json") as { manifest_keys: { app: string[] } }).manifest_keys.app;

const digestRE = /^sha256:[0-9a-f]{64}$/;
/** The form of artifact_base_url in catalog.proto. */
const baseURLRE = /^https:\/\/[a-z0-9-]+(\.[a-z0-9-]+)*(:[0-9]{1,5})?(\/[A-Za-z0-9_~-][A-Za-z0-9._~-]*)*$/;
const digestOf = (text: string) => `sha256:${createHash("sha256").update(text, "utf8").digest("hex")}`;
const urlOf = (base: string, kind: "manifests" | "blobs", digest: string) =>
  `${base}/${kind}/${digest.replace(":", "/")}`;

/** RFC 8785, as in armory_catalog_entry.test.ts. */
function jcs(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(jcs).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const members = Object.keys(value).sort();
  return `{${members.map((key) => `${JSON.stringify(key)}:${jcs(value[key] as JsonValue)}`).join(",")}}`;
}
/** An empty tags is not in the digest (catalog.proto). */
const entryDigest = ({ tags, ...app }: JsonObject) => {
  const manifest = Array.isArray(tags) && tags.length > 0 ? { ...app, tags } : app;
  return digestOf(jcs(Object.fromEntries(Object.entries(manifest).filter(([key]) => manifestKeys.includes(key)))));
};

/** Reads a body, refusing unknown keys, and writes it as Armory does (catalog.proto). */
function rewrite(schema: DescMessage, body: JsonValue): JsonValue {
  const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  return toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true });
}

const parse = (manifest: string) => JSON.parse(manifest) as Manifest;
/** The config and then each layer once. */
const blobsOf = ({ config, layers }: Manifest) =>
  [config, ...layers].filter(({ digest }, i, all) => all.findIndex((other) => other.digest === digest) === i);

/** What the public catalog has about a release. */
function bindingOf(release: Release, base: string): JsonObject {
  return {
    release_id: release.release_id,
    artifact_base_url: base,
    ...(release.source_index === undefined ? {} : { source_index_digest: digestOf(release.source_index) }),
    platforms: release.platforms.map(({ platform, manifest, config }) => {
      const parsed = parse(manifest);
      const size = Buffer.byteLength(manifest);
      return {
        platform,
        platform_manifest_digest: digestOf(manifest),
        manifest_media_type: parsed.mediaType,
        manifest_size_bytes: String(size),
        config_digest: digestOf(config),
        config_size_bytes: String(Buffer.byteLength(config)),
        total_size_bytes: String(blobsOf(parsed).reduce((sum, blob) => sum + blob.size, size)),
      };
    }),
  };
}

const bindings = vectors.catalog.apps.map((app) => fromJson(proto.CatalogAppSchema, app).releaseArtifacts!);
const bindingFor = (id: string) => bindings.find(({ releaseId }) => releaseId === id)!;
const releaseFor = (id: string) => vectors.releases.find((release) => release.release_id === id)!;

/** The URLs of the manifest, the config and each layer. */
const urlsOf = ({ manifest }: Platform, base: string) => [
  urlOf(base, "manifests", digestOf(manifest)),
  ...blobsOf(parse(manifest)).map(({ digest }) => urlOf(base, "blobs", digest)),
];

/** What Armory serves for all releases. */
const storage = new Map<string, File>();
const blobTexts = new Map<string, string>();
for (const text of [...vectors.layers, ...vectors.releases.flatMap((r) => r.platforms.map((p) => p.config))]) {
  blobTexts.set(digestOf(text), text);
}
for (const { releaseId, artifactBaseUrl: base } of bindings) {
  for (const { manifest } of releaseFor(releaseId).platforms) {
    storage.set(urlOf(base, "manifests", digestOf(manifest)), { status: 200, text: manifest });
  }
  for (const [digest, text] of blobTexts) storage.set(urlOf(base, "blobs", digest), { status: 200, text });
}

class Refused extends Error {}

/** The checks of ReleaseArtifactBinding: every GET, what it pushes in order, and the result. */
function install(
  { artifactBaseUrl: base, platforms }: proto.ReleaseArtifactBinding,
  platform: string,
  registry: Map<string, string>,
  get: (url: string) => File,
) {
  const fetched: string[] = [];
  const pushed: string[] = [];
  const fetch = (kind: "manifests" | "blobs", digest: string, size: number) => {
    const url = urlOf(base, kind, digest);
    fetched.push(url);
    const { status, text } = get(url);
    if (status !== 200) throw new Refused("not_found");
    if (Buffer.byteLength(text) !== size || digestOf(text) !== digest) throw new Refused("mismatch");
    return text;
  };
  try {
    if (!baseURLRE.test(base)) throw new Refused("invalid_base_url");
    const pin = platforms.find((p) => p.platform === platform);
    if (!pin) throw new Refused("no_such_platform");
    const manifest = parse(fetch("manifests", pin.platformManifestDigest, Number(pin.manifestSizeBytes)));
    if (
      manifest.mediaType !== pin.manifestMediaType ||
      manifest.config.digest !== pin.configDigest ||
      manifest.config.size !== Number(pin.configSizeBytes)
    ) {
      throw new Refused("mismatch");
    }
    blobsOf(manifest).forEach(({ digest, size }, i) => {
      let blob = registry.get(digest);
      if (blob === undefined) {
        blob = fetch("blobs", digest, size);
        pushed.push(digest);
      }
      if (i > 0) return;
      const { os, architecture, variant } = JSON.parse(blob) as Record<string, string | undefined>;
      if ([os, architecture, variant].filter(Boolean).join("/") !== platform) throw new Refused("wrong_platform");
    });
    return { fetched, pushed: [...pushed, pin.platformManifestDigest], result: "installed" };
  } catch (error) {
    if (!(error instanceof Refused)) throw error;
    return { fetched, pushed: [], result: error.message };
  }
}

describe("release artifact delivery", () => {
  it("has the bindings in the public catalog, not in entry_digest", () => {
    expect(manifestKeys).not.toContain("release_artifacts");
    expect(rewrite(proto.CatalogSchema, vectors.catalog)).toEqual(vectors.catalog);
    expect(vectors.catalog.apps).toHaveLength(vectors.releases.length);
    const digests = [digestOf("")]; // never the digest of no bytes
    vectors.catalog.apps.forEach((json, i) => {
      const release = vectors.releases[i]!;
      const binding = bindings[i]!;
      expect(json.id).toBe(release.app_id);
      expect(binding.artifactBaseUrl).toMatch(baseURLRE);
      expect(json.release_artifacts).toEqual(bindingOf(release, binding.artifactBaseUrl));
      const { release_artifacts: _, ...without } = json;
      for (const app of [json, without]) expect(entryDigest(app)).toBe(release.entry_digest);
      expect(json.entry_digest).toBe(release.entry_digest);
      const app = fromJson(proto.CatalogAppSchema, json);
      const names = binding.platforms.map((p) => p.platform);
      expect(names).toEqual([...names].sort());
      expect(app.container!.platforms).toEqual(expect.arrayContaining(names));
      digests.push(app.entryDigest!);
      if (release.source_index === undefined) {
        expect(binding.sourceIndexDigest).toBeUndefined();
        expect(binding.platforms).toHaveLength(1);
      } else {
        digests.push(binding.sourceIndexDigest!);
      }
      digests.push(...binding.platforms.flatMap((p) => [p.platformManifestDigest, p.configDigest]));
    });
    expect(vectors.releases.some((release) => release.source_index === undefined)).toBe(true);
    for (const digest of digests) expect(digest).toMatch(digestRE);
    expect(new Set(digests).size).toBe(digests.length); // digests of different documents
  });

  it.each(vectors.inputs)("a publisher's manifest: $id", ({ app, status, code }) => {
    // The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
    const refused = Object.hasOwn(app, "release_artifacts");
    expect({ status, code }).toEqual(
      refused ? { status: 422, code: "invalid_manifest" } : { status: 201, code: undefined },
    );
    expect(() => fromJson(proto.CreateSubmissionRequestSchema, { app })).not.toThrow();
  });

  it("has a fixed URL for every object", () => {
    const got = vectors.releases.flatMap((release) =>
      release.platforms.map((platform) => ({
        release_id: release.release_id,
        platform: platform.platform,
        urls: urlsOf(platform, bindingFor(release.release_id).artifactBaseUrl),
      })),
    );
    expect(got).toEqual(vectors.urls);
  });

  it.each(vectors.base_urls)("artifact_base_url: $id", ({ url, valid }) => {
    expect(baseURLRE.test(url)).toBe(valid);
  });

  it.each(vectors.installs)("install: $id", (x) => {
    const binding = x.binding ? fromJson(proto.ReleaseArtifactBindingSchema, x.binding) : bindingFor(x.release_id);
    const registry = new Map((x.cached ?? []).map((digest) => [digest, blobTexts.get(digest)!]));
    expect([...registry.values()]).not.toContain(undefined);
    const { fetched, pushed, result } = install(
      binding,
      x.platform,
      registry,
      (url) => x.changed?.[url] ?? storage.get(url) ?? { status: 404, text: "" },
    );
    expect({ fetched, result }).toEqual({ fetched: x.fetched, result: x.result });
    expect(fetched).toEqual(expect.arrayContaining(Object.keys(x.changed ?? {})));
    if (result !== "installed") {
      expect(pushed).toEqual([]);
      return;
    }
    // Everything that it fetched, and the manifest last.
    expect(pushed).toHaveLength(fetched.length);
    expect(urlOf(binding.artifactBaseUrl, "manifests", pushed.at(-1)!)).toBe(fetched[0]);
  });

  it.each(vectors.delistings)("delisting: $id", ({ published, delisted, deleted_manifests, kept_blobs }) => {
    const base = bindings[0]!.artifactBaseUrl;
    expect(published).toHaveProperty(delisted);
    const images = Object.entries(published).filter(([id]) => id !== delisted);
    const kept = new Set(images.flatMap(([, image]) => releaseFor(image).platforms.flatMap((p) => urlsOf(p, base))));
    const manifests = releaseFor(published[delisted]!).platforms.map((p) => urlsOf(p, base)[0]!);
    expect(manifests.filter((url) => !kept.has(url))).toEqual(deleted_manifests);
    expect([...kept].filter((url) => url.startsWith(`${base}/blobs/`)).sort()).toEqual(kept_blobs);
  });
});
