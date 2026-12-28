import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

interface Call {
  caller: string;
  combine_grants: string[];
  factory_grants: string[] | "unavailable";
  deleted_image_repositories?: string[];
  request?: JsonValue;
  status: number;
  type: string;
  body: JsonValue;
}

interface Sequence {
  id: string;
  calls: Call[];
}

const { messages, requests, errors, sequences, same_answer } = JSON.parse(
  readFileSync(new URL("../../contract-tests/build_receipts.json", import.meta.url), "utf8"),
) as {
  messages: Vector[];
  requests: Vector[];
  errors: { status: number; body: JsonValue }[];
  sequences: Sequence[];
  same_answer: [string, string][];
};

const schemas = new Map<string, DescMessage>(
  [
    proto.BuildReceiptSchema,
    proto.ListBuildReceiptsResponseSchema,
    proto.VerifyBuildReceiptRequestSchema,
    proto.BuildReceiptErrorSchema,
  ].map((s) => [s.typeName, s]),
);

function check(type: string, body: JsonValue) {
  const desc = schemas.get(type)!;
  const copy = fromBinary(desc, toBinary(desc, fromJson(desc, body)));
  expect(proto.toWireJson(desc, copy)).toEqual(body);
}

function receipts({ type, body }: Call): proto.BuildReceipt[] {
  if (type === proto.BuildReceiptSchema.typeName) return [fromJson(proto.BuildReceiptSchema, body)];
  if (type === proto.ListBuildReceiptsResponseSchema.typeName) {
    return fromJson(proto.ListBuildReceiptsResponseSchema, body).receipts;
  }
  return [];
}

describe("build receipt vectors", () => {
  it.each(messages)("message $id", ({ type, body }) => check(type, body));
  it.each(requests)("request $id", ({ type, body }) => check(type, body));
  it.each(errors)("error $body.code", ({ body }) => check(proto.BuildReceiptErrorSchema.typeName, body));

  it.each(sequences)("sequence $id shows only what both grants allow", ({ calls }) => {
    for (const call of calls) {
      check(call.type, call.body);
      if (call.request) check(proto.VerifyBuildReceiptRequestSchema.typeName, call.request);
      if (call.factory_grants === "unavailable") expect(call.status).toBeGreaterThanOrEqual(400);
      for (const r of receipts(call)) {
        expect(call.combine_grants).toContain(`repo:read:${r.repoId}`);
        if (call.request) expect(call.combine_grants).toContain(`build_receipt:verify:${r.repoId}`);
        const deleted = call.deleted_image_repositories?.includes(r.imageRepoId);
        expect(
          call.factory_grants.includes(`namespace:${r.namespaceId}`) ||
            (!deleted && call.factory_grants.includes(`repository:${r.imageRepoId}`)),
        ).toBe(true);
      }
    }
  });

  it.each(sequences)("sequence $id has one unchanging receipt for each output", ({ calls }) => {
    const seen = new Map<string, proto.BuildReceipt>();
    for (const r of calls.flatMap(receipts)) {
      const output = JSON.stringify([r.repoId, r.buildJobId, r.attempt, r.outputKey]);
      expect(r).toEqual(seen.get(output) ?? r);
      seen.set(output, r);
    }
  });

  it.each(same_answer)("answers %s like %s", (hidden, missing) => {
    const last = (id: string) => sequences.find((s) => s.id === id)!.calls.at(-1)!;
    const answer = ({ status, type, body }: Call) => ({ status, type, body });
    expect(answer(last(hidden))).toEqual(answer(last(missing)));
    expect(last(hidden).status).toBeGreaterThanOrEqual(400);
  });

  it("reads an unknown error code as none", () => {
    const { code } = proto.fromWireJson(proto.BuildReceiptErrorSchema, { code: "BUILD_RECEIPT_ERROR_CODE_FUTURE" });
    expect(code).toBe(proto.BuildReceiptErrorCode.UNSPECIFIED);
  });
});
