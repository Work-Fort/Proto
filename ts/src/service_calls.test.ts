import { toJson } from "@bufbuild/protobuf";
import { expect, it } from "vitest";

import {
  AgentRecordSchema,
  ListPoolsResponseSchema,
  SelectAccountRequestSchema,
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
