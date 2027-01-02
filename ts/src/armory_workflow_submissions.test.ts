import { fromBinary, fromJson, toBinary, toJson, type DescMessage, type JsonObject } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/armory_workflow_submissions_v1.json", import.meta.url), "utf8"),
) as { bodies: { id: string; type: string; body: JsonObject }[] };

const schemas = new Map<string, DescMessage>(
  [
    proto.SubmitWorkflowRequestSchema,
    proto.WorkflowSubmissionResponseSchema,
    proto.ListMyWorkflowSubmissionsResponseSchema,
    proto.WorkflowReviewResponseSchema,
    proto.ListWorkflowReviewsResponseSchema,
  ].map((schema) => [schema.typeName, schema]),
);
const bodyOf = (id: string) => vectors.bodies.find((vector) => vector.id === id)!.body;

/** The text comes out of JSON and the binary format byte for byte. */
function expectBundle(workflow: proto.CatalogWorkflow | undefined, bundle: string | undefined) {
  const bytes = Buffer.from(bundle!, "utf8");
  expect(workflow?.bundleDigest).toBe(`sha256:${createHash("sha256").update(bytes).digest("hex")}`);
  expect(workflow?.bundleSizeBytes).toBe(bytes.length);
}

describe("submitting and reviewing workflows", () => {
  it.each(vectors.bodies)("keeps $id", ({ type, body }) => {
    const schema = schemas.get(type)!;
    // Refuses unknown keys.
    const message = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, message)).toEqual(body);
    const full = toJson(schema, message, { useProtoFieldName: true, alwaysEmitImplicit: true });
    expect(proto.toWireJson(schema, fromJson(schema, full))).toEqual(body);
  });

  it("covers every message", () => {
    expect(new Set(vectors.bodies.map(({ type }) => type))).toEqual(new Set(schemas.keys()));
  });

  it("has the exact bundle of a submission only when it is read", () => {
    const read = fromJson(proto.WorkflowSubmissionResponseSchema, bodyOf("read"));
    expectBundle(read.submission?.workflow, read.bundle);
    expect(fromJson(proto.WorkflowSubmissionResponseSchema, bodyOf("changed")).bundle).toBeUndefined();
  });

  it("has the published workflow and bundle of a review together", () => {
    const update = fromJson(proto.WorkflowReviewResponseSchema, bodyOf("review-update"));
    expectBundle(update.review?.submission?.workflow, update.bundle);
    expectBundle(update.review?.publishedWorkflow, update.publishedBundle);
    const first = fromJson(proto.WorkflowReviewResponseSchema, bodyOf("review-new"));
    expect([first.review?.publishedWorkflow, first.publishedBundle]).toEqual([undefined, undefined]);
    expect(first.review?.warnings).toEqual([]);
  });

  it("has the security scan of the latest revision beside the workflow", () => {
    const { review } = fromJson(proto.WorkflowReviewResponseSchema, bodyOf("review-update"));
    expect(review?.securityScan?.status).toBe("failed");
    expect(review?.submission?.securityScan).toEqual(review?.securityScan);
    expect([review?.submission?.workflow?.securityScan, review?.publishedWorkflow?.securityScan]).toEqual([undefined, undefined]);
    const approved = fromJson(proto.WorkflowSubmissionResponseSchema, bodyOf("approved")).submission?.securityScan;
    expect([approved?.status, approved?.waived, approved?.waiverDisclosure]).toEqual([
      "failed",
      true,
      "The step only reads text that the same person wrote.",
    ]);
    expect(fromJson(proto.WorkflowReviewResponseSchema, bodyOf("review-new")).review?.securityScan).toBeUndefined();
  });

  it("reads who submitted it by account or by GitHub ID", () => {
    const [byAccount, byGithub] = fromJson(proto.ListMyWorkflowSubmissionsResponseSchema, bodyOf("mine")).items;
    expect([byAccount?.submitterAccount?.key?.subject, byAccount?.submitterGithubId]).toEqual(["5f0c8a7e-user", 0n]);
    expect([byGithub?.submitterAccount, byGithub?.submitterGithubId]).toEqual([undefined, 583231n]);
  });
});
