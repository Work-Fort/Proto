import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CloudPoolCheckSchema,
  CloudPoolSchema,
  CloudUsageResponseSchema,
  CloudUsageRowSchema,
  JobFinishedSchema,
  JobRemoteStatusSchema,
  JobStartedSchema,
  ListCloudPoolsResponseSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("nexus cloud runtime", () => {
  it("round-trips the JSON samples", () => {
    const samples: [DescMessage, string][] = [
      [ListCloudPoolsResponseSchema, "nexus/v1/list_cloud_pools_response.json"],
      [CloudPoolSchema, "nexus/v1/cloud_pool_detail.json"],
      [CloudPoolCheckSchema, "nexus/v1/cloud_pool_check.json"],
      [CloudUsageResponseSchema, "nexus/v1/cloud_usage_response.json"],
      [JobRemoteStatusSchema, "nexus/v1/job_remote_status.json"],
      [JobStartedSchema, "nexus/v1/job_started_cloud.json"],
      [JobFinishedSchema, "nexus/v1/job_finished_cloud.json"],
    ];
    for (const [schema, name] of samples) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("reads pools, checks and usage", () => {
    const { pools } = read(ListCloudPoolsResponseSchema, "nexus/v1/list_cloud_pools_response.json");
    expect(pools[0].name).toBe("burst");
    expect(pools[0].account).toBe("");
    expect(pools[0].lastCheck).toBeUndefined();
    const detail = read(CloudPoolSchema, "nexus/v1/cloud_pool_detail.json");
    expect(detail.lastCheck?.items.find((i) => i.status === "failed")?.required).toBe(true);
    const usage = read(CloudUsageResponseSchema, "nexus/v1/cloud_usage_response.json");
    expect(usage.rows[0].billedSeconds).toBe(600n);
    expect(usage.totals[0].currency).toBe("USD");
    const row = fromWireJson(CloudUsageRowSchema, { job_id: "job_1", billed_seconds: 600 });
    expect(row.billedSeconds).toBe(600n);
  });

  it("carries runtime and pool on cloud job events only", () => {
    const started = read(JobStartedSchema, "nexus/v1/job_started_cloud.json");
    expect([started.runtime, started.cloudPool]).toEqual(["cloud:burst", "burst"]);
    const local = toWireJson(JobFinishedSchema, fromWireJson(JobFinishedSchema, { job_id: "job_1" }));
    expect(local).not.toHaveProperty("runtime");
    expect(local).not.toHaveProperty("cloud_pool");
  });
});
