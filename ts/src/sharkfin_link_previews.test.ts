import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_link_previews.json", import.meta.url), "utf8"),
) as {
  messages: { id: string; type: string; body: JsonValue }[];
  frames: { type: string; d: JsonValue }[];
  fields: Record<string, Record<string, number>>;
};

const schemas: Record<string, DescMessage> = {
  LinkPreview: proto.LinkPreviewSchema,
  ChannelMessage: proto.ChannelMessageSchema,
  NewMessage: proto.NewMessageSchema,
  MessageLinkPreviewsUpdated: proto.MessageLinkPreviewsUpdatedSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("link previews", () => {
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

  it.each(vectors.frames)("are updated by an event", ({ type, d }) => {
    expect(type).toBe("message.link_previews");
    const schema = proto.MessageLinkPreviewsUpdatedSchema;
    expect(proto.toWireJson(schema, fromJson(schema, d))).toEqual(d);
  });
});
