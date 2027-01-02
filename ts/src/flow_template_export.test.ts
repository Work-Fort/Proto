import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ExportTemplateRequestSchema,
  ExportTemplateResponseSchema,
  ExportTextFindingKind,
  WorkflowBundleSchema,
  toWireJson,
} from "./index.js";

interface Vectors {
  max_bundle_bytes: number;
  fort: { ids: string[]; names: string[]; work_items: string[] };
  requests: { id: string; body: JsonObject; status: number; code?: string }[];
  responses: { id: string; body: JsonObject }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_template_export_v1.json", import.meta.url), "utf8"),
) as Vectors;

/** The value at a location such as "steps[0].timed_wake.prompt". */
const valueAt = (root: JsonValue, location: string) =>
  location.match(/[^.[\]]+/g)!.reduce<JsonValue | undefined>((at, key) => (at as JsonObject | undefined)?.[key], root);

describe("POST /v1/templates/{id}/export", () => {
  it.each(vectors.requests)("$id", ({ body, code }) => {
    if (Object.keys(body).some((key) => !ExportTemplateRequestSchema.fields.some((field) => field.name === key))) {
      expect(code).toBe("invalid_request");
      expect(() => fromJson(ExportTemplateRequestSchema, body)).toThrow();
      return;
    }
    const request = fromJson(ExportTemplateRequestSchema, body);
    const again = fromBinary(ExportTemplateRequestSchema, toBinary(ExportTemplateRequestSchema, request));
    expect(toWireJson(ExportTemplateRequestSchema, again)).toEqual(body);
  });

  it.each(vectors.responses)("answers $id", ({ body }) => {
    const response = fromJson(ExportTemplateResponseSchema, body);
    const again = fromBinary(ExportTemplateResponseSchema, toBinary(ExportTemplateResponseSchema, response));
    expect(toWireJson(ExportTemplateResponseSchema, again)).toEqual(body);

    // The text and the message are the same bundle.
    const text = response.canonicalBundle;
    expect(toWireJson(WorkflowBundleSchema, response.bundle!)).toEqual(JSON.parse(text));
    expect(Buffer.byteLength(text)).toBeLessThanOrEqual(vectors.max_bundle_bytes);
    expect(response.bundle!.previewScreens).not.toEqual([]);

    const { ids, names, work_items } = vectors.fort;
    for (const value of [...ids, ...work_items]) expect(JSON.stringify(body)).not.toContain(value);
    for (const value of names) expect(JSON.stringify(body["left_out"])).not.toContain(value);
    for (const { location, matchedText, kind, excerpt } of response.findings) {
      expect(valueAt(body["bundle"]!, location)).toContain(matchedText);
      expect(excerpt).toContain(matchedText);
      expect(kind).not.toBe(ExportTextFindingKind.UNSPECIFIED);
    }
  });

  it("has no name of the Fort once all are replaced", () => {
    const { canonicalBundle, findings } = fromJson(
      ExportTemplateResponseSchema,
      vectors.responses.find(({ id }) => id === "replaced")!.body,
    );
    expect(findings).toEqual([]);
    for (const name of vectors.fort.names) expect(canonicalBundle).not.toContain(name);
  });
});
