import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Message {
  id: string;
  body: JsonValue;
  binary_hex: string;
}
interface Sequence {
  id: string;
  messages: string[];
  error?: string;
}
interface Outcome {
  id: string;
  messages: string[];
  valid: boolean;
  usable: boolean;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_exec_stream.json", import.meta.url), "utf8"),
) as {
  client_messages: Message[];
  server_messages: Message[];
  client_sequences: Sequence[];
  outcomes: Outcome[];
};

const clientSchema = proto.ExecStreamClientMessageSchema;
const serverSchema = proto.ExecStreamServerMessageSchema;

const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const unhex = (text: string) => new Uint8Array(Buffer.from(text, "hex"));

function find(messages: Message[], id: string): Uint8Array {
  const vector = messages.find((m) => m.id === id);
  if (!vector) throw new Error(`no message ${id}`);
  return unhex(vector.binary_hex);
}
const client = (id: string) => fromBinary(clientSchema, find(vectors.client_messages, id));
const server = (id: string) => fromBinary(serverSchema, find(vectors.server_messages, id));

/** The code that a sequence from the caller is rejected with, if any. */
function rejection(messages: proto.ExecStreamClientMessage[]): string | undefined {
  let started = false;
  let eof = false;
  for (const { payload } of messages) {
    if (payload.case === "start") {
      if (started) return "protocol_error";
      if (payload.value.cmd.length === 0) return "invalid_argument";
      started = true;
      eof = payload.value.stdinEof;
      continue;
    }
    if (!started) return "protocol_error";
    switch (payload.case) {
      case "stdin":
        if (eof) return "protocol_error";
        break;
      case "stdinEof":
        if (eof || !payload.value) return "protocol_error";
        eof = true;
        break;
      case "cancel":
        if (!payload.value) return "protocol_error";
        break;
      default:
        return "protocol_error";
    }
  }
  return undefined;
}

/** Whether the messages from Nexus are complete, and whether the output may be used. */
function outcome(messages: proto.ExecStreamServerMessage[]) {
  const terminal = messages.findIndex(({ payload }) => payload.case === "exit" || payload.case === "error");
  if (terminal < 0 || terminal !== messages.length - 1) return { valid: false, usable: false };
  const { payload } = messages[terminal]!;
  const usable =
    payload.case === "exit" && payload.value.exitCode === 0 && !payload.value.timedOut && !payload.value.truncated;
  return { valid: true, usable };
}

describe("exec stream vectors", () => {
  it.each(vectors.client_messages)("client message $id", ({ body, binary_hex }) => {
    const msg = fromBinary(clientSchema, unhex(binary_hex));
    expect(proto.toWireJson(clientSchema, msg)).toEqual(body);
    expect(hex(toBinary(clientSchema, msg))).toBe(binary_hex);
    expect(hex(toBinary(clientSchema, fromJson(clientSchema, body)))).toBe(binary_hex);
  });

  it.each(vectors.server_messages)("server message $id", ({ body, binary_hex }) => {
    const msg = fromBinary(serverSchema, unhex(binary_hex));
    expect(proto.toWireJson(serverSchema, msg)).toEqual(body);
    expect(hex(toBinary(serverSchema, msg))).toBe(binary_hex);
    expect(hex(toBinary(serverSchema, fromJson(serverSchema, body)))).toBe(binary_hex);
  });

  it("keeps bytes that aren't UTF-8", () => {
    const notUtf8 = new Uint8Array([0x00, 0xff, 0xfe, 0x80, 0xc3, 0x28, 0x0a, 0x0d]);
    const all = Uint8Array.from({ length: 256 }, (_, i) => i);
    for (const [suffix, value] of [["raw", notUtf8], ["all-bytes", all]] as const) {
      expect(client(`stdin-${suffix}`).payload).toEqual({ case: "stdin", value });
      expect(server(`stdout-${suffix}`).payload).toEqual({ case: "stdout", value });
      expect(server(`stderr-${suffix}`).payload).toEqual({ case: "stderr", value });
    }
  });

  it.each(vectors.client_sequences)("client sequence $id", ({ messages, error }) => {
    const decoded = messages.map(client);
    expect(rejection(decoded)).toBe(error);
    expect(rejection(decoded.slice(0, -1))).toBeUndefined();
  });

  it.each(vectors.outcomes)("outcome $id", ({ messages, valid, usable }) => {
    expect(outcome(messages.map(server))).toEqual({ valid, usable });
  });

  it("covers every payload", () => {
    const cases = (messages: Message[], schema: typeof clientSchema | typeof serverSchema) =>
      new Set(messages.map((m) => fromBinary(schema, unhex(m.binary_hex)).payload.case));
    for (const [messages, schema] of [
      [vectors.client_messages, clientSchema],
      [vectors.server_messages, serverSchema],
    ] as const) {
      const covered = cases(messages, schema);
      for (const field of schema.fields) expect(covered).toContain(field.localName);
    }
  });
});
