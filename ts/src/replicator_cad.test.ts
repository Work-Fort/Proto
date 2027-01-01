import { fromBinary, fromJson, ScalarType, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Case {
  id: string;
  type: string;
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_cad_v1.json", import.meta.url), "utf8"),
) as {
  // The keys of every object in args and result are sorted, so that the binary is the
  // same in each language.
  messages: (Case & { binary_hex: string; result_kind?: string })[];
  accepted: (Case & { canonical: JsonValue })[];
  invalid: Case[];
  /** Number, name and type of each field. */
  fields: Record<string, string[]>;
  redacted: string[];
};

const schemas: Record<string, DescMessage> = {
  StartCADDesignRequest: proto.StartCADDesignRequestSchema,
  CADDesign: proto.CADDesignSchema,
  BindCADDesignRequest: proto.BindCADDesignRequestSchema,
  CADDocument: proto.CADDocumentSchema,
  CADStepRequest: proto.CADStepRequestSchema,
  CADStepResult: proto.CADStepResultSchema,
  CADTakeover: proto.CADTakeoverSchema,
  CADGenerationRequest: proto.CADGenerationRequestSchema,
  CADCheckpoint: proto.CADCheckpointSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("TestCADWireRoundTrip", () => {
  it.each(vectors.messages)("$type, $id", ({ type, body, binary_hex, result_kind }) => {
    const schema = schemaOf(type);
    const binary = toBinary(schema, fromJson(schema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    expect(proto.toWireJson(schema, fromBinary(schema, binary))).toEqual(body);
    if (type === "CADStepResult") {
      const { result } = fromBinary(proto.CADStepResultSchema, binary);
      expect(result?.kind.case).toBe(result_kind?.replace("_value", "Value"));
    }
  });

  it("has a vector for every message", () => {
    expect(new Set(vectors.messages.map((c) => c.type))).toEqual(new Set(Object.keys(vectors.fields)));
  });

  it.each(vectors.accepted)("accepts $id", ({ type, body, canonical }) => {
    const schema = schemaOf(type);
    expect(proto.toWireJson(schema, fromJson(schema, body))).toEqual(canonical);
  });

  it.each(vectors.invalid)("never $id", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(() => fromJson(schema, body)).toThrow();
  });

  it("reads generation and step as bigint", () => {
    const step = fromJson(proto.CADStepRequestSchema, { generation: "9007199254740993", step: "9007199254740995" });
    expect([step.generation, step.step]).toEqual([9007199254740993n, 9007199254740995n]);
  });
});

it("has only the known fields in cad.proto, and only the page token is a secret", () => {
  const file = proto.file_workfort_replicator_v1_cad;
  expect(file.services).toEqual([]);
  expect(file.enums).toEqual([]);
  const typeOf = (f: DescMessage["fields"][number]) => {
    if (f.fieldKind === "scalar") return ScalarType[f.scalar].toLowerCase();
    return f.fieldKind === "message" ? f.message.typeName : f.fieldKind;
  };
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => `${f.number} ${f.name} ${typeOf(f)}`)])),
  ).toEqual(vectors.fields);
  expect(
    file.messages.flatMap((m) => m.fields.filter((f) => f.proto.options?.debugRedact).map((f) => `${m.name}.${f.name}`)),
  ).toEqual(vectors.redacted);
});
