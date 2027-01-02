import { fromBinary, fromJson, fromJsonString, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const { domain_prefix, public_key, signed, messages } = JSON.parse(
  readFileSync(new URL("../../contract-tests/pylon_maintenance_notices_v1.json", import.meta.url), "utf8"),
) as {
  domain_prefix: string;
  public_key: string;
  signed: { id: string; body: JsonValue; verifies: boolean; payload?: JsonValue; unknown_field?: string }[];
  messages: { id: string; type: keyof typeof schemas; body: JsonValue; written?: JsonValue }[];
};

const schemas = {
  PutMaintenanceNoticeResponse: proto.PutMaintenanceNoticeResponseSchema,
  ListMaintenanceNoticesResponse: proto.ListMaintenanceNoticesResponseSchema,
  DismissMaintenanceNoticeRequest: proto.DismissMaintenanceNoticeRequestSchema,
  ServiceList: proto.ServiceListSchema,
};

/** Reads the body through JSON and binary, and checks how it is written again. */
function read<T extends DescMessage>(schema: T, body: JsonValue, written = body): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg;
}

function message<T extends DescMessage>(schema: T, id: string): MessageShape<T> {
  const vector = messages.find((v) => v.id === id);
  if (!vector) throw new Error(`no vector ${id}`);
  return read(schema, vector.body, vector.written);
}

describe("maintenance notice vectors", () => {
  const key = createPublicKey({
    format: "jwk",
    key: { kty: "OKP", crv: "Ed25519", x: Buffer.from(public_key, "base64").toString("base64url") },
  });

  it.each(signed)("signed $id", ({ body, verifies, payload: content, unknown_field }) => {
    const { keyId, payload, signature } = read(proto.SignedMaintenanceNoticeSchema, body);
    expect(keyId).not.toBe("");
    const bytes = Buffer.concat([Buffer.from(domain_prefix), payload]);
    expect(signature.length === 64 && verify(null, bytes, key, signature)).toBe(verifies);
    if (!verifies) return;

    // Decoded only after verifying, and strictly: fromWireJson ignores unknown fields.
    const schema = proto.MaintenanceNoticePayloadSchema;
    const text = Buffer.from(payload).toString("utf8");
    if (unknown_field !== undefined) {
      expect(() => fromJsonString(schema, text)).toThrow(unknown_field);
      expect(() => proto.fromWireJson(schema, JSON.parse(text) as JsonValue)).not.toThrow();
      return;
    }
    if (content === undefined) throw new Error("the vector has no payload");
    const want = read(schema, content);
    expect(fromJsonString(schema, text)).toEqual(want);
    // What a signer writes is these bytes.
    expect(proto.toWireJsonString(schema, want)).toBe(text);
    expect(want.keyId).toBe(keyId);
  });

  it("publishes and revokes", () => {
    const actions = signed.flatMap(({ payload }) =>
      payload === undefined ? [] : [read(proto.MaintenanceNoticePayloadSchema, payload).action],
    );
    expect(actions).toEqual([proto.MaintenanceNoticeAction.PUBLISH, proto.MaintenanceNoticeAction.REVOKE]);
  });

  it.each(messages)("$type $id", ({ type, body, written }) => {
    read<DescMessage>(schemas[type], body, written);
  });

  it("has a notice unless it was revoked", () => {
    const published = message(proto.PutMaintenanceNoticeResponseSchema, "put-published");
    expect(published.revoked).toBe(false);
    expect(published.notice?.revision).toBe(published.revision);
    const revoked = message(proto.PutMaintenanceNoticeResponseSchema, "put-revoked");
    expect(revoked.revoked).toBe(true);
    expect(revoked.notice).toBeUndefined();
  });

  it("keeps every digit of a revision", () => {
    const { notices } = message(proto.ListMaintenanceNoticesResponseSchema, "list");
    expect(notices[0]?.revision).toBe(18446744073709551615n);
    expect(notices[0]?.kind).toBe(proto.MaintenanceNoticeKind.SECURITY_PATCH);
    expect(notices[0]?.severity).toBe(proto.MaintenanceNoticeSeverity.URGENT);
    expect(message(proto.DismissMaintenanceNoticeRequestSchema, "dismiss-large-revision").revision).toBe(9007199254740993n);
  });

  it("is on the service list", () => {
    expect(message(proto.ServiceListSchema, "services").maintenanceNotices).toHaveLength(1);
    expect(message(proto.ServiceListSchema, "services-none").maintenanceNotices).toEqual([]);
  });
});
