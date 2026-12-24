import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AgentProfileSchema,
  ListAgentReplacementsResponseSchema,
  ProjectRecordSchema,
  PutProfileRequestSchema,
  ReportAppliedProfileRequestSchema,
  SwitchAgentRequestSchema,
  TaskRecordSchema,
  TeamRecordSchema,
  UpdateAgentRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}.json`, import.meta.url), "utf8");

describe("Hive's agent, team, project and task endpoints", () => {
  it.each([
    ["update_agent_request", UpdateAgentRequestSchema],
    ["list_agent_replacements_response", ListAgentReplacementsResponseSchema],
    ["agent_profile", AgentProfileSchema],
    ["put_profile_request", PutProfileRequestSchema],
    ["report_applied_profile_request", ReportAppliedProfileRequestSchema],
    ["team_record", TeamRecordSchema],
    ["project_record", ProjectRecordSchema],
    ["task_record", TaskRecordSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's Go field names", () => {
    const team = fromWireJson(TeamRecordSchema, { ID: "tm_1", SharkfinHandle: "sample", roles_locked: true });
    expect(team).toMatchObject({ id: "tm_1", sharkfinHandle: "sample", rolesLocked: true });
    const task = fromWireJson(TaskRecordSchema, { TeamID: "tm_1", FlowTaskRef: "wi_1" });
    expect(task).toMatchObject({ teamId: "tm_1", flowTaskRef: "wi_1" });
  });

  it("tells a missing enabled from false", () => {
    expect(fromWireJson(SwitchAgentRequestSchema, {}).enabled).toBeUndefined();
    const off = fromWireJson(SwitchAgentRequestSchema, { enabled: false });
    expect(toWireJson(SwitchAgentRequestSchema, off)).toEqual({ enabled: false });
  });
});
