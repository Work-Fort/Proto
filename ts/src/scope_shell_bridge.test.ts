import { create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  op: string;
  session_generation?: string;
  agent?: string;
  capabilities?: string[];
  id?: string;
  state?: string;
  request?: JsonValue;
  error?: string;
  stream?: string;
  data?: string;
  result?: JsonValue;
  sends: JsonValue[];
}

interface Vectors {
  version: number;
  limits: Record<string, number>;
  hellos: { id: string; body: JsonValue; binary_hex: string; accepted: boolean; v1_client?: boolean; limits?: Record<string, number> }[];
  requests: { id: string; body: JsonValue; binary_hex: string }[];
  responses: { id: string; body: JsonValue; binary_hex: string; terminal: boolean; effects: string }[];
  request_checks: { id: string; capabilities?: string[]; body: JsonValue; code: string | null }[];
  framing: {
    id: string;
    frame: "hello" | "request" | "response";
    reads: string[];
    messages: string[];
    error: string | null;
    incomplete: boolean;
  }[];
  outputs?: {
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
}

const versions = [1, 2].map(
  (version) =>
    JSON.parse(
      readFileSync(new URL(`../../contract-tests/scope_shell_bridge_v${version}.json`, import.meta.url), "utf8"),
    ) as Vectors,
);

it("has the vectors of each version", () => {
  expect(versions.map((v) => v.version)).toEqual([1, 2]);
});

const { ShellCancelOutcome, ShellCapability, ShellErrorCode, ShellOutputStream, SudoRequestState } = proto;
const requestSchema = proto.ShellBridgeRequestSchema;
const responseSchema = proto.ShellBridgeResponseSchema;

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");
const unhex = (s: string) => new Uint8Array(Buffer.from(s, "hex"));
const utf8Length = (s: string) => new TextEncoder().encode(s).length;

// The limits at the top of shell_bridge.proto.
const frameLimits = { hello: 16384, request: 262144, response: 1048576 };
const outputChunk = 524288;
const requestIdBytes = 128;
const requestFrame2 = 1310720; // in version 2
const sudoLimits = { sudo_argv: 65536, sudo_script: 1048576, sudo_reason: 1024 };
const sudoCwd = 4096;

/** What a session allows. */
interface Rights {
  capabilities: proto.ShellCapability[];
  command: number;
  argv: number;
  script: number;
  reason: number;
}

/** The rights with the highest limits. */
const allOf = (...capabilities: proto.ShellCapability[]): Rights => ({
  capabilities,
  command: frameLimits.request,
  argv: sudoLimits.sudo_argv,
  script: sudoLimits.sudo_script,
  reason: sudoLimits.sudo_reason,
});

function capabilitiesOf(names: string[]): proto.ShellCapability[] {
  return names.map((name) => {
    const value = proto.ShellCapabilitySchema.values.find((v) => v.name === name);
    if (!value) throw new Error(`no capability ${name}`);
    return value.number;
  });
}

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

describe.each(versions)("shell bridge framing, version $version", (vectors) => {
  const limits = { ...frameLimits, request: vectors.version === 1 ? frameLimits.request : requestFrame2 };
  const cases = vectors.framing.flatMap((c) => {
    const whole = unhex(c.reads.join(""));
    return [
      { ...c, how: "as given", parts: c.reads.map(unhex) },
      { ...c, how: "byte by byte", parts: Array.from(whole, (b) => Uint8Array.of(b)) },
      { ...c, how: "at once", parts: [whole] },
    ];
  });

  it.each(cases)("$id, $how", ({ frame, parts, messages, error, incomplete }) => {
    const reader = new FrameReader(limits[frame]);
    expect(parts.flatMap((p) => reader.read(p)).map(hex)).toEqual(messages);
    expect(reader.error).toBe(codeOf(error));
    expect(reader.incomplete).toBe(incomplete);
    // Nothing was allocated for a refused frame.
    if (error !== null) expect(reader.allocated).toHaveLength(messages.length);
  });

  it("has the documented limits", () => {
    expect(vectors.limits).toEqual({
      hello_frame: frameLimits.hello,
      request_frame: limits.request,
      response_frame: frameLimits.response,
      output_chunk: outputChunk,
      request_id: requestIdBytes,
      ...(vectors.version === 1 ? {} : { ...sudoLimits, sudo_cwd: sudoCwd, sudo_error_reason: 1024 }),
    });
  });
});

/** The limits after a hello for a client that knows versions up to `known`. Undefined: it refuses the hello. */
function limitsAfter(h: proto.ShellBridgeHello, known: number): Record<string, number> | undefined {
  const version = h.protocolVersion;
  if (version < 1 || version > known || h.sessionGeneration === 0n) return undefined;
  if (h.maxFrameBytes === 0 || h.maxOutputChunkBytes === 0) return undefined;
  const capabilities = h.capabilities?.capabilities ?? [];
  const exec = capabilities.includes(ShellCapability.EXEC);
  const sudo = version >= 2 && capabilities.includes(ShellCapability.SUDO);
  if (!exec && !sudo) return undefined;
  if (exec ? !/^(posix|powershell|wsl:.+)$/s.test(h.dialect) : h.dialect !== "") return undefined;
  if (exec !== h.maxCommandBytes > 0) return undefined;
  const request = Math.min(version === 1 ? frameLimits.request : requestFrame2, h.maxFrameBytes);
  const limits: Record<string, number> = {
    request,
    response: Math.min(frameLimits.response, h.maxFrameBytes),
    output_chunk: Math.min(outputChunk, h.maxOutputChunkBytes),
  };
  if (exec) limits.command = Math.min(request, h.maxCommandBytes);
  if (version === 1) return limits;
  const sent = [h.maxSudoArgvBytes, h.maxSudoScriptBytes, h.maxSudoReasonBytes];
  if (sent.some((n) => sudo !== n > 0)) return undefined;
  if (sudo) Object.entries(sudoLimits).forEach(([name, most], i) => (limits[name] = Math.min(most, sent[i] ?? 0)));
  return limits;
}

function roundTrip<Desc extends DescMessage>(schema: Desc, body: JsonValue, binaryHex: string) {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(hex(binary)).toBe(binaryHex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

const sudoEffects = (state: proto.SudoRequestState): string =>
  state !== SudoRequestState.UNSPECIFIED && SudoRequestState[state] !== undefined ? "answered" : "unknown";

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
    case "sudoOutputResult":
      return "answered";
    case "sudoSubmitResult":
    case "sudoStatusResult":
    case "sudoCancelResult":
      return sudoEffects(payload.value.state);
    case "cancelResult":
      return ShellCancelOutcome[payload.value.outcome] === undefined ? "unknown" : "answered";
    case undefined:
      return "unknown";
  }
}

function submitValid({ argv, cwd, script, reason }: proto.SudoSubmitRequest, rights: Rights): boolean {
  const named = script === undefined ? argv.length > 0 && argv[0] !== "" : script.startsWith("#!");
  return (
    named &&
    argv.reduce((n, a) => n + utf8Length(a) + 1, 0) <= rights.argv &&
    utf8Length(script ?? "") <= rights.script &&
    utf8Length(reason ?? "") <= rights.reason &&
    utf8Length(cwd) <= sudoCwd &&
    (cwd === "" || cwd.startsWith("/")) &&
    ![...argv, cwd, script, reason].some((text) => text?.includes("\0"))
  );
}

/** What Scope checks when a request arrives. */
function requestProblem(
  r: proto.ShellBridgeRequest,
  generation: bigint,
  rights = allOf(ShellCapability.EXEC, ShellCapability.SUDO),
): proto.ShellErrorCode | undefined {
  if (generation === 0n || r.sessionGeneration !== generation) return ShellErrorCode.STALE_SESSION_GENERATION;
  const { payload } = r;
  const need =
    payload.case === "exec"
      ? ShellCapability.EXEC
      : payload.case?.startsWith("sudo")
        ? ShellCapability.SUDO
        : undefined;
  if (need !== undefined && !rights.capabilities.includes(need)) return ShellErrorCode.CAPABILITY_DENIED;
  const valid = (): boolean => {
    switch (payload.case) {
      case undefined:
        return false;
      case "getCapabilities":
        return true;
      case "cancel":
        return payload.value.targetRequestId !== "";
      case "sudoSubmit":
        return submitValid(payload.value, rights);
      case "sudoOutput": {
        const { requestId, stream } = payload.value;
        return requestId !== "" && (stream === ShellOutputStream.STDOUT || stream === ShellOutputStream.STDERR);
      }
      case "sudoStatus":
      case "sudoCancel":
        return payload.value.requestId !== "";
      case "exec": {
        const { command, cwd, env } = payload.value;
        return (
          command !== "" &&
          utf8Length(command) <= rights.command &&
          !(command + cwd).includes("\0") &&
          Object.entries(env).every(([name, value]) => /^[^=\0]+$/.test(name) && !value.includes("\0"))
        );
      }
    }
  };
  return valid() ? undefined : ShellErrorCode.INVALID_REQUEST;
}

describe.each(versions)("shell bridge messages, version $version", (vectors) => {
  it.each(vectors.hellos)("hello: $id", ({ body, binary_hex, accepted, v1_client, limits }) => {
    const h = roundTrip(proto.ShellBridgeHelloSchema, body, binary_hex);
    const got = limitsAfter(h, vectors.version);
    expect(got).toEqual(limits);
    expect(got !== undefined).toBe(accepted);
    if (v1_client !== undefined) expect(limitsAfter(h, 1) !== undefined).toBe(v1_client);
    else if (h.protocolVersion !== 2) expect(limitsAfter(h, 2)).toEqual(got);
  });

  it.each(vectors.requests)("request: $id", ({ body, binary_hex }) => {
    expect(requestProblem(roundTrip(requestSchema, body, binary_hex), 7n)).toBeUndefined();
  });

  it.each(vectors.responses)("response: $id", ({ body, binary_hex, terminal, effects }) => {
    const got = effectsOf(roundTrip(responseSchema, body, binary_hex));
    expect(got).toBe(effects);
    expect(got !== "pending").toBe(terminal);
  });

  it.each(vectors.request_checks)("check: $id", ({ body, capabilities, code }) => {
    const rights = {
      capabilities: capabilitiesOf(capabilities ?? ["SHELL_CAPABILITY_EXEC", "SHELL_CAPABILITY_SUDO"]),
      command: 16,
      argv: 16,
      script: 32,
      reason: 16,
    };
    expect(requestProblem(fromJson(requestSchema, body), 7n, rights)).toBe(codeOf(code));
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
  it.each(versions.flatMap((v) => v.outputs ?? []))("$id", ({ max_output_chunk_bytes, chunks, result, stdout_hex, stderr_hex }) => {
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

/** A sudo request on the machine. */
interface SudoRecord {
  id: string;
  agent: string;
  state: proto.SudoRequestState;
  exitCode?: number | undefined;
  stdout: Uint8Array;
}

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
  private agent = "";
  private capabilities: proto.ShellCapability[] = [];
  /** The sudo requests of all agents. They outlive sessions. */
  private sudo: SudoRecord[] = [];

  constructor(private readonly maxWaiting: number) {}

  connect(generation: bigint, agent: string, capabilities: proto.ShellCapability[]): void {
    this.agent = agent;
    this.capabilities = capabilities;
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

  /** The user takes back one capability. */
  revoke(capability: proto.ShellCapability): void {
    this.capabilities = this.capabilities.filter((c) => c !== capability);
    if (capability === ShellCapability.SUDO) this.dropSudo();
    if (this.capabilities.length === 0) {
      this.end(ShellErrorCode.TARGET_CLOSED, true);
    } else if (capability === ShellCapability.EXEC) {
      this.complete();
      for (const id of this.waiting) this.fail(id, ShellErrorCode.CAPABILITY_DENIED, true);
      this.waiting = [];
    }
  }

  /** Cancels the agent's sudo requests whose command hasn't started. */
  dropSudo(): void {
    for (const r of this.sudo) if (r.agent === this.agent) this.withdraw(r);
  }

  private withdraw(r: SudoRecord): boolean {
    if (r.state !== SudoRequestState.PENDING && r.state !== SudoRequestState.APPROVED) return false;
    r.state = SudoRequestState.CANCELLED;
    return true;
  }

  /** The root service changes a sudo request. */
  change(id: string, state: proto.SudoRequestState, data: Uint8Array, exitCode: number | undefined): void {
    const r = this.sudo.find((x) => x.id === id);
    if (!r || r.state > SudoRequestState.RUNNING) throw new Error(`${id} can't change`);
    r.state = state;
    r.stdout = Uint8Array.from([...r.stdout, ...data]);
    r.exitCode = exitCode;
  }

  private sudoAnswer(id: string, payload: proto.ShellBridgeRequest["payload"]): void {
    if (payload.case === "sudoSubmit") {
      if (this.sudo.some((r) => r.agent === this.agent && r.state <= SudoRequestState.RUNNING)) {
        this.fail(id, ShellErrorCode.SUDO_RATE_LIMITED, true);
        return;
      }
      const state = SudoRequestState.PENDING;
      const requestId = `s-${this.sudo.length + 1}`;
      this.sudo.push({ id: requestId, agent: this.agent, state, stdout: new Uint8Array() });
      this.send(id, { case: "sudoSubmitResult", value: create(proto.SudoSubmitResultSchema, { requestId, state }) });
      return;
    }
    if (payload.case !== "sudoStatus" && payload.case !== "sudoOutput" && payload.case !== "sudoCancel") return;
    const { requestId } = payload.value;
    const r = this.sudo.find((x) => x.agent === this.agent && x.id === requestId);
    if (!r) {
      this.fail(id, ShellErrorCode.SUDO_NOT_FOUND, true);
    } else if (payload.case === "sudoCancel") {
      const cancelled = this.withdraw(r);
      const value = create(proto.SudoCancelResultSchema, { requestId, state: r.state, cancelled });
      this.send(id, { case: "sudoCancelResult", value });
    } else if (payload.case === "sudoStatus") {
      const init = { requestId, state: r.state, stdoutBytes: BigInt(r.stdout.length) };
      const value = create(proto.SudoStatusResultSchema, r.exitCode === undefined ? init : { ...init, exitCode: r.exitCode });
      this.send(id, { case: "sudoStatusResult", value });
    } else {
      const { stream, offset, maxBytes } = payload.value;
      const all = stream === ShellOutputStream.STDOUT ? r.stdout : new Uint8Array();
      const from = Number(offset);
      if (from > all.length) {
        this.fail(id, ShellErrorCode.INVALID_REQUEST, true);
        return;
      }
      const data = all.slice(from, maxBytes === 0 ? undefined : from + maxBytes);
      const next = from + data.length;
      const eof = r.state > SudoRequestState.RUNNING && next === all.length;
      const value = create(proto.SudoOutputResultSchema, { requestId, stream, data, nextOffset: BigInt(next), eof });
      this.send(id, { case: "sudoOutputResult", value });
    }
  }

  request(r: proto.ShellBridgeRequest): void {
    if (!this.open) return;
    const { requestId: id, payload } = r;
    if (id === "" || utf8Length(id) > requestIdBytes || this.ids.has(id)) {
      this.end(ShellErrorCode.INVALID_REQUEST);
      return;
    }
    this.ids.set(id, payload.case === "exec" ? "exec" : "other");
    const problem = requestProblem(r, this.generation, allOf(...this.capabilities));
    if (problem !== undefined) {
      this.fail(id, problem, true);
    } else if (payload.case === "cancel") {
      const { targetRequestId } = payload.value;
      const outcome = this.cancel(targetRequestId);
      this.send(id, { case: "cancelResult", value: create(proto.ShellCancelResultSchema, { targetRequestId, outcome }) });
    } else if (payload.case === "getCapabilities") {
      const capabilities = { capabilities: this.capabilities };
      this.send(id, { case: "capabilities", value: create(proto.ShellCapabilitiesResultSchema, { capabilities }) });
    } else if (payload.case !== "exec") {
      this.sudoAnswer(id, payload);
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

describe.each(versions)("shell bridge sessions, version $version", (vectors) => {
  it.each(vectors.sessions)("$id", (c) => {
    const scope = new ScopeSession(c.max_waiting);
    const terminal: string[] = [];
    for (const step of c.steps) {
      scope.sent = [];
      switch (step.op) {
        case "open":
          scope.connect(
            BigInt(step.session_generation ?? 0),
            step.agent ?? "",
            capabilitiesOf(step.capabilities ?? ["SHELL_CAPABILITY_EXEC"]),
          );
          break;
        case "revoke":
          capabilitiesOf(step.capabilities ?? []).forEach((x) => scope.revoke(x));
          break;
        case "sudo": {
          const state = proto.SudoRequestStateSchema.values.find((v) => v.name === step.state);
          const result = step.result === undefined ? undefined : fromJson(proto.SudoStatusResultSchema, step.result);
          const data = new Uint8Array(Buffer.from(step.data ?? "", "base64"));
          scope.change(step.id ?? "", state?.number ?? 0, data, result?.exitCode);
          break;
        }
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
          scope.dropSudo();
          scope.end(ShellErrorCode.CANCELLED, true);
          break;
        case "close_target":
          scope.dropSudo();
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

// Nothing that chooses or reports an account, a way of isolation or an approver, nothing
// that says who asks, and no listener or tunnel, gets in unnoticed. Later versions only add.
it.each(versions)("has only the known names in shell_bridge.proto, version $version", (vectors) => {
  const file = proto.file_workfort_scope_v1_shell_bridge;
  expect(file.services).toEqual([]);
  expect(file.extensions).toEqual([]);
  const fields = Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => `${f.name}=${f.number}`)]));
  const enums = Object.fromEntries(file.enums.map((e) => [e.name, e.values.map((v) => `${v.name}=${v.number}`)]));
  if (vectors.version === 2) {
    expect(fields).toEqual(vectors.fields);
    expect(enums).toEqual(vectors.enums);
  } else {
    for (const [name, list] of Object.entries(vectors.fields)) expect(fields[name]).toEqual(expect.arrayContaining(list));
    for (const [name, list] of Object.entries(vectors.enums)) expect(enums[name]).toEqual(expect.arrayContaining(list));
  }
  const forbidden = new RegExp(vectors.forbidden_names);
  const never = ["isolation_mode", "account", "uid", "sudo_approver", "host_port"];
  if (vectors.version === 2) never.push("requester", "fort_id", "notify_agent_id", "target_user", "job_start", "approve");
  for (const name of never) expect(forbidden.test(name), name).toBe(true);
  const names = [...Object.values(vectors.fields), ...Object.values(vectors.enums)].flat().map((x) => x.replace(/=.*/, ""));
  // Only the code that refuses a command, which doesn't say how it is isolated.
  expect(vectors.forbidden_exceptions).toEqual(["SHELL_ERROR_CODE_ISOLATION_DENIED"]);
  expect(names.filter((n) => forbidden.test(n.toLowerCase()))).toEqual(vectors.forbidden_exceptions);
});
