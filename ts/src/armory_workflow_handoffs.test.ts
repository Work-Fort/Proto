import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_workflow_handoffs_v1.json", import.meta.url), "utf8"),
) as {
  base_url: string;
  token: string;
  bodies: { id: string; type: string; body: JsonObject }[];
  requests: { id: string; body: JsonObject; status: number }[];
  handoff_urls: { id: string; url: string; valid: boolean }[];
};

const schemas = new Map<string, DescMessage>(
  [
    proto.CreateWorkflowHandoffRequestSchema,
    proto.CreateWorkflowHandoffResponseSchema,
    proto.ClaimWorkflowHandoffRequestSchema,
    proto.ClaimWorkflowHandoffResponseSchema,
  ].map((schema) => [schema.typeName, schema]),
);
const bodyOf = (id: string) => vectors.bodies.find((vector) => vector.id === id)!.body;

describe("workflow handoffs", () => {
  it.each(vectors.bodies)("keeps $id", ({ type, body }) => {
    const schema = schemas.get(type)!;
    const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, message)).toEqual(body);
  });

  it("covers every message", () => {
    expect(new Set(vectors.bodies.map(({ type }) => type))).toEqual(new Set(schemas.keys()));
  });

  it("gives back the exact bundle, without the token", () => {
    const left = fromJson(proto.CreateWorkflowHandoffRequestSchema, bodyOf("create"));
    const taken = fromJson(proto.ClaimWorkflowHandoffResponseSchema, bodyOf("claimed"));
    expect(taken.bundle).toBe(left.bundle);
    expect(taken.metadata).toEqual(left.metadata);
    expect(taken.metadata?.license).toBe("Apache-2.0");
    for (const id of ["create", "claimed"]) expect(JSON.stringify(bodyOf(id))).not.toContain(vectors.token);
  });

  it("has a field for a credential only where the token is made and used", () => {
    const fields = [...schemas.values(), proto.WorkflowHandoffMetadataSchema, proto.ExportTemplateRequestSchema]
      .concat([proto.ExportTemplateResponseSchema, proto.ExportLeftOutSchema, proto.ExportTextFindingSchema])
      .flatMap((schema) => schema.fields.map((field) => `${schema.name}.${field.name}`));
    expect(fields.filter((name) => /token|secret|password|credential|cookie|session|authorization|api_key/.test(name))).toEqual([
      "CreateWorkflowHandoffResponse.handoff_token",
      "ClaimWorkflowHandoffRequest.handoff_token",
    ]);
  });

  it.each(["unknown-key", "credential-in-metadata", "open-metadata", "bundle-as-object"])("refuses %s", (id) => {
    const { body } = vectors.requests.find((request) => request.id === id)!;
    expect(() => fromJson(proto.CreateWorkflowHandoffRequestSchema, body)).toThrow();
  });

  it.each(vectors.handoff_urls)("has the token only in the fragment: $id", ({ url, valid }) => {
    expect(url === `${vectors.base_url}/submit-workflow#handoff=${vectors.token}`).toBe(valid);
    if (!valid) return;
    const { hash, search, pathname } = new URL(url);
    expect(new URLSearchParams(hash.slice(1)).get("handoff")).toBe(vectors.token);
    expect(pathname + search).toBe("/submit-workflow");
  });
});
