import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  FlowPolicyDocumentSchema,
  ItemWorkerSchema,
  RuleRunSchema,
  UpdateWorkflowInstanceRequestSchema,
  WorkflowInstanceSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/flow/v1/${name}.json`, import.meta.url), "utf8");

describe("Flow endpoints of its web UI and CLI", () => {
  it.each([
    ["workflow_instance", WorkflowInstanceSchema],
    ["update_workflow_instance_request", UpdateWorkflowInstanceRequestSchema],
    ["item_worker", ItemWorkerSchema],
    ["rule_run", RuleRunSchema],
    ["flow_policy_document", FlowPolicyDocumentSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("tells a missing list or ui_config from an emptied one", () => {
    const empty = fromWireJson(UpdateWorkflowInstanceRequestSchema, {});
    expect(empty.rules).toBeUndefined();
    expect(empty.uiConfig).toBeUndefined();
    const cleared = fromWireJson(UpdateWorkflowInstanceRequestSchema, { rules: [], ui_config: null });
    expect(cleared.rules?.values).toEqual([]);
    expect(toWireJson(UpdateWorkflowInstanceRequestSchema, cleared)).toEqual({ rules: [], ui_config: null });
  });

  it("tells a missing team_id or project_id from an empty one", () => {
    const missing = fromWireJson(UpdateWorkflowInstanceRequestSchema, {});
    expect(missing.teamId).toBeUndefined();
    expect(missing.projectId).toBeUndefined();
    const empty = fromWireJson(UpdateWorkflowInstanceRequestSchema, { team_id: "", project_id: "" });
    expect(empty.teamId).toBe("");
    expect(empty.projectId).toBe("");
    expect(toWireJson(UpdateWorkflowInstanceRequestSchema, empty)).toEqual({ team_id: "", project_id: "" });
  });

  it("reads today's work_save key", () => {
    const w = fromWireJson(ItemWorkerSchema, { work_save: { stop_id: "stop_1", pushed: true } });
    expect(w.workPush?.pushed).toBe(true);
  });
});
