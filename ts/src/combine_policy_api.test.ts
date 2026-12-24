import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CheckCombinePolicyResponseSchema,
  CombineHealthSchema,
  CombinePolicySchema,
  CombinePolicyTeamSyncSchema,
  CreateCombineApiKeyResponseSchema,
  CreateUserTokenRequestSchema,
  CurrentUserSchema,
  ListCombinePolicyRulesResponseSchema,
  ListUserTokensResponseSchema,
  UpstreamNetworkSettingsSchema,
  UserTokenSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/combine/v1/${name}.json`, import.meta.url), "utf8");

describe("Combine's policy, key, user, network and health endpoints", () => {
  it.each([
    ["combine_policy", CombinePolicySchema],
    ["list_combine_policy_rules_response", ListCombinePolicyRulesResponseSchema],
    ["check_combine_policy_response_denied", CheckCombinePolicyResponseSchema],
    ["combine_policy_team_sync", CombinePolicyTeamSyncSchema],
    ["create_combine_api_key_response", CreateCombineApiKeyResponseSchema],
    ["create_user_token_request", CreateUserTokenRequestSchema],
    ["list_user_tokens_response", ListUserTokensResponseSchema],
    ["current_user", CurrentUserSchema],
    ["upstream_network_settings", UpstreamNetworkSettingsSchema],
    ["combine_health", CombineHealthSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's number IDs and nulls", () => {
    expect(fromWireJson(UserTokenSchema, { id: 5, name: "n" }).id).toBe(5n);
    const teams = fromWireJson(CombinePolicyTeamSyncSchema, { state: "never_synced", last_success: null, age_seconds: null });
    expect(teams.lastSuccess).toBeUndefined();
    expect(teams.ageSeconds).toBeUndefined();
  });
});
