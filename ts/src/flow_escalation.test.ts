import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Body {
  id: string;
  body: JsonValue;
}

interface Step {
  id: string;
  kind: "trigger" | "cancel" | "receipt" | "acknowledge";
  request?: JsonValue;
  status?: number;
  response?: JsonValue;
  episode?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_escalation_v1.json", import.meta.url), "utf8"),
) as {
  enums: Record<string, Record<string, number>>;
  max_chars: Record<string, number>;
  max_key_bytes: number;
  commands: Body[];
  steps: Step[];
  lists: Body[];
  texts: { id: string; field: string; text: string; repeat?: number; valid: boolean }[];
};

/** Reads the body through JSON and binary, and checks that it is written the same. */
function read<T extends DescMessage>(schema: T, body: JsonValue | undefined): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body!)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

describe("escalation vectors", () => {
  it.each([
    proto.EscalationEpisodeStateSchema,
    proto.EscalationCommandKindSchema,
    proto.EscalationReceiptOutcomeSchema,
  ])("enum $name", (schema) => {
    expect(Object.fromEntries(schema.values.map((v) => [v.name, v.number]))).toEqual(vectors.enums[schema.name]);
  });

  it.each(vectors.commands)("command $id", ({ body }) => {
    const msg = read(proto.EscalationAdapterCommandSchema, body);
    expect(msg.command).not.toBe(proto.EscalationCommandKind.UNSPECIFIED);
    expect(msg.episodeGeneration.toString()).toBe((body as { episode_generation: string }).episode_generation);
  });

  it.each(vectors.steps)("$kind: $id", ({ kind, request, status, response, episode }) => {
    if (kind === "trigger" || kind === "cancel") {
      const active = read(proto.EscalationEpisodeSchema, episode).state === proto.EscalationEpisodeState.ACTIVE;
      expect(active).toBe(kind === "trigger");
      return;
    }
    expect(response !== undefined).toBe(status === 200);
    if (kind === "receipt") {
      const receipt = read(proto.RecordEscalationReceiptRequestSchema, request);
      if (response === undefined) return;
      const answer = read(proto.RecordEscalationReceiptResponseSchema, response);
      expect(answer.episode?.episodeGeneration).toBe(receipt.episodeGeneration);
      expect(answer.episode?.lastReceiptOutcome).toBe(receipt.outcome);
      expect(answer.episode?.closedAt).toBeDefined();
    } else {
      const { episodeId } = read(proto.AcknowledgeWorkItemEscalationRequestSchema, request);
      if (response === undefined) return;
      const answer = read(proto.EscalationEpisodeSchema, response);
      expect(answer.id).toBe(episodeId);
      expect(answer.state).toBe(proto.EscalationEpisodeState.ACKNOWLEDGED);
    }
  });

  it.each(vectors.lists)("list $id", ({ body }) => {
    read(proto.ListWorkItemEscalationsResponseSchema, body);
  });

  it.each(vectors.texts)("text $id", ({ field, text, repeat, valid }) => {
    const value = text.repeat(repeat ?? 1);
    const fits =
      field === "idempotency_key"
        ? Buffer.byteLength(value) <= vectors.max_key_bytes
        : [...value].length <= vectors.max_chars[field]!;
    const required = field === "idempotency_key" || field === "summary";
    expect(fits && !/\p{Cc}/u.test(value) && !(required && value === "")).toBe(valid);
  });
});
