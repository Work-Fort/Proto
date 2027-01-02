import { create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  op: string;
  session_generation?: string;
  request?: JsonValue;
  error?: string;
  stream?: string;
  data?: string;
  result?: JsonValue;
  sends: JsonValue[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/scope_shell_bridge_v1.json", import.meta.url), "utf8"),
) as {
  limits: Record<string, number>;
  hellos: { id: string; body: JsonValue; binary_hex: string; accepted: boolean; limits?: Record<string, number> }[];
  requests: { id: string; body: JsonValue; binary_hex: string }[];
  responses: { id: string; body: JsonValue; binary_hex: string; terminal: boolean; effects: string }[];
  request_checks: { id: string; body: JsonValue; code: string | null }[];
  framing: {
    id: string;
    frame: "hello" | "request" | "response";
    reads: string[];
    messages: string[];
    error: string | null;
    incomplete: boolean;
  }[];
  outputs: {
    id: string;
    max_output_chunk_bytes: number;
    chunks: JsonValue[];
    result: string;
    stdout_hex?: string;
    stderr_hex?: string;
  }[];
  sessions: { id: string; max_waiting: number; steps: Step[]; started: string[]; open: boolean }[];
  unknown_values: {
    id: string;
    type: string;
    json: JsonValue;
    binary_hex: string;
    effects?: string;
    code?: string | null;
  }[];
  fields: Record<string, string[]>;
  enums: Record<string, string[]>;
  forbidden_names: string;
  forbidden_exceptions: string[];
};

const { ShellCancelOutcome, ShellCapability, ShellErrorCode, ShellOutputStream } = proto;
const requestSchema = proto.ShellBridgeRequestSchema;
const responseSchema = proto.ShellBridgeResponseSchema;

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");
const unhex = (s: string) => new Uint8Array(Buffer.from(s, "hex"));
const utf8Length = (s: string) => new TextEncoder().encode(s).length;

// The limits at the top of shell_bridge.proto.
const frameLimits = { hello: 16384, request: 262144, response: 1048576 };
const outputChunk = 524288;
const requestIdBytes = 128;

function codeOf(name: string | null | undefined): proto.ShellErrorCode | undefined {
  if (name == null) return undefined;
  const value = proto.ShellErrorCodeSchema.values.find((v) => v.name === name);
  if (!value) throw new Error(`no error code ${name}`);
  return value.number;
}

/** Takes frames out of reads of any size. */
class FrameReader {
  error: proto.ShellErrorCode | undefined;
  allocated: number[] = [];
  private header: number[] = [];
  private body: Uint8Array | undefined;
  private filled = 0;

  constructor(private readonly limit: number) {}

  get incomplete(): boolean {
    return this.error === undefined && this.header.length > 0;
  }

  read(data: Uint8Array): Uint8Array[] {
    const messages: Uint8Array[] = [];
    let at = 0;
    while (at < data.length && this.error === undefined) {
      if (!this.body) {
        this.header.push(data[at++] ?? 0);
        if (this.header.length < 4) continue;
        const size = new DataView(Uint8Array.from(this.header).buffer).getUint32(0);
        if (size === 0) this.error = ShellErrorCode.INVALID_REQUEST;
        else if (size > this.limit) this.error = ShellErrorCode.FRAME_TOO_LARGE;
        else {
          this.allocated.push(size);
          this.body = new Uint8Array(size);
          this.filled = 0;
        }
        continue;
      }
      const part = data.subarray(at, at + this.body.length - this.filled);
      this.body.set(part, this.filled);
      this.filled += part.length;
      at += part.length;
      if (this.filled === this.body.length) {
        messages.push(this.body);
        this.body = undefined;
        this.header = [];
      }
    }
    return messages;
  }
}

describe("shell bridge framing", () => {
  const cases = vectors.framing.flatMap((c) => {
    const whole = unhex(c.reads.join(""));
    return [
      { ...c, how: "as given", parts: c.reads.map(unhex) },
      { ...c, how: "byte by byte", parts: Array.from(whole, (b) => Uint8Array.of(b)) },
      { ...c, how: "at once", parts: [whole] },
    ];
  });

  it.each(cases)("$id, $how", ({ frame, parts, messages, error, incomplete }) => {
    const reader = new FrameReader(frameLimits[frame]);
    expect(parts.flatMap((p) => reader.read(p)).map(hex)).toEqual(messages);
    expect(reader.error).toBe(codeOf(error));
    expect(reader.incomplete).toBe(incomplete);
    // Nothing was allocated for a refused frame.
    if (error !== null) expect(reader.allocated).toHaveLength(messages.length);
  });

  it("has the documented limits", () => {
    expect(vectors.limits).toEqual({
      hello_frame: frameLimits.hello,
      request_frame: frameLimits.request,
      response_frame: frameLimits.response,
      output_chunk: outputChunk,
      request_id: requestIdBytes,
    });
  });
});

/** The limits after a hello. Undefined: the client refuses it. */
function limitsAfter(h: proto.ShellBridgeHello): Record<string, number> | undefined {
  if (h.protocolVersion !== 1 || h.sessionGeneration === 0n || !h.capabilities) return undefined;
  if (h.maxFrameBytes === 0 || h.maxCommandBytes === 0 || h.maxOutputChunkBytes === 0) return undefined;
  if (!/^(posix|powershell|wsl:.+)$/s.test(h.dialect)) return undefined;
  const request = Math.min(frameLimits.request, h.maxFrameBytes);
  return {
    request,
    response: Math.min(frameLimits.response, h.maxFrameBytes),
    command: Math.min(request, h.maxCommandBytes),
    output_chunk: Math.min(outputChunk, h.maxOutputChunkBytes),
  };
}

function roundTrip<Desc extends DescMessage>(schema: Desc, body: JsonValue, binaryHex: string) {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(hex(binary)).toBe(binaryHex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** What a client knows after a response. */
function effectsOf({ payload }: proto.ShellBridgeResponse): string {
  switch (payload.case) {
    case "output":
      return "pending";
    case "execResult": {
      const { exitCode, timedOut, cancelled } = payload.value;
      return exitCode === 0 && !timedOut && !cancelled ? "succeeded" : "failed";
    }
    case "error":
      return payload.value.notExecuted ? "none" : "unknown";
    case "capabilities":
      return "answered";
    case "cancelResult":
      return ShellCancelOutcome[payload.value.outcome] === undefined ? "unknown" : "answered";
    case undefined:
      return "unknown";
  }
}

/** What Scope checks when a request arrives. */
function requestProblem(
  r: proto.ShellBridgeRequest,
  generation: bigint,
  maxCommand = frameLimits.request,
): proto.ShellErrorCode | undefined {
  if (generation === 0n || r.sessionGeneration !== generation) return ShellErrorCode.STALE_SESSION_GENERATION;
  const { payload } = r;
  const valid = (): boolean => {
    switch (payload.case) {
      case undefined:
        return false;
      case "getCapabilities":
        return true;
      case "cancel":
        return payload.value.targetRequestId !== "";
      case "exec": {
        const { command, cwd, env } = payload.value;
        return (
          command !== "" &&
          utf8Length(command) <= maxCommand &&
          !(command + cwd).includes("\0") &&
          Object.entries(env).every(([name, value]) => /^[^=\0]+$/.test(name) && !value.includes("\0"))
        );
      }
    }
  };
  return valid() ? undefined : ShellErrorCode.INVALID_REQUEST;
}

describe("shell bridge messages", () => {
  it.each(vectors.hellos)("hello: $id", ({ body, binary_hex, accepted, limits }) => {
    const got = limitsAfter(roundTrip(proto.ShellBridgeHelloSchema, body, binary_hex));
    expect(got).toEqual(limits);
    expect(got !== undefined).toBe(accepted);
  });

  it.each(vectors.requests)("request: $id", ({ body, binary_hex }) => {
    expect(requestProblem(roundTrip(requestSchema, body, binary_hex), 7n)).toBeUndefined();
  });

  it.each(vectors.responses)("response: $id", ({ body, binary_hex, terminal, effects }) => {
    const got = effectsOf(roundTrip(responseSchema, body, binary_hex));
    expect(got).toBe(effects);
    expect(got !== "pending").toBe(terminal);
  });

  it.each(vectors.request_checks)("check: $id", ({ body, code }) => {
    expect(requestProblem(fromJson(requestSchema, body), 7n, 16)).toBe(codeOf(code));
  });

  it.each(vectors.unknown_values)("unknown $id", ({ type, json, binary_hex, effects, code }) => {
    if (type === responseSchema.typeName) {
      const msg = fromBinary(responseSchema, unhex(binary_hex));
      expect(hex(toBinary(responseSchema, msg))).toBe(binary_hex);
      expect(proto.toWireJson(responseSchema, msg)).toEqual(json);
      expect(effectsOf(msg)).toBe(effects);
    } else {
      expect(type).toBe(requestSchema.typeName);
      const msg = fromBinary(requestSchema, unhex(binary_hex));
      expect(hex(toBinary(requestSchema, msg))).toBe(binary_hex);
      expect(proto.toWireJson(requestSchema, msg)).toEqual(json);
      expect(requestProblem(msg, 7n)).toBe(codeOf(code));
    }
  });
});

describe("shell bridge output", () => {
  it.each(vectors.outputs)("$id", ({ max_output_chunk_bytes, chunks, result, stdout_hex, stderr_hex }) => {
    const got = { stdout: "", stderr: "" };
    let refused = false;
    let seq = 0n;
    for (const raw of chunks) {
      expect(refused).toBe(false);
      const c = fromJson(proto.ShellOutputChunkSchema, raw);
      const known = c.stream === ShellOutputStream.STDOUT || c.stream === ShellOutputStream.STDERR;
      if (!known || c.data.length === 0 || c.data.length > max_output_chunk_bytes || c.seq !== ++seq) {
        refused = true;
        continue;
      }
      got[c.stream === ShellOutputStream.STDOUT ? "stdout" : "stderr"] += hex(c.data);
    }
    expect(refused ? "refused" : "accepted").toBe(result);
    if (!refused) expect(got).toEqual({ stdout: stdout_hex, stderr: stderr_hex });
  });
});

/** The part of Scope that decides what runs and what is answered. */
class ScopeSession {
  open = false;
  started: string[] = [];
  sent: proto.ShellBridgeResponse[] = [];
  private generation = 0n;
  /** Each request ID of this session: an open exec, one that has ended, or another request. */
  private ids = new Map<string, "exec" | "ended" | "other">();
  private waiting: string[] = [];
  private running: string | undefined;
  private seq = 0n;

  constructor(private readonly maxWaiting: number) {}

  connect(generation: bigint): void {
    expect(generation > this.generation).toBe(true);
    this.generation = generation;
    this.open = true;
    this.ids.clear();
  }

  private send(requestId: string, payload: proto.ShellBridgeResponse["payload"]): void {
    if (payload.case !== "output" && this.ids.get(requestId) === "exec") this.ids.set(requestId, "ended");
    this.sent.push(create(responseSchema, { requestId, sessionGeneration: this.generation, payload }));
  }

  private fail(id: string, code: proto.ShellErrorCode, notExecuted: boolean): void {
    this.send(id, { case: "error", value: create(proto.ShellBridgeErrorSchema, { code, notExecuted }) });
  }

  complete(result = create(proto.ShellExecResultSchema, { cancelled: true })): void {
    if (this.running === undefined) return;
    this.send(this.running, { case: "execResult", value: result });
    this.running = undefined;
  }

  /** Scope can't say how the running command ended. */
  lose(code: proto.ShellErrorCode): void {
    this.fail(this.running ?? "", code, false);
    this.running = undefined;
  }

  output(stream: proto.ShellOutputStream, data: Uint8Array): void {
    expect(this.running).toBeDefined();
    const value = create(proto.ShellOutputChunkSchema, { stream, data, seq: ++this.seq });
    this.send(this.running ?? "", { case: "output", value });
  }

  /** Ends the session. With `all`, every open exec gets its answer too. */
  end(code?: proto.ShellErrorCode, all = false): void {
    if (code !== undefined) {
      if (all) {
        this.complete();
        for (const id of this.waiting) this.fail(id, code, true);
      }
      this.fail("", code, false);
    }
    this.open = false;
    this.running = undefined;
    this.waiting = [];
  }

  request(r: proto.ShellBridgeRequest): void {
    if (!this.open) return;
    const { requestId: id, payload } = r;
    if (id === "" || utf8Length(id) > requestIdBytes || this.ids.has(id)) {
      this.end(ShellErrorCode.INVALID_REQUEST);
      return;
    }
    this.ids.set(id, payload.case === "exec" ? "exec" : "other");
    const problem = requestProblem(r, this.generation);
    if (problem !== undefined) {
      this.fail(id, problem, true);
    } else if (payload.case === "cancel") {
      const { targetRequestId } = payload.value;
      const outcome = this.cancel(targetRequestId);
      this.send(id, { case: "cancelResult", value: create(proto.ShellCancelResultSchema, { targetRequestId, outcome }) });
    } else if (payload.case === "getCapabilities") {
      const capabilities = { capabilities: [ShellCapability.EXEC] };
      this.send(id, { case: "capabilities", value: create(proto.ShellCapabilitiesResultSchema, { capabilities }) });
    } else if (this.waiting.length >= this.maxWaiting) {
      this.fail(id, ShellErrorCode.QUEUE_FULL, true);
    } else {
      this.waiting.push(id);
    }
  }

  private cancel(target: string): proto.ShellCancelOutcome {
    if (this.ids.get(target) === "ended") return ShellCancelOutcome.ALREADY_COMPLETED;
    if (this.ids.get(target) !== "exec") return ShellCancelOutcome.NOT_FOUND;
    if (this.running === target) {
      this.complete();
      return ShellCancelOutcome.CANCELLED_IN_FLIGHT;
    }
    this.waiting = this.waiting.filter((id) => id !== target);
    this.fail(target, ShellErrorCode.CANCELLED, true);
    return ShellCancelOutcome.CANCELLED_BEFORE_EXECUTION;
  }

  /** Runs the next command, or refuses it with a code and runs nothing instead. */
  start(code: proto.ShellErrorCode | undefined): void {
    if (!this.open || this.running !== undefined) return;
    const id = this.waiting.shift();
    if (id === undefined) return;
    if (code !== undefined) {
      this.fail(id, code, true);
      return;
    }
    this.running = id;
    this.seq = 0n;
    this.started.push(id);
  }
}

describe("shell bridge sessions", () => {
  it.each(vectors.sessions)("$id", (c) => {
    const scope = new ScopeSession(c.max_waiting);
    const terminal: string[] = [];
    for (const step of c.steps) {
      scope.sent = [];
      switch (step.op) {
        case "open":
          scope.connect(BigInt(step.session_generation ?? 0));
          break;
        case "request":
          scope.request(fromJson(requestSchema, step.request ?? null));
          break;
        case "start":
          scope.start(codeOf(step.error));
          break;
        case "output": {
          const stream = proto.ShellOutputStreamSchema.values.find((v) => v.name === step.stream);
          scope.output(stream?.number ?? 0, new Uint8Array(Buffer.from(step.data ?? "", "base64")));
          break;
        }
        case "complete":
          scope.complete(fromJson(proto.ShellExecResultSchema, step.result ?? null));
          break;
        case "lose":
          scope.lose(codeOf(step.error) ?? 0);
          break;
        case "stop":
          scope.end(ShellErrorCode.CANCELLED, true);
          break;
        case "close_target":
          scope.end(ShellErrorCode.TARGET_CLOSED, true);
          break;
        case "disconnect":
          scope.end();
          break;
        default:
          throw new Error(`unknown step ${step.op}`);
      }
      expect(scope.sent.map((r) => proto.toWireJson(responseSchema, r))).toEqual(step.sends);
      for (const r of scope.sent) {
        if (r.requestId !== "" && r.payload.case !== "output") terminal.push(`${r.sessionGeneration} ${r.requestId}`);
      }
    }
    expect(new Set(terminal).size).toBe(terminal.length);
    expect(scope.started).toEqual(c.started);
    expect(scope.open).toBe(c.open);
  });
});

// Nothing that chooses or reports an account, a way of isolation or an approver, and
// no listener or tunnel, gets in unnoticed.
it("has only the known names in shell_bridge.proto", () => {
  const file = proto.file_workfort_scope_v1_shell_bridge;
  expect(file.services).toEqual([]);
  expect(file.extensions).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => `${f.name}=${f.number}`)])),
  ).toEqual(vectors.fields);
  expect(
    Object.fromEntries(file.enums.map((e) => [e.name, e.values.map((v) => `${v.name}=${v.number}`)])),
  ).toEqual(vectors.enums);
  const forbidden = new RegExp(vectors.forbidden_names);
  for (const name of ["isolation_mode", "account", "uid", "sudo_approver", "host_port"]) {
    expect(forbidden.test(name)).toBe(true);
  }
  const names = [
    ...file.messages.flatMap((m) => m.fields.map((f) => f.name)),
    ...file.enums.flatMap((e) => e.values.map((v) => v.name)),
  ];
  // Only the code that refuses a command, which doesn't say how it is isolated.
  expect(vectors.forbidden_exceptions).toEqual(["SHELL_ERROR_CODE_ISOLATION_DENIED"]);
  expect(names.filter((n) => forbidden.test(n.toLowerCase()))).toEqual(vectors.forbidden_exceptions);
});
