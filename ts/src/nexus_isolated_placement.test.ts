import {
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonValue,
} from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

const { messages, decisions, refused } = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/nexus_isolated_placement.json", import.meta.url),
    "utf8",
  ),
) as { messages: Vector[]; decisions: Vector[]; refused: Vector[] };

const schemas: DescMessage[] = [
  proto.IsolatedCapabilitySchema,
  proto.AdmitIsolatedPlacementRequestSchema,
  proto.AdmitIsolatedPlacementResponseSchema,
  proto.ResolveOrFenceIsolatedAttemptRequestSchema,
  proto.ResolveOrFenceIsolatedAttemptResponseSchema,
  proto.CancelIsolatedPlacementRequestSchema,
  proto.CancelIsolatedPlacementResponseSchema,
];

const schemaOf = (type: string) => schemas.find((s) => s.typeName === type)!;

describe("isolated placement vectors", () => {
  it.each([...messages, ...decisions])("$id is written back unchanged", ({ type, body }) => {
    const schema = schemaOf(type);
    const msg = fromJson(schema, body);
    const copy = fromBinary(schema, toBinary(schema, msg));
    expect(proto.toWireJson(schema, copy)).toEqual(body);
  });

  // fromJson refuses unknown fields by default; the wire helpers drop them.
  it.each(refused)("refuses $id", ({ type, body }) => {
    const schema = schemaOf(type);
    expect(() => fromJson(schema, body)).toThrow();
    expect(() => proto.fromWireJson(schema, body)).not.toThrow();
  });

  it("binds the digest and the isolation to raw_job", () => {
    const admissions = messages.filter((v) => v.type.endsWith(".AdmitIsolatedPlacementRequest"));
    expect(admissions).not.toHaveLength(0);
    for (const { body } of admissions) {
      const { binding, rawJob } = fromJson(proto.AdmitIsolatedPlacementRequestSchema, body);
      const digest = createHash("sha256").update(rawJob).digest("hex");
      expect(binding!.jobDigest).toBe(`sha256:${digest}`);
      const job = fromJson(
        proto.SubmitJobRequestSchema,
        JSON.parse(new TextDecoder().decode(rawJob)) as JsonValue,
      );
      expect(
        equals(proto.IsolationRequirementSchema, job.isolation!, binding!.isolation!),
      ).toBe(true);
    }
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
