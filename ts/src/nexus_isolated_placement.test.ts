import {
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonValue,
} from "@bufbuild/protobuf";
import { reflect, type ReflectMessage } from "@bufbuild/protobuf/reflect";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

const { messages, capabilities, invalid_admissions, decisions, refused, unknown_numbers } = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/nexus_isolated_placement.json", import.meta.url),
    "utf8",
  ),
) as {
  messages: Vector[];
  capabilities: Omit<Vector, "type">[];
  invalid_admissions: { id: string; mismatch: string[]; body: JsonValue }[];
  decisions: Vector[];
  refused: Vector[];
  unknown_numbers: Vector[];
};

const schemas: DescMessage[] = [
  proto.IsolatedCapabilitySchema,
  proto.ListIsolatedCapabilitiesResponseSchema,
  proto.AdmitIsolatedPlacementRequestSchema,
  proto.AdmitIsolatedPlacementResponseSchema,
  proto.ResolveOrFenceIsolatedAttemptRequestSchema,
  proto.ResolveOrFenceIsolatedAttemptResponseSchema,
  proto.CancelIsolatedPlacementRequestSchema,
  proto.CancelIsolatedPlacementResponseSchema,
];

const schemaOf = (type: string) => schemas.find((s) => s.typeName === type)!;

/** Whether every enum at every level has a defined value; fromJson keeps any number. */
function enumsKnown(msg: ReflectMessage): boolean {
  return msg.fields.every((f) => {
    if (!msg.isSet(f)) return true;
    const known = (n: unknown) => f.enum!.values.some((v) => v.number === n);
    switch (f.fieldKind) {
      case "enum":
        return known(msg.get(f));
      case "message":
        return enumsKnown(msg.get(f));
      case "list":
        if (f.listKind === "enum") return [...msg.get(f)].every(known);
        if (f.listKind === "message") {
          return [...msg.get(f)].every((m) => enumsKnown(m as ReflectMessage));
        }
        return true;
      case "map":
        // The messages of this contract have no map.
        throw new Error(`map ${f.name} is not checked`);
      default:
        return true;
    }
  });
}

/** What in raw_job doesn't match the binding. */
function admissionMismatch(body: JsonValue): string[] {
  const { binding, rawJob } = fromJson(proto.AdmitIsolatedPlacementRequestSchema, body);
  const job = fromJson(
    proto.SubmitJobRequestSchema,
    JSON.parse(new TextDecoder().decode(rawJob)) as JsonValue,
  );
  const digest = createHash("sha256").update(rawJob).digest("hex");
  const bad: string[] = [];
  if (job.id === "" || job.id !== binding!.memberJobId) bad.push("id");
  if (binding!.jobDigest !== `sha256:${digest}`) bad.push("digest");
  if (
    !job.isolation ||
    !equals(proto.IsolationRequirementSchema, job.isolation, binding!.isolation!)
  ) {
    bad.push("isolation");
  }
  return bad;
}

describe("isolated placement vectors", () => {
  it.each([...messages, ...decisions])("$id is written back unchanged", ({ type, body }) => {
    const schema = schemaOf(type);
    const msg = fromJson(schema, body);
    const copy = fromBinary(schema, toBinary(schema, msg));
    expect(proto.toWireJson(schema, copy)).toEqual(body);
  });

  it.each(capabilities)("the capability list $id is written back unchanged", ({ body }) => {
    const schema = proto.ListIsolatedCapabilitiesResponseSchema;
    expect(proto.toWireJson(schema, fromJson(schema, body))).toEqual(body);
  });

  it.each(unknown_numbers)("finds the unknown enum number in $id", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(enumsKnown(reflect(schema, fromJson(schema, body)))).toBe(false);
  });

  it.each([...messages, ...decisions])("$id has only known enum values", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(enumsKnown(reflect(schema, fromJson(schema, body)))).toBe(true);
  });

  // fromJson refuses unknown fields by default; the wire helpers drop them.
  it.each(refused)("refuses $id", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(() => fromJson(schema, body)).toThrow();
    expect(() => proto.fromWireJson(schema, body)).not.toThrow();
  });

  it("binds the ID, the digest and the isolation to raw_job", () => {
    const admissions = messages.filter((v) => v.type.endsWith(".AdmitIsolatedPlacementRequest"));
    expect(admissions).not.toHaveLength(0);
    for (const { body } of admissions) expect(admissionMismatch(body)).toEqual([]);
  });

  it.each(invalid_admissions)("rejects the admission $id", ({ mismatch, body }) => {
    expect(mismatch).not.toHaveLength(0);
    expect(admissionMismatch(body)).toEqual(mismatch);
  });

  it("reads outcomes, other attempts and failed_pre_execution", () => {
    const resolve = (id: string) =>
      fromJson(
        proto.ResolveOrFenceIsolatedAttemptResponseSchema,
        decisions.find((v) => v.id === id)!.body,
      );
    const fenced = resolve("resolve-fenced-prior-active");
    expect(fenced.outcome).toBe(proto.ResolveIsolatedOutcome.FENCED_NEVER_ADMITTED);
    expect(fenced.attempt?.status).toBe(proto.IsolatedAttemptStatus.FENCED_NEVER_ADMITTED);
    expect(fenced.otherAttempts.map((a) => a.status)).toEqual([
      proto.IsolatedAttemptStatus.ADMITTED,
    ]);
    expect(resolve("resolve-failed-pre-execution").attempt?.failedPreExecution).toBe(true);
    expect(resolve("resolve-failed-mid-execution").attempt?.failedPreExecution).toBe(false);
    expect(resolve("resolve-failed-mid-execution").attempt?.sinkReceipt).toBeUndefined();
  });
});
