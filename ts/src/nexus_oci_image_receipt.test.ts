import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

interface Expected {
  job_id: string;
  attempt: number;
  resolved_source_commit: string;
  registry_id: string;
  namespace_id: string;
  image_repo_id: string;
  output_key: string;
}

const { expected, jobs, finished } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_oci_image_receipt.json", import.meta.url), "utf8"),
) as { expected: Expected; jobs: (Vector & { verified: boolean })[]; finished: Vector[] };

/** Applies the rules of OciImageSinkReceipt. */
function verified(want: Expected, job: proto.Job): boolean {
  const receipt = job.sinkReceipt;
  const image = receipt?.ociImage;
  if (!receipt || !image) return false;
  const ids = [image.registryId, image.namespaceId, image.imageRepoId, image.outputKey];
  const wantIds = [want.registry_id, want.namespace_id, want.image_repo_id, want.output_key];
  return (
    job.id === want.job_id &&
    job.attempt === want.attempt &&
    job.state === "done" &&
    /^([0-9a-f]{40}|[0-9a-f]{64})$/.test(job.resolvedSourceCommit) &&
    job.resolvedSourceCommit === want.resolved_source_commit &&
    receipt.type === "oci-image" &&
    ids.every((id, i) => id !== "" && id === wantIds[i]) &&
    image.mediaType !== "" &&
    /^[0-9a-f]{64}$/.test(receipt.digest) &&
    image.manifestDigest === `sha256:${receipt.digest}`
  );
}

describe("OCI image receipt vectors", () => {
  it.each(jobs)("job $id", ({ body, verified: want }) => {
    const msg = fromJson(proto.JobSchema, body);
    const copy = fromBinary(proto.JobSchema, toBinary(proto.JobSchema, msg));
    expect(proto.toWireJson(proto.JobSchema, copy)).toEqual(body);
    expect(verified(expected, copy)).toBe(want);
  });

  it.each(finished)("finished $id", ({ body }) => {
    const msg = fromJson(proto.JobFinishedSchema, body);
    const copy = fromBinary(proto.JobFinishedSchema, toBinary(proto.JobFinishedSchema, msg));
    expect(proto.toWireJson(proto.JobFinishedSchema, copy)).toEqual(body);
    expect(copy.sinkReceipt?.ociImage !== undefined).toBe(copy.sinkReceipt?.type === "oci-image");
  });
});
