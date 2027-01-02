import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ImportTemplateRequestSchema,
  ImportTemplateResponseSchema,
  WorkflowBundleSchema,
  toWireJson,
  type WorkflowBundle,
} from "./index.js";

interface Vectors {
  max_bundle_bytes: number;
  bundles: { id: string; bundle: JsonObject; canonical: string; bundle_digest: string; bundle_size_bytes: number }[];
  refused_bytes: { id: string; why: string; bytes: string }[];
  invalid_bundles: { id: string; path: (string | number)[]; value?: JsonValue; location: string }[];
  requests: { id: string; body: JsonObject; status: number; code?: string }[];
  responses: { id: string; bundle: string; status: number; body: JsonObject }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_template_import_v1.json", import.meta.url), "utf8"),
) as Vectors;

/** RFC 8785: JSON.stringify already writes strings and numbers so, and sort() compares UTF-16 code units. */
function jcs(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(jcs).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const members = Object.keys(value).sort();
  return `{${members.map((key) => `${JSON.stringify(key)}:${jcs(value[key] as JsonValue)}`).join(",")}}`;
}

const canonicalBundle = (bundle: WorkflowBundle) => jcs(toWireJson(WorkflowBundleSchema, bundle) as JsonValue);

/** Reads a bundle as workflow_bundle.proto says: unknown keys refused, and only the one form. */
function readBundle(text: string): WorkflowBundle {
  const bundle = fromJson(WorkflowBundleSchema, JSON.parse(text) as JsonValue);
  if (canonicalBundle(bundle) !== text) throw new Error("not the one form of a bundle");
  return bundle;
}

const digestOf = (text: string) => `sha256:${createHash("sha256").update(text, "utf8").digest("hex")}`;

describe("WorkflowBundle", () => {
  it.each(vectors.bundles)("$id", ({ bundle, canonical, bundle_digest, bundle_size_bytes }) => {
    const message = readBundle(canonical);
    expect(jcs(bundle)).toBe(canonical);
    const again = fromBinary(WorkflowBundleSchema, toBinary(WorkflowBundleSchema, message));
    expect(canonicalBundle(again)).toBe(canonical);
    expect(digestOf(canonical)).toBe(bundle_digest);
    expect(Buffer.byteLength(canonical)).toBe(bundle_size_bytes);
    expect(bundle_size_bytes).toBeLessThanOrEqual(vectors.max_bundle_bytes);
  });

  it.each(vectors.refused_bytes)("refuses $id: $why", ({ bytes }) => {
    expect(() => readBundle(bytes)).toThrow();
  });

  it.each(vectors.invalid_bundles)("has the form of a bundle, but not its rules: $id", ({ path, value }) => {
    const bundle = structuredClone(vectors.bundles[1]!.bundle);
    const parent = path.slice(0, -1).reduce<JsonValue>((at, key) => (at as JsonObject)[key]!, bundle) as JsonObject;
    const key = path.at(-1)!;
    if (value === undefined) delete parent[key];
    else parent[key] = value;
    const text = jcs(bundle);
    expect(text).not.toBe(vectors.bundles[1]!.canonical);
    expect(() => readBundle(text)).not.toThrow();
  });
});

describe("POST /v1/templates/import", () => {
  it.each(vectors.requests)("$id", ({ body, code }) => {
    if (Object.keys(body).some((key) => !ImportTemplateRequestSchema.fields.some((field) => field.name === key))) {
      expect(code).toBe("invalid_request");
      expect(() => fromJson(ImportTemplateRequestSchema, body)).toThrow();
      return;
    }
    const request = fromJson(ImportTemplateRequestSchema, body);
    expect(toWireJson(ImportTemplateRequestSchema, request)).toEqual(body);
  });

  it.each(vectors.responses)("answers $id", ({ id, bundle, body }) => {
    const response = fromJson(ImportTemplateResponseSchema, body);
    const again = fromBinary(ImportTemplateResponseSchema, toBinary(ImportTemplateResponseSchema, response));
    expect(toWireJson(ImportTemplateResponseSchema, again)).toEqual(body);
    const imported = vectors.bundles.find((candidate) => candidate.id === bundle)!;
    expect(response.bundleDigest).toBe(imported.bundle_digest);
    expect(response.template === undefined).toBe(id.startsWith("dry-run"));
    // Everything that the workflow would say is there, in full.
    const texts = response.summary!.prompts.map((prompt) => prompt.text);
    for (const step of readBundle(imported.canonical).steps) {
      if (step.timedWake) expect(texts).toContain(step.timedWake.prompt);
    }
    // Made-up items never leave the preview.
    for (const { name, items } of readBundle(imported.canonical).previewScreens) {
      for (const text of [name, ...items.map((item) => item.title)]) {
        expect(JSON.stringify(body)).not.toContain(JSON.stringify(text));
      }
    }
  });
});
