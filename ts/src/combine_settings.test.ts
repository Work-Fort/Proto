import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ApiErrorSchema,
  ListSettingChangesResponseSchema,
  ListSettingsResponseSchema,
  SettingChangeSchema,
  SettingSchema,
  UpdateSettingRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}.json`, import.meta.url), "utf8");

const cases: [string, DescMessage][] = [
  ["combine/v1/list_settings_response", ListSettingsResponseSchema],
  ["combine/v1/setting_empty_value", SettingSchema],
  ["combine/v1/update_setting_request", UpdateSettingRequestSchema],
  ["combine/v1/update_setting_request_clear", UpdateSettingRequestSchema],
  ["combine/v1/setting_change", SettingChangeSchema],
  ["combine/v1/list_setting_changes_response", ListSettingChangesResponseSchema],
  ["combine/v1/setting_error_invalid", ApiErrorSchema],
];

describe("Combine's settings API (public entry)", () => {
  it.each(cases)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("tells an empty value from a missing one", () => {
    expect(fromWireJson(UpdateSettingRequestSchema, { value: "" }).value).toBe("");
    expect(fromWireJson(UpdateSettingRequestSchema, {}).value).toBeUndefined();
  });
});
