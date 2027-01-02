import { fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Body {
  id: string;
  type: string;
  body: JsonObject;
}
interface Vectors {
  manifest_keys: Record<"app" | "author" | "command" | "container" | "volume" | "env", string[]>;
  armory_keys: string[];
  entries: { id: string; same_as_base?: boolean; published: JsonObject; canonical: string; entry_digest: string }[];
  inputs: { id: string; request: string; app: JsonObject; status: number; code?: string }[];
  responses: Body[];
  responses_without: Body[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_catalog_entry_v1.json", import.meta.url), "utf8"),
) as Vectors;

/** RFC 8785: JSON.stringify already writes strings and numbers so, and sort() compares UTF-16 code units. */
function jcs(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(jcs).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const members = Object.keys(value).sort();
  return `{${members.map((key) => `${JSON.stringify(key)}:${jcs(value[key] as JsonValue)}`).join(",")}}`;
}

/**
 * The input of entry_digest for an app written as in catalog.json. An empty tags is left out, so that apps
 * without tags keep the digest from before the field.
 */
const canonicalEntry = (app: JsonObject) =>
  jcs(
    Object.fromEntries(
      Object.entries(app).filter(
        ([key, value]) =>
          vectors.manifest_keys.app.includes(key) && !(key === "tags" && Array.isArray(value) && value.length === 0),
      ),
    ),
  );

const digestOf = (text: string) => `sha256:${createHash("sha256").update(text, "utf8").digest("hex")}`;

/** Reads a body, refusing unknown keys, and writes it as Armory does (catalog.proto). */
function rewrite(schema: DescMessage, body: JsonValue): JsonObject {
  const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  return toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true }) as JsonObject;
}

const schemas: Record<string, DescMessage> = Object.fromEntries(
  [
    proto.CatalogSchema,
    proto.ListAppsResponseSchema,
    proto.GetAppResponseSchema,
    proto.SubmissionResponseSchema,
    proto.GetAdminSubmissionResponseSchema,
  ].map((schema) => [schema.typeName, schema]),
);
const schemaOf = (type: string) => {
  const schema = schemas[type];
  if (!schema) throw new Error(`unknown type ${type}`);
  return schema;
};

/** The apps anywhere in a body: the objects with a container. */
function appsIn(value: JsonValue | undefined): JsonObject[] {
  if (value === null || typeof value !== "object") return [];
  if (Array.isArray(value)) return value.flatMap(appsIn);
  return "container" in value ? [value] : Object.values(value).flatMap(appsIn);
}

describe("CatalogApp.entry_digest", () => {
  const base = vectors.entries[0];

  it.each(vectors.entries)("$id", ({ id, same_as_base, published, canonical, entry_digest }) => {
    // The same from the JSON as served and from the message.
    expect(canonicalEntry(published)).toBe(canonical);
    expect(rewrite(proto.CatalogAppSchema, published)).toEqual({ tags: [], ...published }); // absent from an older Armory
    expect(canonicalEntry(rewrite(proto.CatalogAppSchema, published))).toBe(canonical);
    expect(digestOf(canonical)).toBe(entry_digest);
    expect(entry_digest).toMatch(/^sha256:[0-9a-f]{64}$/);
    const app = fromJson(proto.CatalogAppSchema, published);
    expect(app.entryDigest).toBe(entry_digest);
    expect(app.container?.image.endsWith(entry_digest)).toBe(false);
    if (id !== "base") expect(entry_digest === base?.entry_digest).toBe(same_as_base);
  });

  it("leaves out empty tags and covers every change to others", () => {
    const beforeTags = "sha256:ad42a3358a79ca721788ab9a793c95d88222b65ac5d0d258309b8a0f805b02dc";
    const cases: [string, string[] | undefined][] = [
      ["base", []],
      ["tags-absent", undefined],
      ["tags", ["chat", "matrix", "self-hosted"]],
      ["tags-reordered", ["matrix", "chat", "self-hosted"]],
      ["tags-changed", ["chat", "matrix", "federated"]],
    ];
    const digests = cases.map(([id, tags]) => {
      const published = vectors.entries.find((entry) => entry.id === id)!.published;
      expect(published.tags).toEqual(tags);
      const app = rewrite(proto.CatalogAppSchema, published);
      expect(app.tags).toEqual(tags ?? []);
      expect(fromJson(proto.CatalogAppSchema, app).tags).toEqual(tags ?? []);
      return digestOf(canonicalEntry(app));
    });
    expect(digests.slice(0, 2)).toEqual([beforeTags, beforeTags]);
    expect(new Set(digests).size).toBe(4);
  });

  it("covers every field that Armory doesn't write itself", () => {
    const { app, author, command, container, volume, env } = vectors.manifest_keys;
    const expected: [DescMessage, string[]][] = [
      [proto.CatalogAppSchema, [...app, ...vectors.armory_keys]],
      [proto.CatalogAuthorSchema, author],
      [proto.CatalogCommandSchema, command],
      [proto.CatalogContainerSchema, container],
      [proto.CatalogVolumeSchema, volume],
      [proto.CatalogEnvVarSchema, env],
    ];
    for (const [schema, keys] of expected) {
      expect(schema.fields.map((field) => field.name).sort()).toEqual([...keys].sort());
    }
  });

  it.each(vectors.inputs)("a publisher's manifest: $id", ({ request, app, status, code }) => {
    const update = request === "UpdateSubmissionRequest";
    // The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
    const refused = vectors.armory_keys.some((key) => Object.hasOwn(app, key));
    expect({ status, code }).toEqual(
      refused ? { status: 422, code: "invalid_manifest" } : { status: update ? 200 : 201, code: undefined },
    );
    const schema = update ? proto.UpdateSubmissionRequestSchema : proto.CreateSubmissionRequestSchema;
    expect(() => fromJson<DescMessage>(schema, { app })).not.toThrow();
  });

  it("is the same on every public route, after a verification too", () => {
    const digests = Object.fromEntries(
      vectors.responses.map(({ id, type, body }) => {
        expect(rewrite(schemaOf(type), body)).toEqual(body);
        const apps = appsIn(body);
        for (const app of apps) expect(app.entry_digest).toBe(digestOf(canonicalEntry(app)));
        return [id, apps.map((app) => app.entry_digest)];
      }),
    );
    expect(digests.catalog).toHaveLength(2);
    expect(digests["catalog-later"]).toEqual(digests.catalog);
    expect(digests["list-apps"]).toEqual(digests.catalog);
    expect(digests["get-app"]).toEqual(digests.catalog?.slice(0, 1));
  });

  it.each(vectors.responses_without)("is absent in $id", ({ type, body }) => {
    const apps = appsIn(rewrite(schemaOf(type), body));
    expect(apps).not.toHaveLength(0);
    for (const app of apps) {
      expect(app).not.toHaveProperty("entry_digest");
      expect(app).not.toHaveProperty("verification");
      expect(app).not.toHaveProperty("security_scan");
      expect(app).not.toHaveProperty("release_artifacts");
    }
  });
});
