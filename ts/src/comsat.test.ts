import { equals, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Body {
  id: string;
  type: string;
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/comsat_v1.json", import.meta.url), "utf8"),
) as {
  messages: Body[];
  refused_bodies: Body[];
  enums: Record<string, Record<string, number>>;
  redacted_fields: string[];
  request_only_fields: string[];
};

const files = [
  proto.file_workfort_comsat_v1_connection,
  proto.file_workfort_comsat_v1_phone_number,
  proto.file_workfort_comsat_v1_schedule,
  proto.file_workfort_comsat_v1_directory,
  proto.file_workfort_comsat_v1_call_flow,
  proto.file_workfort_comsat_v1_call,
  proto.file_workfort_comsat_v1_escalation,
  proto.file_workfort_comsat_v1_preferences,
];
const messages = files.flatMap((f) => f.messages);
const fields = messages.flatMap((m) => m.fields.map((field) => ({ message: m.name, field })));

function schemaOf(type: string): DescMessage {
  const schema = messages.find((m) => m.typeName === type);
  if (schema === undefined) throw new Error(`no message ${type}`);
  return schema;
}

describe("Comsat", () => {
  // Two packages with the same name would both drop out of `export *`.
  // Flow has these names, so here they have a prefix.
  const prefixed = ["Schedule", "ListSchedulesResponse", "EscalationEpisode"];

  it("exports every message and enum", () => {
    const exported = proto as unknown as Record<string, unknown>;
    for (const desc of [...messages, ...files.flatMap((f) => f.enums)]) {
      const name = prefixed.includes(desc.name) ? `Comsat${desc.name}` : desc.name;
      expect(exported[`${name}Schema`], desc.typeName).toBe(desc);
    }
    expect(proto.ScheduleSchema.typeName).toBe("workfort.flow.v1.Schedule");
    expect(proto.ListSchedulesResponseSchema.typeName).toBe("workfort.flow.v1.ListSchedulesResponse");
    expect(proto.EscalationEpisodeSchema.typeName).toBe("workfort.flow.v1.EscalationEpisode");
  });

  it.each(vectors.messages)("keeps $id", ({ type, body }) => {
    const schema = schemaOf(type);
    const msg = fromJson(schema, body);
    expect(proto.toWireJson(schema, msg)).toEqual(body);
    expect(equals(schema, fromBinary(schema, toBinary(schema, msg)), msg)).toBe(true);
  });

  it.each(vectors.refused_bodies)("refuses $id", ({ type, body }) => {
    expect(() => fromJson(schemaOf(type), body)).toThrow();
  });

  it("has the known enum values", () => {
    expect(
      Object.fromEntries(
        files.flatMap((f) => f.enums).map((e) => [e.name, Object.fromEntries(e.values.map((v) => [v.name, v.number]))]),
      ),
    ).toEqual(vectors.enums);
    expect(proto.ConnectionMode.MANAGED).toBe(2);
    expect(proto.VoiceCallOutcome.ANSWERED).toBe(1);
  });

  it("redacts the secrets, the transcript and the playback link", () => {
    const redacted = fields.filter(({ field }) => field.proto.options?.debugRedact).map(({ message, field }) => `${message}.${field.name}`);
    expect(redacted.sort()).toEqual(vectors.redacted_fields);
  });

  it("has secrets only in requests", () => {
    const holders = fields.filter(({ field }) => vectors.request_only_fields.includes(field.name));
    expect(holders.length).toBeGreaterThan(0);
    expect(holders.filter(({ message }) => !message.endsWith("Request"))).toEqual([]);
  });
});
