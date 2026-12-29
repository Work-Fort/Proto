import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

interface JobVector extends Vector {
  qualified_image_digest?: string;
}

interface DigestVector {
  id: string;
  value: string;
  valid: boolean;
}

const { requests, jobs, image_digests: imageDigests } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_job_isolation.json", import.meta.url), "utf8"),
) as { requests: Vector[]; jobs: JobVector[]; image_digests: DigestVector[] };

const evidence = (id: string) =>
  fromJson(proto.JobSchema, jobs.find((v) => v.id === id)!.body).isolationEvidence;

const isImageDigest = (value: string) => /^sha256:[0-9a-f]{64}$/.test(value);

/** The digest that qualifies a step's output if nothing else says which sandbox generation produced it. */
function qualifiedImageDigest(job: proto.Job, step: string): string | undefined {
  const current = job.isolationEvidence.filter(
    (e) => e.jobId === job.id && e.attempt === job.attempt && e.step === step,
  );
  if (current.length !== 1) return undefined;
  const digest = current[0].resolvedImageDigest;
  return isImageDigest(digest) ? digest : undefined;
}

describe("job isolation vectors", () => {
  it.each(requests)("request $id", ({ id, body }) => {
    const msg = fromJson(proto.SubmitJobRequestSchema, body);
    expect(proto.toWireJson(proto.SubmitJobRequestSchema, msg)).toEqual(body);
    expect(msg.isolation === undefined).toBe(id === "omitted");
  });

  it.each(jobs)("job $id", ({ body }) => {
    const msg = fromJson(proto.JobSchema, body);
    const copy = fromBinary(proto.JobSchema, toBinary(proto.JobSchema, msg));
    expect(proto.toWireJson(proto.JobSchema, copy)).toEqual(body);
  });

  it("keeps an unknown profile as a requirement without a profile", () => {
    const body = { isolation: { profile: "ISOLATION_PROFILE_FROM_THE_FUTURE" } };
    const { isolation } = proto.fromWireJson(proto.SubmitJobRequestSchema, body);
    expect(isolation?.profile).toBe(proto.IsolationProfile.UNSPECIFIED);
  });

  it("tells not observed from observed to be empty", () => {
    expect(evidence("offline-passed")[0].guestRoutes?.values).toEqual([]);
    const [missing] = evidence("not-observed");
    expect(missing.guestRoutes).toBeUndefined();
    expect(missing.kvmVmActive).toBeUndefined();
    expect(missing.channelMode).toBe(proto.IsolationChannelMode.UNSPECIFIED);
    expect(evidence("wrong-vmm")[0].kvmVmActive).toBe(false);

    const routes = (body: JsonValue) =>
      proto.fromWireJson(proto.IsolationEvidenceSchema, body).guestRoutes?.values;
    expect(routes({ guest_routes: { values: [] } })).toEqual([]);
    expect(routes({ guest_routes: null })).toBeUndefined();
  });

  it.each(jobs)("image digest of job $id", ({ body, qualified_image_digest }) => {
    const job = fromJson(proto.JobSchema, body);
    expect(qualifiedImageDigest(job, "s1")).toBe(qualified_image_digest);
  });

  it.each(imageDigests)("image digest $id", ({ value, valid }) => {
    expect(isImageDigest(value)).toBe(valid);
  });

  it("writes an unknown image digest as no key", () => {
    const schema = proto.IsolationEvidenceSchema;
    const bodies: JsonValue[] = [{}, { resolved_image_digest: "" }, { resolved_image_digest: null }];
    for (const body of bodies) {
      const msg = proto.fromWireJson(schema, body);
      expect(msg.resolvedImageDigest).toBe("");
      expect(proto.toWireJson(schema, msg)).not.toHaveProperty("resolved_image_digest");
    }
  });
});
