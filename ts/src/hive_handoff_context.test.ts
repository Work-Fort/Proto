import { fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_handoff_context.json", import.meta.url), "utf8"),
) as {
  provisioning: (Vector & { context_ref: string; note_version: string })[];
  puts: (Vector & { context_ref: string })[];
  notes: (Vector & { note_version: string })[];
  same_session: { id: string; writes: { request: JsonValue; answer: JsonValue }[] }[];
  rewrites: (Vector & { type: string; written: JsonValue })[];
  put_rules: { id: string; proof: string; stored: string; replaces_verified: boolean; verified_after: boolean }[];
  delete_rules: { id: string; stored: string; if_match: string | null; deleted: boolean }[];
};

/** Reads a body and checks what is written after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue, written = body): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg;
}

/** Reads a note and checks that nothing in it is a writer proof. */
function note(body: JsonValue) {
  expect(JSON.stringify(body)).not.toContain("context_ref");
  return check(proto.AgentHandoffSchema, body);
}

describe("handoff context vectors", () => {
  it("has vectors", () => {
    for (const list of Object.values(vectors)) {
      if (Array.isArray(list)) expect(list.length).toBeGreaterThan(0);
    }
  });

  it.each(vectors.provisioning)("provisioning $id", ({ body, context_ref, note_version }) => {
    const msg = check(proto.ProvisioningResponseSchema, body);
    expect(msg.handoffContextRef).toBe(context_ref);
    expect(msg.handoff?.noteVersion ?? "").toBe(note_version);
    if (msg.handoff) note(proto.toWireJson(proto.AgentHandoffSchema, msg.handoff));
  });

  it.each(vectors.puts)("put $id", ({ body, context_ref }) => {
    expect(check(proto.PutHandoffRequestSchema, body).contextRef).toBe(context_ref);
  });

  it.each(vectors.notes)("note $id", ({ body, note_version }) => {
    expect(note(body).noteVersion).toBe(note_version);
  });

  it.each(vectors.same_session)("same session $id", ({ writes }) => {
    const proofs = new Set(writes.map((w) => check(proto.PutHandoffRequestSchema, w.request).contextRef));
    const versions = new Set(writes.map((w) => note(w.answer).noteVersion));
    expect(writes.length).toBeGreaterThan(1);
    expect(proofs.size).toBe(1);
    expect(versions.size).toBe(writes.length);
    expect(versions).not.toContain("");
  });

  it.each(vectors.rewrites)("rewrite $id", ({ type, body, written }) => {
    const schema = [proto.PutHandoffRequestSchema, proto.AgentHandoffSchema, proto.ProvisioningResponseSchema].find(
      (s) => s.typeName === type,
    );
    check(schema!, body, written);
  });

  it.each(vectors.put_rules)("put rule $id", ({ proof, stored, replaces_verified, verified_after }) => {
    const [current, verified] = [proof === "current", stored === "verified"];
    expect(replaces_verified).toBe(current && verified);
    expect(verified_after).toBe(current || verified);
  });

  it.each(vectors.delete_rules)("delete rule $id", ({ stored, if_match, deleted }) => {
    expect(deleted).toBe(if_match === `"${stored}"`);
  });
});
