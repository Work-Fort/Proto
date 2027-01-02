import { create, equals, fromBinary, fromJson, toBinary, type JsonObject } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { CreateWorkItemRequestSchema, toWireJson } from "./index.js";

interface Vectors {
  max_key_bytes: number;
  calls: { id: string; caller: string; instance_id: string; body: JsonObject; status: number; item?: string }[];
  keys: { id: string; text: string; repeat?: number; valid: boolean }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_create_item_idempotency_v1.json", import.meta.url), "utf8"),
) as Vectors;

describe("idempotency_key of POST /v1/instances/{id}/items", () => {
  it.each(vectors.calls)("round-trips $id", ({ body }) => {
    const request = fromJson(CreateWorkItemRequestSchema, body);
    expect(request.idempotencyKey).toBe(body["idempotency_key"] ?? "");
    const again = fromBinary(CreateWorkItemRequestSchema, toBinary(CreateWorkItemRequestSchema, request));
    expect(toWireJson(CreateWorkItemRequestSchema, again)).toEqual(body);
  });

  it("answers a retry with the first item and another request with 409", () => {
    for (const [i, call] of vectors.calls.entries()) {
      const request = fromJson(CreateWorkItemRequestSchema, call.body);
      const earlier = vectors.calls.slice(0, i);
      const first = earlier.find(
        ({ caller, instance_id, body }) =>
          request.idempotencyKey !== "" &&
          caller === call.caller &&
          instance_id === call.instance_id &&
          body["idempotency_key"] === request.idempotencyKey,
      );
      if (!first) {
        expect(call.status, call.id).toBe(200);
        expect(call.item, call.id).toBeTruthy();
        expect(earlier.map(({ item }) => item), call.id).not.toContain(call.item);
      } else if (equals(CreateWorkItemRequestSchema, fromJson(CreateWorkItemRequestSchema, first.body), request)) {
        expect(call, call.id).toMatchObject({ status: 200, item: first.item });
      } else {
        expect(call.status, call.id).toBe(409);
        expect(call.item, call.id).toBeUndefined();
      }
    }
  });

  it.each(vectors.keys)("key: $id", ({ text, repeat, valid }) => {
    const idempotencyKey = text.repeat(repeat ?? 1);
    expect(Buffer.byteLength(idempotencyKey) <= vectors.max_key_bytes && !/\p{Cc}/u.test(idempotencyKey)).toBe(valid);
    const request = create(CreateWorkItemRequestSchema, { title: "Add a type", idempotencyKey });
    const again = fromBinary(CreateWorkItemRequestSchema, toBinary(CreateWorkItemRequestSchema, request));
    expect(again.idempotencyKey).toBe(idempotencyKey);
  });
});
