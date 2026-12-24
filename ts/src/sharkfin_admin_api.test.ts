import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateSharkfinApiKeyRequestSchema,
  GetSharkfinPolicyResponseSchema,
  ListChannelWatchesResponseSchema,
  ListChatIdentitiesResponseSchema,
  MessageSeqMapSchema,
  MyMetadataResponseSchema,
  ReactionWakeModesSchema,
  ReleaseMessageSenderHoldRequestSchema,
  RewriteMessageRefsRequestSchema,
  SharkfinHealthSchema,
  UserPresenceSchema,
  ValidateSharkfinPolicyRequestSchema,
  ValidateSharkfinPolicyResponseSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}.json`, import.meta.url), "utf8");

describe("Sharkfin's admin, policy, key, hold, presence, preference and health endpoints", () => {
  it.each([
    ["list_chat_identities_response", ListChatIdentitiesResponseSchema],
    ["message_seq_map", MessageSeqMapSchema],
    ["rewrite_message_refs_request", RewriteMessageRefsRequestSchema],
    ["get_sharkfin_policy_response", GetSharkfinPolicyResponseSchema],
    ["validate_sharkfin_policy_request", ValidateSharkfinPolicyRequestSchema],
    ["validate_sharkfin_policy_response", ValidateSharkfinPolicyResponseSchema],
    ["create_sharkfin_api_key_request", CreateSharkfinApiKeyRequestSchema],
    ["release_message_sender_hold_request", ReleaseMessageSenderHoldRequestSchema],
    ["user_presence", UserPresenceSchema],
    ["my_metadata_response", MyMetadataResponseSchema],
    ["reaction_wake_modes", ReactionWakeModesSchema],
    ["list_channel_watches_response", ListChannelWatchesResponseSchema],
    ["sharkfin_health", SharkfinHealthSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("tells a dry run that was left out from false", () => {
    expect(fromWireJson(RewriteMessageRefsRequestSchema, {}).dryRun).toBeUndefined();
    expect(fromWireJson(RewriteMessageRefsRequestSchema, { dry_run: false }).dryRun).toBe(false);
  });

  it("reads today's test results with Go field names", () => {
    const got = fromWireJson(ValidateSharkfinPolicyResponseSchema, {
      results: [{ Name: "n", Passed: true, Got: "deny", Want: "deny" }],
    });
    expect(got.results[0]).toMatchObject({ name: "n", passed: true, got: "deny", want: "deny" });
  });
});
