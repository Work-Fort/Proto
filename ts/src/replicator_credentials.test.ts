import {
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonValue,
  type MessageShape,
} from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Case {
  id: string;
  body: JsonValue;
  binary_hex: string;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_credentials_v1.json", import.meta.url), "utf8"),
) as {
  summaries: (Case & { may_ask: boolean })[];
  statuses: (Case & { may_ask: boolean })[];
  unknown_modes: { id: string; body: JsonValue; number: number }[];
  requests: Case[];
  invalid_requests: { id: string; body: JsonValue }[];
  responses: Case[];
  invalid_responses: { id: string; body: JsonValue }[];
  fields: Record<string, string[]>;
};

const { PrinterManagementMode, UpdatePrinterCredentialsRequestSchema, UpdatePrinterCredentialsResponseSchema } = proto;

/** Strict JSON -> binary -> message, checking the bytes and the JSON it gives again. */
function roundTrip<Desc extends DescMessage>(schema: Desc, { body, binary_hex }: Case): MessageShape<Desc> {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Whether a client may ask a person for the access code. Only DIRECT allows it. */
function mayAsk(p: proto.PrinterSummary | proto.PrinterStatus): boolean {
  return p.managementMode === PrinterManagementMode.DIRECT;
}

describe("printer management mode", () => {
  it.each(vectors.summaries)("summary, $id", (c) => {
    expect(mayAsk(roundTrip(proto.PrinterSummarySchema, c))).toBe(c.may_ask);
  });

  it.each(vectors.statuses)("status, $id", (c) => {
    expect(mayAsk(roundTrip(proto.PrinterStatusSchema, c))).toBe(c.may_ask);
  });

  it.each(vectors.unknown_modes)("unknown $id is never direct", ({ body, number }) => {
    const msg = proto.fromWireJson(proto.PrinterSummarySchema, body);
    expect(msg.managementMode).toBe(number);
    expect(mayAsk(msg)).toBe(false);
  });
});

describe("printer credential updates", () => {
  it.each(vectors.requests)("request, $id", (c) => {
    expect(roundTrip(UpdatePrinterCredentialsRequestSchema, c).accessCode).not.toBe("");
  });

  it.each(vectors.invalid_requests)("never $id", ({ body }) => {
    const read = () => {
      if (fromJson(UpdatePrinterCredentialsRequestSchema, body).accessCode === "") throw new Error("no access_code");
    };
    expect(read).toThrow();
  });

  it.each(vectors.responses)("response, $id", (c) => {
    const msg = roundTrip(UpdatePrinterCredentialsResponseSchema, c);
    expect(msg.printerId).not.toBe("");
    expect(msg.verified).toBe(!msg.forced);
  });

  it.each(vectors.invalid_responses)("never $id", ({ body }) => {
    const msg = fromJson(UpdatePrinterCredentialsResponseSchema, body);
    expect(msg.printerId !== "" && msg.verified !== msg.forced).toBe(false);
  });
});

// No address or serial number gets in unnoticed.
it("has only the known fields in credentials.proto", () => {
  const file = proto.file_workfort_replicator_v1_credentials;
  expect(file.services).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
