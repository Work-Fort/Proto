import { create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_live_design.json", import.meta.url), "utf8"),
) as {
  cache_control: string;
  messages: { id: string; type: string; body: JsonValue }[];
  frames: { type: string; d: JsonValue }[];
  not_allowed: JsonValue[];
  not_writable: JsonValue[];
  session_with_two_sources: JsonValue;
  fields: Record<string, string[]>;
};

const schemas: Record<string, DescMessage> = {
  LiveDesignSession: proto.LiveDesignSessionSchema,
  StartLiveDesignRequest: proto.StartLiveDesignRequestSchema,
  PublishLiveDesignRevisionRequest: proto.PublishLiveDesignRevisionRequestSchema,
  EndLiveDesignRequest: proto.EndLiveDesignRequestSchema,
  ListLiveDesignsResponse: proto.ListLiveDesignsResponseSchema,
  ReportLiveDesignErrorRequest: proto.ReportLiveDesignErrorRequestSchema,
  ReportLiveDesignErrorResponse: proto.ReportLiveDesignErrorResponseSchema,
  CheckLiveDesignAccessRequest: proto.CheckLiveDesignAccessRequestSchema,
  CheckLiveDesignAccessResponse: proto.CheckLiveDesignAccessResponseSchema,
  CheckLiveDesignOwnerSessionRequest: proto.CheckLiveDesignOwnerSessionRequestSchema,
  CheckLiveDesignOwnerSessionResponse: proto.CheckLiveDesignOwnerSessionResponseSchema,
  LiveDesignChanged: proto.LiveDesignChangedSchema,
  LiveDesignError: proto.LiveDesignErrorSchema,
};

function schemaOf(type: string): DescMessage {
  const schema = schemas[type];
  if (!schema) throw new Error(`no schema for ${type}`);
  return schema;
}

describe("live design messages", () => {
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
    expect(vectors.cache_control).toBe("private, no-store");
  });
});

describe("live design sessions", () => {
  const sessions = vectors.messages
    .filter((m) => m.type === "LiveDesignSession")
    .map(({ id, body }) => ({ id, session: fromJson(proto.LiveDesignSessionSchema, body) }));

  it.each(sessions)("$id: the source matches the kind", ({ session }) => {
    expect(session.source.case).toBe(session.kind === "artifact" ? "attachmentId" : "previewRef");
    expect(session.revision).toBeGreaterThanOrEqual(1n);
    expect(session.endedAt !== "").toBe(session.status === "ended");
  });

  it("can_write is only on a live session, and false is left out", () => {
    const writable = sessions.filter(({ session }) => session.canWrite);
    expect(writable.map(({ session }) => session.status)).toEqual(["live"]);
    for (const body of vectors.not_writable) {
      const session = fromJson(proto.LiveDesignSessionSchema, body);
      expect(session.canWrite).toBe(false);
      expect(proto.toWireJson(proto.LiveDesignSessionSchema, session)).toEqual({});
      const answer = fromJson(proto.CheckLiveDesignOwnerSessionResponseSchema, body);
      expect(answer.canWrite).toBe(false);
      expect(proto.toWireJson(proto.CheckLiveDesignOwnerSessionResponseSchema, answer)).toEqual({});
    }
  });

  it("can_write is never in a list or an event", () => {
    const shared = [
      ...vectors.messages
        .filter((m) => m.type === "ListLiveDesignsResponse")
        .flatMap((m) => fromJson(proto.ListLiveDesignsResponseSchema, m.body).sessions),
      ...vectors.messages
        .filter((m) => m.type === "LiveDesignChanged")
        .map((m) => fromJson(proto.LiveDesignChangedSchema, m.body).session),
      ...vectors.frames
        .filter((f) => f.type === "live_design.changed")
        .map((f) => fromJson(proto.LiveDesignChangedSchema, f.d).session),
    ];
    expect(shared.length).toBeGreaterThan(0);
    for (const session of shared) expect(session?.canWrite).toBe(false);
  });

  it("keeps large revisions exact", () => {
    expect(sessions[0]?.session.revision).toBe(9007199254740993n);
  });

  it("has one source", () => {
    expect(() => fromJson(proto.LiveDesignSessionSchema, vectors.session_with_two_sources)).toThrow();
  });
});

it("a publish tells absent from empty", () => {
  const schema = proto.PublishLiveDesignRevisionRequestSchema;
  expect(proto.toWireJson(schema, create(schema))).toEqual({});
  expect(proto.toWireJson(schema, create(schema, { revision: 0n, title: "" }))).toEqual({ revision: "0", title: "" });
});

it("an access check that isn't a yes is always {}", () => {
  const schema = proto.CheckLiveDesignAccessResponseSchema;
  for (const body of vectors.not_allowed) {
    const res = fromJson(schema, body);
    expect(res.allowed).toBe(false);
    expect(proto.toWireJson(schema, res)).toEqual({});
  }
});

it("an owner check has three outcomes, and only live names a session or lets its owner write", () => {
  const answers = vectors.messages
    .filter((m) => m.type === "CheckLiveDesignOwnerSessionResponse")
    .map((m) => fromJson(proto.CheckLiveDesignOwnerSessionResponseSchema, m.body));
  expect(new Set(answers.map((a) => a.outcome))).toEqual(new Set(["inactive", "indeterminate", "live"]));
  const live = answers.filter((a) => a.outcome === "live");
  expect(new Set(live.map((a) => a.canWrite))).toEqual(new Set([true, false]));
  for (const { outcome, status, sessionId, canWrite } of answers) {
    if (outcome !== "live") expect(canWrite).toBe(false);
    expect(status).toBe(outcome === "live" ? "live" : "");
    expect(sessionId !== "").toBe(outcome === "live");
  }
});

describe("live design events", () => {
  const events: Record<string, DescMessage> = {
    "live_design.changed": proto.LiveDesignChangedSchema,
    "live_design.error": proto.LiveDesignErrorSchema,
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
