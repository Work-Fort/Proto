import { create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_profile_status.json", import.meta.url), "utf8"),
) as {
  messages: { id: string; type: string; body: JsonValue }[];
  frames: { type: string; d: JsonValue }[];
  fields: Record<string, string[]>;
};

const schemas: Record<string, DescMessage> = {
  UserStatus: proto.UserStatusSchema,
  MyAvatarResponse: proto.MyAvatarResponseSchema,
  MyStatus: proto.MyStatusSchema,
  SetMyStatusRequest: proto.SetMyStatusRequestSchema,
  AutoAwayPolicy: proto.AutoAwayPolicySchema,
  SetAutoAwayPolicyRequest: proto.SetAutoAwayPolicyRequestSchema,
  AutoAwayPreference: proto.AutoAwayPreferenceSchema,
  SetMyAutoAwayRequest: proto.SetMyAutoAwayRequestSchema,
  MyAutoAwayResponse: proto.MyAutoAwayResponseSchema,
  UserProfileUpdated: proto.UserProfileUpdatedSchema,
  UiActivityEvent: proto.UiActivityEventSchema,
  ChatUser: proto.ChatUserSchema,
  UserPresence: proto.UserPresenceSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("profile and auto-away messages", () => {
  it.each(vectors.messages)("$id", ({ type, body }) => {
    const schema = schemaOf(type);
    const message = fromJson(schema, body);
    expect(proto.toWireJson(schema, message)).toEqual(body);
    expect(fromBinary(schema, toBinary(schema, message))).toEqual(message);
  });

  it("have a case and the agreed fields", () => {
    expect(Object.keys(vectors.fields).sort()).toEqual(Object.keys(schemas).sort());
    expect(new Set(vectors.messages.map((m) => m.type))).toEqual(new Set(Object.keys(schemas)));
    for (const [type, names] of Object.entries(vectors.fields)) {
      const fields = schemaOf(type).fields.map((f) => [f.number, f.name]);
      expect(fields, type).toEqual(names.map((name, i) => [i + 1, name]));
    }
  });
});

it.each(["UserStatus", "UserProfileUpdated", "ChatUser", "UserPresence"])("%s can't carry appear_offline", (type) => {
  const schema = schemaOf(type);
  expect(schema.fields.map((f) => f.name)).not.toContain("appear_offline");
  expect(() => fromJson(schema, { appear_offline: true })).toThrow();
});

it.each(["", "Sam Rivera"])("a chat user has the display name '%s', omitted when empty", (displayName) => {
  const schema = proto.ChatUserSchema;
  const body: JsonValue = { username: "sam", ...(displayName === "" ? {} : { display_name: displayName }) };
  expect(fromJson(schema, body).displayName).toBe(displayName);
  expect(proto.toWireJson(schema, create(schema, { username: "sam", displayName }))).toEqual(body);
});

it.each([undefined, false, true])("a status request keeps appear_offline %s", (appearOffline) => {
  const schema = proto.SetMyStatusRequestSchema;
  const body: JsonValue = { text: "Lunch", ...(appearOffline === undefined ? {} : { appear_offline: appearOffline }) };
  expect(fromJson(schema, body).appearOffline).toBe(appearOffline);
  expect(proto.toWireJson(schema, create(schema, { text: "Lunch", appearOffline }))).toEqual(body);
});

describe.each([undefined, 0, 900])("the timeout %s", (timeoutSeconds) => {
  const body: JsonValue = timeoutSeconds === undefined ? {} : { timeout_seconds: timeoutSeconds };

  it("is kept in a preference", () => {
    const schema = proto.AutoAwayPreferenceSchema;
    expect(fromJson(schema, body).timeoutSeconds).toBe(timeoutSeconds);
    expect(proto.toWireJson(schema, create(schema, { timeoutSeconds }))).toEqual(body);
  });

  it("is kept in a request", () => {
    const schema = proto.SetMyAutoAwayRequestSchema;
    expect(fromJson(schema, body).timeoutSeconds).toBe(timeoutSeconds);
    expect(proto.toWireJson(schema, create(schema, { timeoutSeconds }))).toEqual(body);
  });
});

describe("profile and activity events", () => {
  const events: Record<string, DescMessage> = {
    "user_profile.updated": proto.UserProfileUpdatedSchema,
    ui_activity: proto.UiActivityEventSchema,
  };

  it("cover both types", () => {
    expect(vectors.frames.map((f) => f.type).sort()).toEqual(Object.keys(events).sort());
  });

  it.each(vectors.frames)("$type", (raw) => {
    const frame = fromJson(proto.SocketFrameSchema, raw as unknown as JsonValue);
    expect(frame.ref).toBe("");
    expect(frame.ok).toBeUndefined();
    const schema = events[frame.type];
    if (!schema) throw new Error(`unknown event ${frame.type}`);
    expect(proto.toWireJson(schema, fromJson(schema, raw.d))).toEqual(raw.d);
  });
});
