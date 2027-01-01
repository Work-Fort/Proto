import { equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_decision_cards.json", import.meta.url), "utf8"),
) as {
  messages: { id: string; type: string; body: JsonValue }[];
  outcome_updates: { id: string; before: JsonValue; request: JsonValue; after: JsonValue }[];
  fields: Record<string, Record<string, number>>;
};

const schemas: Record<string, DescMessage> = {
  PromptHeader: proto.PromptHeaderSchema,
  PromptStep: proto.PromptStepSchema,
  PromptOutcome: proto.PromptOutcomeSchema,
  QuestionOption: proto.QuestionOptionSchema,
  AskQuestionRequest: proto.AskQuestionRequestSchema,
  QuestionPrompt: proto.QuestionPromptSchema,
  AnswerQuestionRequest: proto.AnswerQuestionRequestSchema,
  ResolveQuestionRequest: proto.ResolveQuestionRequestSchema,
  QuestionAnswer: proto.QuestionAnswerSchema,
  UpdatePromptOutcomeRequest: proto.UpdatePromptOutcomeRequestSchema,
  UpdatePromptOutcomeResponse: proto.UpdatePromptOutcomeResponseSchema,
  QuestionClosed: proto.QuestionClosedSchema,
  PromptOutcomeUpdated: proto.PromptOutcomeUpdatedSchema,
  A2UIResponded: proto.A2UIRespondedSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("decision cards", () => {
  it.each(vectors.messages)("$id", ({ type, body }) => {
    const schema = schemaOf(type);
    const message = fromJson(schema, body);
    expect(proto.toWireJson(schema, message)).toEqual(body);
    expect(fromBinary(schema, toBinary(schema, message))).toEqual(message);
  });

  it("have a case and the agreed field numbers", () => {
    expect(Object.keys(vectors.fields).sort()).toEqual(Object.keys(schemas).sort());
    expect(new Set(vectors.messages.map((m) => m.type))).toEqual(new Set(Object.keys(schemas)));
    for (const [type, numbers] of Object.entries(vectors.fields)) {
      const fields = Object.fromEntries(schemaOf(type).fields.map((f) => [f.name, f.number]));
      expect(fields, type).toMatchObject(numbers);
    }
  });

  it("keep a note apart from a free-text answer", () => {
    const schema = proto.AnswerQuestionRequestSchema;
    const note = fromJson(schema, { choices: ["B"], note: "n" });
    expect(note.note).toBe("n");
    expect(note.otherText).toBeUndefined();
    const text = fromJson(schema, { other_text: "o" });
    expect(text.note).toBe("");
    expect(text.otherText).toBe("o");
  });

  it.each(vectors.outcome_updates)("update only the outcome: $id", ({ before, request, after }) => {
    const answer = fromJson(proto.QuestionAnswerSchema, before);
    const update = fromJson(proto.UpdatePromptOutcomeRequestSchema, request);
    expect(update.outcome).toBeDefined();
    expect([0n, answer.id]).toContain(update.responseId);
    answer.outcome = update.outcome;
    expect(equals(proto.QuestionAnswerSchema, answer, fromJson(proto.QuestionAnswerSchema, after))).toBe(true);
  });
});
