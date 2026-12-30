import {
  create,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonObject,
  type JsonValue,
  type MessageShape,
} from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/sharkfin_card_function_calls.json", import.meta.url),
    "utf8",
  ),
) as {
  calls: { id: string; body: JsonValue }[];
  responses: {
    id: string;
    kind: "value" | "error";
    call_function_call_id?: string;
    response: JsonValue;
    binary_hex?: string;
  }[];
  invalid_calls: { id: string; body: JsonValue }[];
  invalid_responses: { id: string; call_function_call_id?: string; response: JsonValue }[];
  refusals: { id: string; message: string; status: number; body: JsonValue }[];
  frames: { id: string; message: string; frame: JsonObject & { d: JsonValue } }[];
};

const responseSchema = proto.AgentFunctionResponseMessageSchema;

/** Reads a request by the rules of card_api.proto. */
function readCall(body: JsonValue) {
  const msg = fromJson(proto.CallCardFunctionRequestSchema, body); // refuses unknown fields
  if (!msg.revision || !msg.requestId) throw new Error("no revision or request_id");
  if (msg.messageId && (msg.channel || msg.seq)) throw new Error("the card is named twice");
  if (msg.call?.version !== "1.0") throw new Error("version is not 1.0");
  const call = msg.call.callAgentFunction;
  // Empty is valid.
  if (call?.surfaceId === undefined || call.functionCallId === undefined)
    throw new Error("no surfaceId or functionCallId");
  const { "@call": name, catalogId, args, ...rest } = call.callFunction ?? {};
  if (typeof name !== "string" || !/^[^@]/.test(name)) throw new Error("no function name, or a system function");
  if (typeof catalogId !== "string" || !catalogId) throw new Error("no catalogId");
  if (args !== undefined && (typeof args !== "object" || args === null || Array.isArray(args)))
    throw new Error("args is not an object");
  if (Object.keys(rest).length > 0) throw new Error("unknown key in callFunction");
  return msg;
}

/** Reads a response to the call `functionCallId`. */
function readResponse(json: JsonValue, functionCallId: string) {
  const msg = fromJson(responseSchema, json); // refuses unknown fields, and value with error
  const response = msg.agentFunctionResponse;
  if (msg.version !== "1.0" || response?.functionCallId !== functionCallId)
    throw new Error("another version or functionCallId");
  const { result } = response;
  if (result.case === undefined) throw new Error("neither value nor error");
  if (result.case === "error" && (result.value.code === undefined || result.value.message === undefined))
    throw new Error("error without code or message");
  return msg;
}

/** The JSON of a message after a trip through the binary format. */
function rewrite<Desc extends DescMessage>(schema: Desc, msg: MessageShape<Desc>): JsonValue {
  return proto.toWireJson(schema, fromBinary(schema, toBinary(schema, msg)));
}

describe("card function calls", () => {
  it.each(vectors.calls)("$id", ({ body }) => {
    expect(rewrite(proto.CallCardFunctionRequestSchema, readCall(body))).toStrictEqual(body);
  });

  it.each(vectors.invalid_calls)("refuses $id", ({ body }) => {
    expect(() => readCall(body)).toThrow();
  });
});

describe("card function responses", () => {
  it.each(vectors.responses)("$id", ({ kind, call_function_call_id, response, binary_hex }) => {
    const msg = readResponse(response, call_function_call_id ?? "fc-1");
    expect(msg.agentFunctionResponse?.result.case).toBe(kind);
    expect(rewrite(responseSchema, msg)).toStrictEqual(response);
    if (binary_hex !== undefined)
      expect(Buffer.from(toBinary(responseSchema, msg)).toString("hex")).toBe(binary_hex);

    // The agent's request and the viewer's answer carry it unchanged.
    const body = { call_id: "cfc_1", response };
    for (const schema of [proto.RespondCardFunctionRequestSchema, proto.CallCardFunctionResponseSchema])
      expect(rewrite<DescMessage>(schema, proto.fromWireJson<DescMessage>(schema, body))).toStrictEqual(body);
  });

  it.each(vectors.invalid_responses)("refuses $id", ({ call_function_call_id, response }) => {
    expect(() => readResponse(response, call_function_call_id ?? "fc-1")).toThrow();
  });

  it("keeps null, the value of a void function, apart from no value", () => {
    const schema = proto.FunctionResponseSchema;
    const isNull = { case: "value", value: { kind: { case: "nullValue", value: 0 } } } as const;
    const written = proto.toWireJsonString(schema, create(schema, { functionCallId: "fc-1", result: isNull }));
    expect(written).toBe('{"functionCallId":"fc-1","value":null}');
    expect(proto.fromWireJsonString(schema, written).result).toMatchObject(isNull);
    const absent = create(schema, { functionCallId: "fc-1" });
    expect(proto.toWireJsonString(schema, absent)).toBe('{"functionCallId":"fc-1"}');
  });
});

// Both refusals are 409, so a client tells them apart by `code`.
describe("card function refusals", () => {
  it.each(vectors.refusals)("$id", ({ message, status, body }) => {
    expect(status).toBe(409);
    const { code } = proto.fromWireJson(proto.CardFunctionCallConflictSchema, body);
    const schema: DescMessage = code ? proto.CardFunctionCallConflictSchema : proto.StaleCardErrorSchema;
    expect(schema.name).toBe(message);
    expect(rewrite(schema, fromJson(schema, body))).toStrictEqual(body);
  });
});

describe("card function frames", () => {
  const schemas: Record<string, DescMessage> = Object.fromEntries(
    [
      proto.SetCardFunctionHandlerRequestSchema,
      proto.SetCardFunctionHandlerResponseSchema,
      proto.CallCardFunctionRequestSchema,
      proto.CallCardFunctionResponseSchema,
      proto.RespondCardFunctionRequestSchema,
      proto.RespondCardFunctionResponseSchema,
      proto.CardFunctionCalledSchema,
      proto.CardFunctionCallConflictSchema,
      proto.StaleCardErrorSchema,
    ].map((schema) => [schema.name, schema]),
  );

  it.each(vectors.frames)("$id", ({ message, frame }) => {
    expect(rewrite(proto.SocketFrameSchema, fromJson(proto.SocketFrameSchema, frame))).toStrictEqual(frame);
    const schema = schemas[message];
    if (!schema) throw new Error(`unknown message ${message}`);
    expect(rewrite(schema, fromJson(schema, frame.d))).toStrictEqual(frame.d);
  });

  it("has a frame with every message", () => {
    expect(new Set(vectors.frames.map((f) => f.message))).toEqual(new Set(Object.keys(schemas)));
  });
});
