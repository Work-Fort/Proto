import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ActionSummarySchema,
  GetMyPreferencesResponseSchema,
  UpdateMyPreferencesRequestSchema,
  UpdateMyPreferencesResponseSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("user preferences", () => {
  it("tells a set window from none", () => {
    const set = read(GetMyPreferencesResponseSchema, "get_my_preferences_response.json");
    expect(set.preferences?.badgeDueWithin?.seconds).toBe(86400n);
    const unset = read(GetMyPreferencesResponseSchema, "get_my_preferences_response_unset.json");
    expect(unset.preferences).toBeDefined();
    expect(unset.preferences?.badgeDueWithin).toBeUndefined();
  });

  it("sets and clears the window", () => {
    const set = read(UpdateMyPreferencesRequestSchema, "update_my_preferences_request.json");
    expect(set.preferences?.badgeDueWithin?.seconds).toBe(86400n);
    expect(set.clearBadgeDueWithin).toBe(false);
    const clear = read(UpdateMyPreferencesRequestSchema, "update_my_preferences_request_clear.json");
    expect(clear.preferences).toBeUndefined();
    expect(clear.clearBadgeDueWithin).toBe(true);
    const stored = read(UpdateMyPreferencesResponseSchema, "update_my_preferences_response.json");
    expect(stored.preferences?.badgeDueWithin?.seconds).toBe(86400n);
  });
});

describe("notice mentions", () => {
  it("tells off from not set", () => {
    const set = read(UpdateMyPreferencesRequestSchema, "update_my_preferences_request_notice_mentions.json");
    expect(set.preferences?.noticeMentions?.comments).toBe(true);
    expect(set.preferences?.noticeMentions?.status).toBe(false);
    expect(set.preferences?.noticeMentions?.reviews).toBeUndefined();
    const clear = read(UpdateMyPreferencesRequestSchema, "update_my_preferences_request_clear_notice_mentions.json");
    expect(clear.clearNoticeMentions).toBe(true);
  });
});

describe("action summary", () => {
  it("has due_soon_count only with a window", () => {
    expect(read(ActionSummarySchema, "action_summary.json").dueSoonCount).toBeUndefined();
    const windowed = read(ActionSummarySchema, "action_summary_window.json");
    expect(windowed.totalCount).toBe(1);
    expect(windowed.dueSoonCount).toBe(0);
  });
});
