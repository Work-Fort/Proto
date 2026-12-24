import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ListWorkerJobsResponseSchema,
  RunWorkerJobRequestSchema,
  WorkerJobSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("worker jobs", () => {
  it("round-trips the run request", () => {
    const full = read(RunWorkerJobRequestSchema, "run_worker_job_request.json");
    expect(full.commands).toEqual(["mise run lint", "mise run test"]);
    expect(full.env).toEqual({ CI: "true" });
    expect(full.large).toBe(true);
    expect([full.spawnAttemptId, full.idempotencyKey]).toEqual(["attempt_1", "key_1"]);
    const minimal = read(RunWorkerJobRequestSchema, "run_worker_job_request_minimal.json");
    expect([minimal.branch, minimal.env, minimal.large]).toEqual(["", {}, false]);
  });

  it("round-trips a finished job", () => {
    const job = read(WorkerJobSchema, "worker_job.json");
    expect([job.ended, job.succeeded, job.artifactsKnown]).toEqual([true, true, true]);
    expect(job.artifacts[0]?.bytes).toBe(5120n);
    expect(job.profile).toBe("go-large");
  });

  it("round-trips the list", () => {
    const { jobs } = read(ListWorkerJobsResponseSchema, "list_worker_jobs_response.json");
    expect(jobs.map((j) => [j.state, j.ended, j.succeeded])).toEqual([
      ["done", true, true],
      ["submit_failed", true, false],
      ["submitting", false, false],
    ]);
  });
});
