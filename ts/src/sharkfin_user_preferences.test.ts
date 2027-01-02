import { create, fromJson, toJson, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_user_preferences.json", import.meta.url), "utf8"),
) as {
  defaults: JsonValue;
  preferences: { id: string; body: JsonValue; decisions_newest_first: boolean }[];
  updates: { id: string; before?: JsonValue; body: JsonValue; after: JsonValue; event?: JsonValue }[];
  invalid_updates: { id: string; body: JsonValue }[];
};

const preferencesSchema = proto.SharkfinUserPreferencesSchema;
const requestSchema = proto.SharkfinUpdateUserPreferencesRequestSchema;
const eventSchema = proto.UserPreferencesUpdatedEventSchema;

// As Sharkfin writes its answers: every field, also when false.
const written = { useProtoFieldName: true, alwaysEmitImplicit: true };

describe("Sharkfin user preferences", () => {
  it("keeps the plain names for Flow's and Uplink's", () => {
    expect(proto.UserPreferencesSchema.typeName).toBe("workfort.flow.v1.UserPreferences");
    expect(preferencesSchema.typeName).toBe("workfort.sharkfin.v1.UserPreferences");
    expect(proto.UpdateUserPreferencesRequestSchema.typeName).toBe("workfort.uplink.v1.UpdateUserPreferencesRequest");
    expect(requestSchema.typeName).toBe("workfort.sharkfin.v1.UpdateUserPreferencesRequest");
  });

  it.each(vectors.preferences)("reads and writes $id", ({ body, decisions_newest_first }) => {
    const prefs = fromJson(preferencesSchema, body);
    expect(prefs.decisionsNewestFirst).toBe(decisions_newest_first);
    expect(toJson(preferencesSchema, prefs, written)).toEqual(body);
  });

  it.each(vectors.updates)("updates: $id", ({ before, body, after, event }) => {
    const req = fromJson(requestSchema, body);
    // An explicit false must survive the client's own encoding.
    expect(toJson(requestSchema, req, { useProtoFieldName: true })).toEqual(body);

    const prefs = fromJson(preferencesSchema, before ?? vectors.defaults);
    prefs.decisionsNewestFirst = req.decisionsNewestFirst ?? prefs.decisionsNewestFirst;
    expect(toJson(preferencesSchema, prefs, written)).toEqual(after);
    if (event !== undefined) {
      expect(toJson(eventSchema, create(eventSchema, { preferences: prefs }), written)).toEqual(event);
      expect(fromJson(eventSchema, event).preferences).toEqual(prefs);
    }
  });

  it.each(vectors.invalid_updates)("refuses $id", ({ body }) => {
    expect(() => fromJson(requestSchema, body)).toThrow();
  });
});
