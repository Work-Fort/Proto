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
