import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { file_workfort_factory_v1_registry as registry } from "./gen/workfort/factory/v1/registry_pb.js";
import { file_workfort_factory_v1_retention as retention } from "./gen/workfort/factory/v1/retention_pb.js";
import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

interface Call {
  grants: string[];
  request: JsonValue;
  status: number;
  type: string;
  body: JsonValue;
}

interface Step {
  op: string;
  body: JsonValue;
  policy: JsonValue;
  error?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/factory_retention.json", import.meta.url), "utf8"),
) as {
  messages: Vector[];
  requests: Vector[];
  policy_sequences: { id: string; steps: Step[] }[];
  previews: { id: string; calls: Call[] }[];
  selections: { id: string; rule: JsonValue; tags: JsonValue[] }[];
  applies: {
    id: string;
    snapshot: { rule: JsonValue; repository_tags: JsonValue[]; tags: JsonValue[]; manifests: JsonValue[] };
    sequences: { id: string; calls: Call[] }[];
  }[];
  hidden_references: { scenarios: { id: string; answers: Call[] }[] };
};

function check(type: string, body: JsonValue) {
  const desc = [...retention.messages, ...registry.messages].find((m) => m.typeName === type)!;
  const copy = fromBinary(desc, toBinary(desc, fromJson(desc, body)));
  expect(proto.toWireJson(desc, copy)).toEqual(body);
}

const message = (id: string) => vectors.messages.find((v) => v.id === id)!.body;

// Whether the caller may learn the effect of other repositories. A grant on the
// namespace or the Factory covers the repository.
const seesEffects = (grants: string[]) =>
  ["repository", "namespace", "factory"].some((scope) => grants.includes(`${scope}:registry:admin`)) &&
  ["admin", "gc"].some((permission) => grants.includes(`factory:registry:${permission}`));

const gated = ["estimated_reclaimable_bytes", "queued_gc_blobs", "queued_gc_blob_bytes"];
const hasGated = (body: JsonValue) => gated.some((field) => field in (body as object));

describe("factory retention vectors", () => {
  it.each(vectors.messages)("message $id", ({ type, body }) => check(type, body));
  it.each(vectors.requests)("request $id", ({ type, body }) => check(type, body));

  it.each(vectors.policy_sequences)("policy sequence $id", ({ steps }) => {
    for (const { op, body, policy, error } of steps) {
      const request = op === "update_fort" ? proto.UpdateFortRetentionPolicyRequestSchema : proto.UpdateRetentionPolicyRequestSchema;
      check(request.typeName, body);
      check(proto.RetentionPolicySchema.typeName, policy);
      if (error) check(proto.FactoryErrorSchema.typeName, error);
    }
  });

  it.each(vectors.previews)("preview $id", ({ calls }) => {
    for (const { request, type, body } of calls) {
      check(proto.PreviewRetentionRequestSchema.typeName, request);
      check(type, body);
      if (fromJson(proto.PreviewRetentionRequestSchema, request).candidateRule) {
        expect(body).not.toHaveProperty("preview_token");
      }
    }
  });

  // Also that fractions of a second survive.
  it.each(vectors.selections)("selection $id", ({ rule, tags }) => {
    check(proto.RetentionRuleSchema.typeName, rule);
    for (const tag of tags) check(proto.RetentionTagCandidateSchema.typeName, tag);
  });

  it.each(vectors.applies)("apply snapshot $id", ({ snapshot }) => {
    check(proto.RetentionRuleSchema.typeName, snapshot.rule);
    for (const tag of [...snapshot.repository_tags, ...snapshot.tags]) {
      check(proto.RetentionTagCandidateSchema.typeName, tag);
    }
    for (const manifest of snapshot.manifests) check(proto.RetentionManifestCandidateSchema.typeName, manifest);
  });

  it.each(vectors.applies.flatMap((group) => group.sequences))("apply $id", ({ calls }) => {
    for (const { grants, request, status, type, body } of calls) {
      check(proto.ApplyRetentionRequestSchema.typeName, request);
      check(type, body);
      expect(hasGated(body)).toBe(status === 200 && seesEffects(grants));
    }
  });

  it("gives no sign of a hidden reference", () => {
    const [first, ...others] = vectors.hidden_references.scenarios;
    for (const { grants, type, body } of vectors.hidden_references.scenarios.flatMap((s) => s.answers)) {
      check(type, body);
      expect(hasGated(body)).toBe(seesEffects(grants));
    }
    const restricted = (answers: Call[]) => answers.filter((a) => !seesEffects(a.grants));
    expect(restricted(first.answers)).not.toHaveLength(0);
    for (const { answers } of others) {
      expect(restricted(answers)).toEqual(restricted(first.answers));
      expect(answers).not.toEqual(first.answers);
    }
  });

  it("keeps a known 0 apart from a missing count", () => {
    const zero = fromJson(proto.RepositoryStorageSchema, message("storage-known-zero"));
    const unknown = fromJson(proto.RepositoryStorageSchema, message("storage-unknown"));
    expect([zero.liveBytes, zero.estimatedReclaimableBytes, zero.pinnedDigests]).toEqual([0n, 0n, 0n]);
    expect([unknown.liveBytes, unknown.estimatedReclaimableBytes, unknown.pinnedDigests]).toEqual([
      undefined,
      undefined,
      undefined,
    ]);
    expect(fromJson(proto.ApplyRetentionResponseSchema, message("apply-known-zero")).queuedGcBlobs).toBe(0n);
  });

  it("keeps an explicit off rule apart from inheriting", () => {
    const off = fromJson(proto.RetentionPolicySchema, message("policy-custom-off"));
    const inherits = fromJson(proto.RetentionPolicySchema, message("policy-never-set"));
    expect(off.customRule?.enabled).toBe(false);
    expect(inherits.customRule).toBeUndefined();
  });

  it("keeps large revisions exact", () => {
    expect(fromJson(proto.RetentionPolicySchema, message("policy-back-to-default")).revision).toBe(9007199254740993n);
  });

  it("reads an unknown source as no source", () => {
    const { source } = proto.fromWireJson(proto.UpdateRetentionPolicyRequestSchema, {
      source: "RETENTION_POLICY_SOURCE_FROM_THE_FUTURE",
    });
    expect(source).toBe(proto.RetentionPolicySource.UNSPECIFIED);
  });
});
