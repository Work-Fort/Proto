import { fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Body {
  id: string;
  type?: string;
  body: JsonObject;
}
interface Vectors {
  manifest_keys: Record<"workflow" | "author" | "preview_asset", string[]>;
  armory_keys: Record<"workflow" | "preview_asset", string[]>;
  entries: {
    id: string;
    same_as?: string;
    same?: boolean;
    published: JsonObject;
    canonical: string;
    entry_digest: string;
  }[];
  catalogs: Body[];
  responses: Body[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_workflows_v1.json", import.meta.url), "utf8"),
) as Vectors;

/** RFC 8785: JSON.stringify already writes strings and numbers so, and sort() compares UTF-16 code units. */
function jcs(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(jcs).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const members = Object.keys(value).sort();
  return `{${members.map((key) => `${JSON.stringify(key)}:${jcs(value[key] as JsonValue)}`).join(",")}}`;
}

const pick = (value: JsonObject, keys: string[]): JsonObject =>
  Object.fromEntries(
    Object.entries(value).filter(([key, member]) => keys.includes(key) && !(Array.isArray(member) && member.length === 0)),
  );

/** The input of entry_digest for a workflow written as in catalog.json. */
function canonicalWorkflow(workflow: JsonObject): string {
  const picked = pick(workflow, vectors.manifest_keys.workflow);
  if (Array.isArray(picked.preview_assets)) {
    picked.preview_assets = picked.preview_assets.map((asset) =>
      pick(asset as JsonObject, vectors.manifest_keys.preview_asset),
    );
  }
  return jcs(picked);
}

const digestOf = (text: string) => `sha256:${createHash("sha256").update(text, "utf8").digest("hex")}`;

/** Reads a body, refusing unknown keys, and writes it as Armory does (catalog.proto). */
function rewrite(schema: DescMessage, body: JsonValue): JsonObject {
  const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  return toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true }) as JsonObject;
}

describe("CatalogWorkflow.entry_digest", () => {
  it.each(vectors.entries)("$id", ({ same_as, same, published, canonical, entry_digest }) => {
    expect(canonicalWorkflow(published)).toBe(canonical);
    const written = rewrite(proto.CatalogWorkflowSchema, published);
    expect(written).toEqual({ tags: [], preview_assets: [], ...published });
    expect(canonicalWorkflow(written)).toBe(canonical);
    expect(digestOf(canonical)).toBe(entry_digest);
    expect(published.entry_digest).toBe(entry_digest);
    if (same_as !== undefined) {
      const other = vectors.entries.find(({ id }) => id === same_as)!;
      expect(entry_digest === other.entry_digest).toBe(same);
    }
  });

  it("covers every field that Armory doesn't write itself", () => {
    const { manifest_keys, armory_keys } = vectors;
    const expected: [DescMessage, string[]][] = [
      [proto.CatalogWorkflowSchema, [...manifest_keys.workflow, ...armory_keys.workflow]],
      [proto.CatalogAuthorSchema, manifest_keys.author],
      [proto.CatalogPreviewAssetSchema, [...manifest_keys.preview_asset, ...armory_keys.preview_asset]],
    ];
    for (const [schema, keys] of expected) {
      expect(schema.fields.map((field) => field.name).sort()).toEqual([...keys].sort());
    }
  });
});

describe("Catalog.workflows", () => {
  const body = (id: string) => vectors.catalogs.find((catalog) => catalog.id === id)!.body;

  it.each(vectors.catalogs)("$id", ({ body }) => {
    expect(rewrite(proto.CatalogSchema, body)).toEqual({ workflows: [], ...body });
    expect(body.schema_version).toBe(1);
    for (const app of body.apps as JsonObject[]) expect(app.container).toBeDefined();
    for (const workflow of (body.workflows ?? []) as JsonObject[]) {
      expect(workflow.entry_digest).toBe(digestOf(canonicalWorkflow(workflow)));
    }
  });

  it("changes nothing for a reader that knows only apps", () => {
    expect(body("both").apps).toEqual(body("before-workflows").apps);
    expect(body("apps-only").apps).toEqual(body("before-workflows").apps);
    expect(body("workflows-only").apps).toEqual([]);
  });
});

describe("the public API", () => {
  const schemas: Record<string, DescMessage> = Object.fromEntries(
    [proto.ListCatalogWorkflowsResponseSchema, proto.GetCatalogWorkflowResponseSchema].map((schema) => [
      schema.typeName,
      schema,
    ]),
  );
  const published = new Map(vectors.entries.slice(0, 2).map((entry) => [entry.published.id, entry.published]));

  it.each(vectors.responses)("$id", ({ type, body }) => {
    expect(rewrite(schemas[type!]!, body)).toEqual(body);
    const rows = (body.items ?? [body.workflow]) as { workflow: JsonObject }[];
    for (const { workflow } of rows) expect(workflow).toEqual(published.get(workflow.id as string));
  });
});
