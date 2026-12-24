import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  GetSettingsResponseSchema,
  PatchSettingsRequestSchema,
  PatchSettingsResponseSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/pylon/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [GetSettingsResponseSchema, "get_settings_response.json"],
  [GetSettingsResponseSchema, "get_settings_response_minimal.json"],
  [PatchSettingsRequestSchema, "patch_settings_request.json"],
  [PatchSettingsRequestSchema, "patch_settings_request_clear.json"],
  [PatchSettingsResponseSchema, "patch_settings_response.json"],
];

describe("pylon runtime settings (public entry)", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("tells an unchanged setting from an emptied one", () => {
    const patch = fromJsonString(PatchSettingsRequestSchema, sample("patch_settings_request.json"));
    expect(patch.pollInterval).toBe("1m30s");
    expect(patch.routePrivateAddresses?.addresses).toEqual(["10.20.0.6"]);
    expect(patch.fortName).toBeUndefined();
    expect(patch.appDomain).toBeUndefined();

    const clear = fromJsonString(
      PatchSettingsRequestSchema,
      sample("patch_settings_request_clear.json"),
    );
    expect(clear.fortName).toBe("");
    expect(clear.appDomain).toBe("");
    expect(clear.routePrivateAddresses?.addresses).toEqual([]);
    expect(clear.pollInterval).toBeUndefined();
  });
});
