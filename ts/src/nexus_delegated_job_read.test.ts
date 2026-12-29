import { fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_delegated_job_read.json", import.meta.url), "utf8"),
) as {
  messages: (Vector & { type: string })[];
  calls: (Vector & { route: string; path_id: string; type: string; refused: string })[];
  unknown_names: (Vector & { refused: string })[];
  links: (Vector & { bytes: string; complete: boolean })[];
  numeric_bytes: { bytes: string; body: JsonValue };
};

/** Reads a body that must not change on the wire, also after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

const messageSchemas: Record<string, DescMessage> = {
  "workfort.nexus.v1.SubmitJobRequest": proto.SubmitJobRequestSchema,
  "workfort.nexus.v1.Job": proto.JobSchema,
  "workfort.nexus.v1.DelegatedJobReadContext": proto.DelegatedJobReadContextSchema,
};

const jobs = new Map(
  vectors.messages
    .filter((v) => v.type === "workfort.nexus.v1.Job")
    .map((v) => proto.fromWireJson(proto.JobSchema, v.body))
    .map((job) => [job.id, job]),
);

const operations: Record<string, proto.DelegatedJobReadOperation> = {
  read: proto.DelegatedJobReadOperation.READ_JOB,
  log: proto.DelegatedJobReadOperation.READ_LOG,
  artifact: proto.DelegatedJobReadOperation.GET_ARTIFACT_LINK,
};

/**
 * Applies the checks of delegated_job_read.proto that need only the request and
 * the stored job, for a read for a work item. Returns what is refused first.
 */
function refusedContext(c: proto.DelegatedJobReadContext | undefined, route: string, pathId: string): string {
  if (!c) return "context";
  const { HUMAN, AGENT } = proto.ActingPrincipalKind;
  const job = jobs.get(pathId);
  if (c.actingKind !== HUMAN && c.actingKind !== AGENT) return "acting_kind";
  const agentIssuer = c.actorIssuer === "urn:workfort:hive:agents";
  if (!c.actorIssuer || !c.actorSubject || agentIssuer !== (c.actingKind === AGENT)) return "actor";
  if (c.operation !== operations[route]) return "operation";
  if (!c.jobId || c.jobId !== pathId) return "job_id";
  if (!c.workItemId) return "work_item_id";
  if (!c.instanceId) return "instance_id";
  if (!c.hiveProjectId || c.hiveProjectId !== job?.hiveProjectId) return "hive_project_id";
  if (c.attempt < 1 || c.attempt !== job.attempt) return "attempt";
  return "";
}

function refused({ type, body, route, path_id }: (typeof vectors.calls)[number]): string {
  switch (type) {
    case "workfort.nexus.v1.DelegatedJobReadRequest":
      return refusedContext(check(proto.DelegatedJobReadRequestSchema, body).context, route, path_id);
    case "workfort.nexus.v1.DelegatedJobLogRequest": {
      const req = check(proto.DelegatedJobLogRequestSchema, body);
      return refusedContext(req.context, route, path_id) || (!req.step ? "step" : req.tail < 0 ? "tail" : "");
    }
    case "workfort.nexus.v1.DelegatedJobArtifactLinkRequest": {
      const req = check(proto.DelegatedJobArtifactLinkRequestSchema, body);
      return refusedContext(req.context, route, path_id) || (!req.name ? "name" : "");
    }
  }
  throw new Error(`${type} is no request`);
}

describe("delegated job read vectors", () => {
  it.each(vectors.messages)("message $id", ({ type, body }) => {
    check(messageSchemas[type], body);
  });

  it("reads the project only from its own field", () => {
    const project = "prj_7d1e4c52-0b8f-4c57-9a34-2f6f1f0c9b11";
    const body = (id: string) => vectors.messages.find((v) => v.id === id)!.body;
    const submit = (id: string) => check(proto.SubmitJobRequestSchema, body(id)).hiveProjectId;
    expect(submit("submit-with-project")).toBe(project);
    expect(submit("submit-without-project")).toBe("");
    expect(check(proto.JobSchema, body("job-with-project")).hiveProjectId).toBe(project);
    expect(check(proto.JobSchema, body("job-legacy")).hiveProjectId).toBe("");
  });

  it.each(vectors.calls)("call $id", (v) => {
    expect(refused(v)).toBe(v.refused);
  });

  it.each(vectors.unknown_names)("$id reads as unspecified", ({ body, refused: want }) => {
    const { context } = proto.fromWireJson(proto.DelegatedJobReadRequestSchema, body);
    expect(refusedContext(context, "read", context!.jobId)).toBe(want);
  });

  it.each(vectors.links)("link $id", ({ body, bytes, complete }) => {
    const link = check(proto.DelegatedJobArtifactLinkResponseSchema, body);
    expect(link.bytes).toBe(BigInt(bytes));
    expect(Boolean(link.name && link.sha256 && link.url && link.expiresAt)).toBe(complete);
  });

  it("reads bytes as a number and writes a string", () => {
    const schema = proto.DelegatedJobArtifactLinkResponseSchema;
    const { bytes, body } = vectors.numeric_bytes;
    expect(proto.toWireJson(schema, proto.fromWireJson(schema, body))).toMatchObject({ bytes });
  });
});
