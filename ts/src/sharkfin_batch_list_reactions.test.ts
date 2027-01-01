import { create, fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_batch_list_reactions.json", import.meta.url), "utf8"),
) as {
  requests: { id: string; body: JsonValue; distinct: string[] }[];
  id_counts: { id: string; count: number; same: boolean; status: number }[];
  invalid_requests: { id: string; body: JsonValue }[];
  responses: { id: string; body: JsonValue }[];
  reads: { id: string; message_ids: string[]; messages: Record<string, boolean>; answered: string[] }[];
};

const requestSchema = proto.BatchListReactionsRequestSchema;
const responseSchema = proto.BatchListReactionsResponseSchema;

/** Applies the rules of BatchListReactionsRequest and returns each ID once, sorted. */
function distinctMessageIds(request: proto.BatchListReactionsRequest): string[] {
  const ids = request.messageIds;
  if (ids.length > 100) throw new Error(`${ids.length} message IDs`);
  if (ids.some((id) => id <= 0n)) throw new Error("a message ID isn't positive");
  return [...new Set(ids)].sort((a, b) => (a < b ? -1 : 1)).map(String);
}

describe("batch reaction requests", () => {
  it.each(vectors.requests)("$id", ({ body, distinct }) => {
    const request = fromJson(requestSchema, body);
    expect(proto.toWireJson(requestSchema, request)).toEqual(body);
    expect(fromBinary(requestSchema, toBinary(requestSchema, request))).toEqual(request);
    expect(distinctMessageIds(request)).toEqual(distinct);
  });

  it.each(vectors.id_counts)("$id", ({ count, same, status }) => {
    const messageIds = Array.from({ length: count }, (_, i) => (same ? 1n : BigInt(i + 1)));
    const read = () => distinctMessageIds(create(requestSchema, { messageIds }));
    if (status === 200) expect(read()).toHaveLength(count);
    else expect(read).toThrow();
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ body }) => {
    expect(() => distinctMessageIds(fromJson(requestSchema, body))).toThrow();
  });
});

describe("batch reaction responses", () => {
  it.each(vectors.responses)("$id", ({ body }) => {
    const response = fromJson(responseSchema, body);
    expect(proto.toWireJson(responseSchema, response)).toEqual(body);
    expect(fromBinary(responseSchema, toBinary(responseSchema, response))).toEqual(response);
    for (const message of response.messages) {
      expect(message.messageId).not.toBe(0n);
      expect(message.seq).not.toBe(0n);
      expect(message.channel).not.toBe("");
      expect(message.channelUuid).not.toBe("");
    }
  });
});

it.each(vectors.reads)("batch reaction read: $id", ({ message_ids, messages, answered }) => {
  expect([...new Set(message_ids)].filter((id) => messages[id])).toEqual(answered);
});

it("has the agreed fields", () => {
  const fields = (schema: typeof requestSchema | typeof responseSchema) => schema.fields.map((f) => [f.number, f.name]);
  expect(fields(requestSchema)).toEqual([[1, "message_ids"]]);
  expect(fields(responseSchema)).toEqual([[1, "messages"]]);
});
