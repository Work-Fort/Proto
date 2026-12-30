import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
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
  cancelled?: boolean;
  messages: string[];
  valid: boolean;
  success: boolean;
  error?: string;
}

interface Config {
  id: string;
  type: string;
  // As text: one is more than a JSON number can hold exactly.
  limits?: Record<"max_input_bytes" | "max_output_bytes" | "max_message_bytes", string>;
  /** Nexus refuses the whole body; there are no limits then. */
  refused?: boolean;
  body: JsonValue;
  written?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_exec_stream.json", import.meta.url), "utf8"),
) as {
  client_messages: Message[];
  server_messages: Message[];
  client_sequences: Sequence[];
  outcomes: Outcome[];
  configs: Config[];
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

// The defaults of ExecConfig, as config_api.proto documents them.
const defaults = { input: 1n << 30n, output: 1n << 30n, message: 4n << 20n };

/** The code that a sequence from the caller is rejected with, if any. */
function rejection(messages: proto.ExecStreamClientMessage[]): string | undefined {
  let started = false;
  let eof = false;
  let cancelled = false;
  for (const { payload } of messages) {
    if (cancelled) return "protocol_error";
    if (payload.case === "start") {
      if (started) return "protocol_error";
      const { cmd, timeoutSec, maxOutputBytes } = payload.value;
      if (cmd.length === 0 || timeoutSec < 0 || maxOutputBytes < 0n || maxOutputBytes > defaults.output) {
        return "invalid_argument";
      }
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
        cancelled = true;
        break;
      default:
        return "protocol_error";
    }
  }
  return undefined;
}

const codes = [
  "invalid_argument",
  "not_found",
  "failed_precondition",
  "input_limit_exceeded",
  "message_too_large",
  "protocol_error",
  "internal",
];

/**
 * Whether the messages from Nexus are complete, whether the call is a success, so
 * that the output may be used as a complete artifact, and the error code as a
 * caller treats it. A cancel wins against any exit.
 */
function outcome(messages: proto.ExecStreamServerMessage[], cancelled: boolean) {
  const terminal = messages.findIndex(({ payload }) => payload.case === "exit" || payload.case === "error");
  if (terminal < 0 || terminal !== messages.length - 1) return { valid: false, success: false };
  const { payload } = messages[terminal]!;
  if (payload.case === "error") {
    const { code } = payload.value;
    return { valid: true, success: false, error: codes.includes(code) ? code : "internal" };
  }
  const success =
    !cancelled &&
    payload.case === "exit" &&
    payload.value.exitCode === 0 &&
    !payload.value.timedOut &&
    !payload.value.truncated;
  return { valid: true, success };
}

/** Reads a config body, through the binary encoding too, and writes it again. */
function readConfig(type: string, body: JsonValue): { exec?: proto.ExecConfig; json: JsonValue } {
  const read = <Desc extends DescMessage>(schema: Desc) => {
    const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
    return { msg, json: proto.toWireJson(schema, msg) };
  };
  switch (type) {
    case proto.ExecConfigSchema.typeName: {
      const { msg, json } = read(proto.ExecConfigSchema);
      return { exec: msg, json };
    }
    case proto.NexusConfigSchema.typeName: {
      const { msg, json } = read(proto.NexusConfigSchema);
      return { exec: msg.exec, json };
    }
    case proto.ImportNexusConfigRequestSchema.typeName: {
      const { msg, json } = read(proto.ImportNexusConfigRequestSchema);
      return { exec: msg.exec, json };
    }
    case proto.ImportNexusConfigResponseSchema.typeName: {
      const { msg, json } = read(proto.ImportNexusConfigResponseSchema);
      return { exec: msg.config?.exec, json };
    }
    default:
      throw new Error(`unexpected type ${type}`);
  }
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

  it.each(vectors.outcomes)("outcome $id", ({ messages, cancelled, valid, success, error }) => {
    expect(outcome(messages.map(server), cancelled ?? false)).toEqual({ valid, success, error });
  });

  it.each(vectors.configs)("config $id", ({ type, limits, refused, body, written }) => {
    const { exec, json } = readConfig(type, body);
    expect(json).toEqual(written ?? body);
    // Presence decides, not the value: a 0 that is set is refused.
    const effective = {
      max_input_bytes: exec?.maxInputBytes ?? defaults.input,
      max_output_bytes: exec?.maxOutputBytes ?? defaults.output,
      max_message_bytes: exec?.maxMessageBytes ?? defaults.message,
    };
    expect(Object.values(effective).some((limit) => limit <= 0n)).toBe(refused ?? false);
    if (!refused) {
      expect(Object.fromEntries(Object.entries(effective).map(([k, n]) => [k, String(n)]))).toEqual(limits);
    }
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
