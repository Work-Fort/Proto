import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_service_card.json", import.meta.url), "utf8"),
) as {
  messages: { id: string; type: string; card: string | null; body: JsonValue }[];
  fields: Record<string, Record<string, number>>;
};

const schemas: Record<string, DescMessage> = {
  ServiceCard: proto.ServiceCardSchema,
  ServiceCardActor: proto.ServiceCardActorSchema,
  ServiceCardNotice: proto.ServiceCardNoticeSchema,
  ServiceCardItem: proto.ServiceCardItemSchema,
  ServiceCardLink: proto.ServiceCardLinkSchema,
  SendMessageRequest: proto.SendMessageRequestSchema,
  ChannelMessage: proto.ChannelMessageSchema,
  NewMessage: proto.NewMessageSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("service cards", () => {
  it.each(vectors.messages)("$id", ({ type, card, body }) => {
    const schema = schemaOf(type);
    const message = fromJson(schema, body);
    expect(proto.toWireJson(schema, message)).toEqual(body);
    const back = fromBinary(schema, toBinary(schema, message));
    expect(back).toEqual(message);
    const { body: text, serviceCard } = back as unknown as { body: string; serviceCard?: proto.ServiceCard };
    expect(text).not.toBe("");
    expect(serviceCard?.layout ?? null).toBe(card);
  });

  it("have a case for each layout and for none", () => {
    expect(new Set(vectors.messages.map((m) => m.card))).toEqual(new Set(["full", "comment", "slim", null]));
  });

  it("have the agreed field numbers", () => {
    expect(Object.keys(vectors.fields).sort()).toEqual(Object.keys(schemas).sort());
    for (const [type, numbers] of Object.entries(vectors.fields)) {
      const fields = Object.fromEntries(schemaOf(type).fields.map((f) => [f.name, f.number]));
      if (type.startsWith("ServiceCard")) expect(fields, type).toEqual(numbers);
      else expect(fields, type).toMatchObject(numbers);
    }
  });
});
