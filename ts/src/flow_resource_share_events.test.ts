import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { timestampDate } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
  written?: JsonValue;
}

const { requests, responses, session_grants } = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_resource_share_events.json", import.meta.url), "utf8"),
) as {
  requests: (Vector & { action: string; expires_at: string | null; online_only: boolean })[];
  responses: (Vector & { status: string; wake_id: string })[];
  session_grants: (Vector & { notify_direct: boolean })[];
};

/** Reads the body through JSON and binary, and checks how it is written again. */
function read<T extends DescMessage>(schema: T, { body, written }: Vector): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written ?? body);
  return msg;
}

describe("resource share event vectors", () => {
  it.each(requests)("request $id", (vector) => {
    const msg = read(proto.CreateResourceShareEventRequestSchema, vector);
    expect(msg.action).toBe(vector.action);
    expect(msg.onlineOnly).toBe(vector.online_only);
    expect(msg.expiresAt && timestampDate(msg.expiresAt)).toEqual(
      vector.expires_at === null ? undefined : new Date(vector.expires_at),
    );
  });

  it("covers shares with and without expiry, and an online-only revocation", () => {
    const kinds = requests.map((r) => `${r.action} ${r.expires_at !== null} ${r.online_only}`);
    expect(kinds).toEqual(expect.arrayContaining(["shared false false", "shared true false", "revoked false true"]));
  });

  it.each(responses)("response $id", (vector) => {
    const msg = read(proto.CreateResourceShareEventResponseSchema, vector);
    expect(msg.status).toBe(vector.status);
    expect(msg.wakeId).toBe(vector.wake_id);
    expect(msg.wakeId !== "").toBe(["queued", "delivered"].includes(msg.status));
  });

  it("covers every status", () => {
    expect(responses.map((r) => r.status)).toEqual([
      "delivered",
      "queued",
      "coalesced",
      "suppressed",
      "ignored_offline",
    ]);
  });

  it.each(session_grants)("session grants $id", (vector) => {
    const msg = read(proto.PutRemoteDeviceSessionGrantsRequestSchema, vector);
    expect(msg.notifyDirect).toBe(vector.notify_direct);
  });
});
