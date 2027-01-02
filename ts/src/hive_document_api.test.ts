import { create, fromBinary, fromJsonString, toBinary } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  BasePromptSchema,
  DocumentRecordSchema,
  ListDocumentAttachmentsResponseSchema,
  ListDocumentRevisionsResponseSchema,
  MemoryCountsSchema,
  SetMemoryMarksRequestSchema,
  UpdateBasePromptRequestSchema,
  UpdateRoleRequestSchema,
  WriteDocumentRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}.json`, import.meta.url), "utf8");

describe("Hive's document, memory, role and base prompt endpoints", () => {
  it.each([
    ["document_record", DocumentRecordSchema],
    ["write_document_request", WriteDocumentRequestSchema],
    ["list_document_revisions_response", ListDocumentRevisionsResponseSchema],
    ["list_document_attachments_response", ListDocumentAttachmentsResponseSchema],
    ["memory_counts", MemoryCountsSchema],
    ["set_memory_marks_request", SetMemoryMarksRequestSchema],
    ["update_base_prompt_request", UpdateBasePromptRequestSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's PascalCase keys", () => {
    const doc = fromWireJson(DocumentRecordSchema, {
      ID: "doc_1",
      TeamID: "tm_1",
      PromotedFrom: [{ document_id: "doc_2", level: "agent", owner_id: "agt_1" }],
    });
    expect(toWireJson(DocumentRecordSchema, doc)).toEqual({
      id: "doc_1",
      team_id: "tm_1",
      promoted_from: [{ document_id: "doc_2", level: "agent", owner_id: "agt_1" }],
    });
  });

  it("tells missing marks from cleared ones", () => {
    expect(fromWireJson(SetMemoryMarksRequestSchema, {}).promotedFrom).toBeUndefined();
    const cleared = { given_by: "", promoted_from: [] };
    expect(toWireJson(SetMemoryMarksRequestSchema, fromWireJson(SetMemoryMarksRequestSchema, cleared))).toEqual(cleared);
  });

  it("sends an empty parent role", () => {
    const body = { name: "dev", parent_id: "" };
    expect(toWireJson(UpdateRoleRequestSchema, fromWireJson(UpdateRoleRequestSchema, body))).toEqual(body);
  });

  it("round-trips the revision of a document", () => {
    const doc = fromWireJson(DocumentRecordSchema, { ID: "doc_1", Revision: 7 });
    expect(doc.revision).toBe(7);
    expect(toWireJson(DocumentRecordSchema, doc)).toEqual({ id: "doc_1", revision: 7 });
    expect(fromBinary(DocumentRecordSchema, toBinary(DocumentRecordSchema, doc))).toEqual(doc);
  });

  it("round-trips the revision and last editor of a base prompt", () => {
    const body = { id: "bp_1", revision: 3, updated_by: "alice" };
    const prompt = fromWireJson(BasePromptSchema, body);
    expect(prompt.revision).toBe(3);
    expect(prompt.updatedBy).toBe("alice");
    expect(toWireJson(BasePromptSchema, prompt)).toEqual(body);
    expect(fromBinary(BasePromptSchema, toBinary(BasePromptSchema, prompt))).toEqual(prompt);
  });

  it.each([undefined, 0, 7])("keeps base_revision %s in JSON and binary", (baseRevision) => {
    const json: Record<string, number> = baseRevision === undefined ? {} : { base_revision: baseRevision };

    const write = create(WriteDocumentRequestSchema, { baseRevision });
    expect(toWireJson(WriteDocumentRequestSchema, write)).toEqual(json);
    expect(fromWireJson(WriteDocumentRequestSchema, json).baseRevision).toBe(baseRevision);
    expect(
      fromBinary(WriteDocumentRequestSchema, toBinary(WriteDocumentRequestSchema, write)).baseRevision,
    ).toBe(baseRevision);

    const update = create(UpdateBasePromptRequestSchema, { baseRevision });
    expect(toWireJson(UpdateBasePromptRequestSchema, update)).toEqual(json);
    expect(fromWireJson(UpdateBasePromptRequestSchema, json).baseRevision).toBe(baseRevision);
    expect(
      fromBinary(UpdateBasePromptRequestSchema, toBinary(UpdateBasePromptRequestSchema, update)).baseRevision,
    ).toBe(baseRevision);
  });
});
