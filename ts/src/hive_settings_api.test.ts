import { fromJsonString } from "@bufbuild/protobuf";
import { StructSchema } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateAccountRolloutResponseSchema,
  DeviceGrantsSchema,
  EvaluateHivePolicyRequestSchema,
  HivePolicySchema,
  ListPreferencesResponseSchema,
  ModelPresetSchema,
  PermissionRecordSchema,
  PolicyBundlesSnapshotSchema,
  PutCredentialRefsRequestSchema,
  ToolSetSchema,
  UpdateModelPresetRequestSchema,
  UpdateProviderAccountRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}.json`, import.meta.url), "utf8");

describe("Hive's catalog, rollout, tool set, policy and settings endpoints", () => {
  it.each([
    ["update_provider_account_request", UpdateProviderAccountRequestSchema],
    ["put_credential_refs_request", PutCredentialRefsRequestSchema],
    ["model_preset", ModelPresetSchema],
    ["create_account_rollout_response", CreateAccountRolloutResponseSchema],
    ["tool_set", ToolSetSchema],
    ["hive_policy", HivePolicySchema],
    ["evaluate_hive_policy_request", EvaluateHivePolicyRequestSchema],
    ["policy_bundles_snapshot", PolicyBundlesSnapshotSchema],
    ["list_preferences_response", ListPreferencesResponseSchema],
    ["device_grants", DeviceGrantsSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's PascalCase keys and number revisions", () => {
    const permission = fromWireJson(PermissionRecordSchema, { ID: "perm_1", Name: "team:read" });
    expect(toWireJson(PermissionRecordSchema, permission)).toEqual({ id: "perm_1", name: "team:read" });
    expect(fromWireJson(HivePolicySchema, { source: "db", revision: 7 }).revision).toBe(7n);
  });

  it("tells missing fields of a change from cleared ones", () => {
    expect(fromWireJson(UpdateModelPresetRequestSchema, {}).settings).toBeUndefined();
    const cleared = { priority: 0, settings: {}, hidden: false, tier: "" };
    expect(toWireJson(UpdateModelPresetRequestSchema, fromWireJson(UpdateModelPresetRequestSchema, cleared))).toEqual(cleared);
  });

  it("keeps the nulls of a preference patch", () => {
    const patch = { theme: null, zoom: 2 };
    expect(toWireJson(StructSchema, fromWireJson(StructSchema, patch))).toEqual(patch);
  });
});
