import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ImportServerStatesRequestSchema,
  ListJobsResponseSchema,
  MachineUsageReportSchema,
  QueueStateSchema,
  ReserveQueueRequestSchema,
  ResolveEngineStateRequestSchema,
  SetJobPriorityRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/nexus/v1/${name}.json`, import.meta.url), "utf8");

describe("Nexus's job, queue, state and usage endpoints", () => {
  it.each([
    ["list_jobs_response", ListJobsResponseSchema],
    ["queue_state", QueueStateSchema],
    ["set_job_priority_request", SetJobPriorityRequestSchema],
    ["reserve_queue_request", ReserveQueueRequestSchema],
    ["import_server_states_request", ImportServerStatesRequestSchema],
    ["machine_usage_report", MachineUsageReportSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's numeric change counter", () => {
    expect(fromWireJson(QueueStateSchema, { seq: 42 }).seq).toBe(42n);
  });

  it("tells a missing grace period from none", () => {
    expect(fromWireJson(ReserveQueueRequestSchema, { owner: "a" }).graceMinutes).toBeUndefined();
    expect(fromWireJson(ReserveQueueRequestSchema, { grace_minutes: 0 }).graceMinutes).toBe(0);
  });

  it("keeps null, which removes a flag", () => {
    const body = { flags: { "--ctx": null } };
    expect(toWireJson(ResolveEngineStateRequestSchema, fromWireJson(ResolveEngineStateRequestSchema, body))).toEqual(body);
  });
});
