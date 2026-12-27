import { type JsonValue, toJson } from "@bufbuild/protobuf";
import { expect, it } from "vitest";

import {
  AgentRecordSchema,
  DrainStatusSchema,
  ExtendRemoteDeviceLeaseRequestSchema,
  GetSessionResponseSchema,
  IngestRequestSchema,
  JobSchema,
  LeaseRemoteDeviceRequestSchema,
  ListPoolsResponseSchema,
  RemoteDeviceListSchema,
  SelectAccountRequestSchema,
  SubmitJobRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

it("reads Hive's PascalCase agent and writes snake_case", () => {
  const agent = fromWireJson(AgentRecordSchema, { ID: "agt_1", TeamID: "t1", NexusVMID: "vm-1" });
  expect(toWireJson(AgentRecordSchema, agent)).toEqual({ id: "agt_1", team_id: "t1", nexus_vm_id: "vm-1" });
});

it("reads Allot's camelCase pools", () => {
  const got = fromWireJson(ListPoolsResponseSchema, {
    at: 1797809994014,
    pools: [{ account: "a", headroom: 0 }, { account: "b", headroom: null }],
  });
  expect(got.at).toBe(1797809994014n);
  expect(got.pools.map((p) => p.headroom)).toEqual([0, undefined]);
});

it("writes avoid_cold_start in snake_case, the only key Allot's hub reads", () => {
  const body = { avoid_cold_start: true };
  const request = fromWireJson(SelectAccountRequestSchema, body);
  expect(request.avoidColdStart).toBe(true);
  expect(toWireJson(SelectAccountRequestSchema, request)).toEqual(body);
  // Without the wire helpers too.
  expect(toJson(SelectAccountRequestSchema, request)).toEqual(body);
});

it("keeps false and 0 of Adjutant's drain status", () => {
  const body = { state: "running", profile_revision: 0, ready: false, healthy: false, background_task_count: 0 };
  const status = fromWireJson(DrainStatusSchema, { ...body, auth_refs: [], background_tasks: [] });
  expect(toWireJson(DrainStatusSchema, status)).toEqual(body);
});

it("round-trips Nexus's job unions and explicit defaults", () => {
  const body = {
    owner: "flow",
    server: { flags: { "--ctx": 8192, "--x": null } },
    gpu_clocks: "auto",
    tolerations: ["*", { key: "a" }],
    guards: { min_mem_available_gib: 0 },
    notify: { spans: false },
    quiet: false,
  };
  expect(toWireJson(SubmitJobRequestSchema, fromWireJson(SubmitJobRequestSchema, body))).toEqual(body);

  const job = { id: "j1", state: "done", spec: body, spans: [{ step: "s", name: "n", data: [1, "a"] }] };
  const today = { ...job, $schema: "x", spec: { ...body, cluster_job: true } };
  expect(toWireJson(JobSchema, fromWireJson(JobSchema, today))).toEqual(job);
});

it("reads Allot's ingest and Sharkfin's session", () => {
  const batch = fromWireJson(IngestRequestSchema, {
    readings: [{ percent: 0, ts: 1797809994014, resetsAt: 1797998400000 }],
  });
  expect(batch.readings[0]).toMatchObject({ percent: 0, ts: 1797809994014n, resetsAt: 1797998400000n });

  const session = { auth_method: "mtls", identity: { id: "u-1", username: "dev" } };
  expect(toWireJson(GetSessionResponseSchema, fromWireJson(GetSessionResponseSchema, session))).toEqual(session);
});

it("round-trips Nexus's remote device list, lease and extend bodies", () => {
  const list: JsonValue = {
    "devices": [
      {
        "id": "rdev_1",
        "lease": {
          "lease_id": "l1",
          "lent_by": "u-1",
          "last_stream_close": { "reason": "busy", "side": "client", "closed_at": "2026-12-24T04:30:00Z" }
        },
        "busy": true
      },
      { "id": "rdev_2" }
    ]
  };
  expect(toWireJson(RemoteDeviceListSchema, fromWireJson(RemoteDeviceListSchema, list))).toEqual(list);
  const lease = { vm_id: "vm-1", ttl_sec: 3600 };
  expect(toWireJson(LeaseRemoteDeviceRequestSchema, fromWireJson(LeaseRemoteDeviceRequestSchema, lease))).toEqual(lease);
  const extend = { lease_id: "l1", expires_at: "2026-12-25T04:00:00Z" };
  expect(toWireJson(ExtendRemoteDeviceLeaseRequestSchema, fromWireJson(ExtendRemoteDeviceLeaseRequestSchema, extend))).toEqual(
    extend,
  );
});

it("round-trips ingest attribution per record", () => {
  const body: JsonValue = {
    messages: [
      { id: "r1", attribution: { agent_id: "agt_1", flow_worker_run_id: "run_1" } },
      { id: "r2", attribution: { runtime: "adjutant-acp" } },
      { id: "r3" },
    ],
    limits: [{ code: "429", attribution: { turn_id: "turn_1" } }, { code: "429" }],
  };
  const batch = fromWireJson(IngestRequestSchema, body);
  expect(batch.messages[2]?.attribution).toBeUndefined();
  expect(toWireJson(IngestRequestSchema, batch)).toEqual(body);
});
