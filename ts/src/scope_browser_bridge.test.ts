import { create, fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  op: string;
  session_generation?: string;
  request?: JsonValue;
  error?: string;
  page_origin?: string;
  sends: JsonValue[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/scope_browser_bridge_v1.json", import.meta.url), "utf8"),
) as {
  limits: Record<string, number>;
  requests: { id: string; body: JsonValue; binary_hex: string }[];
  responses: { id: string; body: JsonValue; binary_hex: string; terminal: boolean; effects: string }[];
  hellos: { id: string; body: JsonValue; binary_hex: string; accepted: boolean; limits?: Record<string, number> }[];
  request_checks: { id: string; body: JsonValue; code: string | null }[];
  framing: {
    id: string;
    frame: "hello" | "request" | "response";
    reads: string[];
    messages: string[];
    error: string | null;
    incomplete: boolean;
  }[];
  screenshots: {
    id: string;
    max_bytes: number;
    max_chunk_bytes: number;
    chunks: Record<string, JsonValue>[];
    result: string;
    picture_hex?: string;
  }[];
  sessions: {
    id: string;
    capabilities: string[];
    approved_origins: string[];
    files: Record<string, string[]>;
    page_origin: string;
    steps: Step[];
    executed: string[];
    open: boolean;
  }[];
  unknown_values: {
    id: string;
    type: string;
    json: JsonValue;
    binary_hex: string;
    effects?: string;
    code?: string;
  }[];
  fields: Record<string, string[]>;
  enums: Record<string, string[]>;
  forbidden_names: string;
};

const { BrowserCancelOutcome, BrowserCapability, BrowserErrorCode, BrowserImageFormat } = proto;
const requestSchema = proto.BrowserBridgeRequestSchema;
const responseSchema = proto.BrowserBridgeResponseSchema;
const helloSchema = proto.BrowserBridgeHelloSchema;

const hex = (b: Uint8Array) => Buffer.from(b).toString("hex");
const unhex = (s: string) => new Uint8Array(Buffer.from(s, "hex"));

// The limits at the top of browser_bridge.proto.
const frameLimits = { hello: 16384, request: 262144, response: 1048576 };
const screenshotChunk = 524288;
const screenshotBytes = 33554432;
const screenshotSide = 8192;
const requestIdBytes = 128;

function codeOf(name: string | null | undefined): proto.BrowserErrorCode | undefined {
  if (name == null) return undefined;
  const value = proto.BrowserErrorCodeSchema.values.find((v) => v.name === name);
  if (!value) throw new Error(`no error code ${name}`);
  return value.number;
}

/** Takes frames out of reads of any size. */
class FrameReader {
  error: proto.BrowserErrorCode | undefined;
  allocated: number[] = [];
  private readonly header = new Uint8Array(4);
  private headerLength = 0;
  private body: Uint8Array | undefined;
  private bodyLength = 0;

  constructor(private readonly limit: number) {}

  get incomplete(): boolean {
    return this.error === undefined && this.headerLength > 0;
  }

  read(data: Uint8Array): Uint8Array[] {
    const messages: Uint8Array[] = [];
    let at = 0;
    while (at < data.length && this.error === undefined) {
      if (!this.body) {
        this.header[this.headerLength++] = data[at++] ?? 0;
        if (this.headerLength < 4) continue;
        const size = new DataView(this.header.buffer).getUint32(0);
        if (size === 0) this.error = BrowserErrorCode.INVALID_REQUEST;
        else if (size > this.limit) this.error = BrowserErrorCode.FRAME_TOO_LARGE;
        else {
          this.allocated.push(size);
          this.body = new Uint8Array(size);
          this.bodyLength = 0;
        }
        continue;
      }
      const part = data.subarray(at, at + this.body.length - this.bodyLength);
      this.body.set(part, this.bodyLength);
      this.bodyLength += part.length;
      at += part.length;
      if (this.bodyLength === this.body.length) {
        messages.push(this.body);
        this.body = undefined;
        this.headerLength = 0;
      }
    }
    return messages;
  }
}

function frame(size: number): Uint8Array {
  const out = new Uint8Array(4 + size);
  new DataView(out.buffer).setUint32(0, size);
  return out;
}

describe("browser bridge framing", () => {
  const cases = vectors.framing.flatMap((c) => {
    const reads = c.reads.map(unhex);
    const whole = unhex(c.reads.join(""));
    return [
      { ...c, how: "as given", parts: reads },
      { ...c, how: "byte by byte", parts: Array.from(whole, (b) => Uint8Array.of(b)) },
      { ...c, how: "at once", parts: [whole] },
    ];
  });

  it.each(cases)("$id, $how", ({ frame: kind, parts, messages, error, incomplete }) => {
    const reader = new FrameReader(frameLimits[kind]);
    expect(parts.flatMap((p) => reader.read(p)).map(hex)).toEqual(messages);
    expect(reader.error).toBe(codeOf(error));
    expect(reader.incomplete).toBe(incomplete);
    // Nothing was allocated for a refused frame.
    if (error !== null) expect(reader.allocated).toHaveLength(messages.length);
  });

  it.each(Object.entries(frameLimits))("the exact limit for a %s", (_, limit) => {
    const at = new FrameReader(limit);
    expect(at.read(frame(limit)).map((m) => m.length)).toEqual([limit]);
    const over = new FrameReader(limit);
    expect(over.read(frame(limit + 1))).toEqual([]);
    expect(over.error).toBe(BrowserErrorCode.FRAME_TOO_LARGE);
    expect(over.allocated).toEqual([]);
  });

  it("has the documented limits", () => {
    expect(vectors.limits).toEqual({
      hello_frame: frameLimits.hello,
      request_frame: frameLimits.request,
      response_frame: frameLimits.response,
      screenshot_chunk: screenshotChunk,
      screenshot: screenshotBytes,
      screenshot_side: screenshotSide,
      request_id: requestIdBytes,
    });
  });
});

/** Origin of an http or https URL, if it is one that the contract allows. */
function originOf(url: string): string | undefined {
  if (!URL.canParse(url)) return undefined;
  const { protocol, username, password, origin } = new URL(url);
  return /^https?:$/.test(protocol) && username === "" && password === "" ? origin : undefined;
}

/** The limits after a hello. Undefined: the client refuses it. */
function limitsAfter(h: proto.BrowserBridgeHello): Record<string, number> | undefined {
  if (h.protocolVersion !== 1 || h.sessionGeneration === 0n || !h.capabilities) return undefined;
  if (h.maxFrameBytes === 0 || h.maxScreenshotChunkBytes === 0) return undefined;
  if (h.targetOrigin !== "" && originOf(h.targetOrigin) !== h.targetOrigin) return undefined;
  return {
    request: Math.min(frameLimits.request, h.maxFrameBytes),
    response: Math.min(frameLimits.response, h.maxFrameBytes),
    screenshot_chunk: Math.min(screenshotChunk, h.maxScreenshotChunkBytes),
  };
}

function roundTrip<Desc extends DescMessage>(schema: Desc, body: JsonValue, binaryHex: string) {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(hex(binary)).toBe(binaryHex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** What a client knows about the page after a response. */
function effectsOf({ result }: proto.BrowserBridgeResponse): string {
  switch (result.case) {
    case undefined:
      return "unknown";
    case "error":
      return result.value.notExecuted ? "none" : "unknown";
    case "screenshot":
      return result.value.offset + result.value.data.length < result.value.totalBytes ? "pending" : "completed";
    default:
      return "completed";
  }
}

/** What Scope checks when a request arrives. */
function requestProblem(r: proto.BrowserBridgeRequest, generation: bigint): proto.BrowserErrorCode | undefined {
  if (r.sessionGeneration !== generation || generation === 0n) return BrowserErrorCode.STALE_SESSION_GENERATION;
  const { action } = r;
  const valid = (): boolean => {
    switch (action.case) {
      case undefined:
        return false;
      case "getCapabilities":
      case "snapshot":
      case "scroll":
        return true;
      case "screenshot": {
        const { format, maxWidth, maxHeight, maxBytes } = action.value;
        return (
          BrowserImageFormat[format] !== undefined &&
          Math.max(maxWidth, maxHeight) <= screenshotSide &&
          maxBytes <= screenshotBytes
        );
      }
      case "navigate":
        return originOf(action.value.url) !== undefined;
      case "click":
      case "type":
      case "select":
        return action.value.elementRef !== "";
      case "uploadApprovedFile":
        return action.value.elementRef !== "" && action.value.fileId !== "";
      case "wait":
        return Boolean(action.value.until.value);
      case "cancel":
        return action.value.targetRequestId !== "";
    }
  };
  return valid() ? undefined : BrowserErrorCode.INVALID_REQUEST;
}

describe("browser bridge messages", () => {
  it.each(vectors.hellos)("hello: $id", ({ body, binary_hex, accepted, limits }) => {
    const got = limitsAfter(roundTrip(helloSchema, body, binary_hex));
    expect(got).toEqual(limits);
    expect(got !== undefined).toBe(accepted);
  });

  it.each(vectors.requests)("request: $id", ({ body, binary_hex }) => {
    const msg = roundTrip(requestSchema, body, binary_hex);
    expect(requestProblem(msg, msg.sessionGeneration)).toBeUndefined();
  });

  it.each(vectors.responses)("response: $id", ({ body, binary_hex, terminal, effects }) => {
    const got = effectsOf(roundTrip(responseSchema, body, binary_hex));
    expect(got).toBe(effects);
    expect(got !== "pending").toBe(terminal);
  });

  it.each(vectors.request_checks)("check: $id", ({ body, code }) => {
    expect(requestProblem(fromJson(requestSchema, body), 7n)).toBe(codeOf(code));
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

describe("browser bridge screenshots", () => {
  it.each(vectors.screenshots)("$id", ({ max_bytes, max_chunk_bytes, chunks, result, picture_hex }) => {
    let first: proto.BrowserScreenshotChunk | undefined;
    let picture: Uint8Array | undefined;
    let received = 0;
    let got = "incomplete";
    for (const chunk of chunks) {
      expect(got).toBe("incomplete");
      if ("error" in chunk) {
        got = "dropped";
        continue;
      }
      const c = fromJson(proto.BrowserScreenshotChunkSchema, chunk);
      first ??= c;
      const { data, offset, totalBytes } = c;
      const same = (["format", "width", "height", "totalBytes"] as const).every((k) => c[k] === first?.[k]);
      if (
        !same ||
        totalBytes === 0 ||
        totalBytes > max_bytes ||
        data.length === 0 ||
        data.length > max_chunk_bytes ||
        offset !== received ||
        offset + data.length > totalBytes
      ) {
        got = "refused";
        continue;
      }
      picture ??= new Uint8Array(totalBytes);
      picture.set(data, offset);
      received += data.length;
      if (received === totalBytes) got = "complete";
    }
    expect(got).toBe(result);
    if (got === "complete") expect(picture && hex(picture)).toBe(picture_hex);
  });
});

const capabilityOf: Partial<Record<string, proto.BrowserCapability>> = {
  snapshot: BrowserCapability.SNAPSHOT,
  screenshot: BrowserCapability.SCREENSHOT,
  navigate: BrowserCapability.NAVIGATE,
  click: BrowserCapability.CLICK,
  type: BrowserCapability.TYPE,
  select: BrowserCapability.SELECT,
  scroll: BrowserCapability.SCROLL,
  uploadApprovedFile: BrowserCapability.UPLOAD_APPROVED_FILE,
  wait: BrowserCapability.WAIT,
};

type Request = proto.BrowserBridgeRequest;
type Result = proto.BrowserBridgeResponse["result"];

/** The part of Scope that decides what runs and what is answered. */
class ScopeSession {
  open = false;
  generation = 0n;
  executed: string[] = [];
  sent: proto.BrowserBridgeResponse[] = [];
  /** Each request ID of this session: an open action, one that has ended, or one answered at once. */
  private ids = new Map<string, "action" | "ended" | "immediate">();
  private waiting: Request[] = [];
  private running: Request | undefined;

  constructor(
    private readonly capabilities: proto.BrowserCapability[],
    private readonly approved: string[],
    private readonly files: Record<string, string[]>,
    private page: string,
  ) {}

  connect(generation: bigint): void {
    expect(generation > this.generation).toBe(true);
    this.open = true;
    this.generation = generation;
    this.ids.clear();
  }

  private send(requestId: string, result: Result): void {
    this.sent.push(create(responseSchema, { requestId, sessionGeneration: this.generation, result }));
  }

  private fail(id: string, code: proto.BrowserErrorCode, notExecuted: boolean): void {
    if (this.ids.get(id) === "action") this.ids.set(id, "ended");
    this.send(id, { case: "error", value: create(proto.BrowserBridgeErrorSchema, { code, notExecuted }) });
  }

  /** Ends the session. With `all`, every open request gets the code too. */
  end(code?: proto.BrowserErrorCode, all = false): void {
    if (!this.open) return;
    if (code !== undefined) {
      if (all && this.running) this.fail(this.running.requestId, code, false);
      if (all) for (const r of this.waiting) this.fail(r.requestId, code, true);
      this.fail("", code, false);
    }
    this.open = false;
    this.running = undefined;
    this.waiting = [];
  }

  request(r: Request): void {
    if (!this.open) return;
    const { requestId: id, action } = r;
    if (id === "" || new TextEncoder().encode(id).length > requestIdBytes || this.ids.has(id)) {
      this.end(BrowserErrorCode.INVALID_REQUEST);
      return;
    }
    const immediate = action.case === "cancel" || action.case === "getCapabilities";
    this.ids.set(id, immediate ? "immediate" : "action");
    const problem = requestProblem(r, this.generation);
    if (problem !== undefined) {
      this.fail(id, problem, true);
    } else if (action.case === "getCapabilities") {
      const value = create(proto.BrowserCapabilitiesSchema, { capabilities: this.capabilities });
      this.send(id, { case: "capabilities", value });
    } else if (action.case === "cancel") {
      const { targetRequestId } = action.value;
      const outcome = this.cancel(targetRequestId);
      const value = create(proto.BrowserCancelResultSchema, { targetRequestId, outcome });
      this.send(id, { case: "cancelResult", value });
    } else {
      this.waiting.push(r);
    }
  }

  private cancel(target: string): proto.BrowserCancelOutcome {
    if (this.ids.get(target) === "ended") return BrowserCancelOutcome.ALREADY_COMPLETED;
    if (this.ids.get(target) !== "action") return BrowserCancelOutcome.NOT_FOUND;
    const inFlight = this.running?.requestId === target;
    if (inFlight) this.running = undefined;
    else this.waiting = this.waiting.filter((r) => r.requestId !== target);
    this.fail(target, BrowserErrorCode.CANCELLED, !inFlight);
    return inFlight ? BrowserCancelOutcome.CANCELLED_IN_FLIGHT : BrowserCancelOutcome.CANCELLED_BEFORE_EXECUTION;
  }

  private refusal({ action }: Request): proto.BrowserErrorCode | undefined {
    const needed = capabilityOf[action.case ?? ""];
    if (needed === undefined || !this.capabilities.includes(needed)) return BrowserErrorCode.CAPABILITY_DENIED;
    const origin = action.case === "navigate" ? originOf(action.value.url) : this.page;
    if (origin === undefined || !this.approved.includes(origin)) return BrowserErrorCode.ORIGIN_APPROVAL_REQUIRED;
    if (action.case !== "uploadApprovedFile") return undefined;
    const origins = this.files[action.value.fileId];
    if (!origins) return BrowserErrorCode.FILE_NOT_APPROVED;
    return origins.includes(origin) ? undefined : BrowserErrorCode.FILE_ORIGIN_MISMATCH;
  }

  start(): void {
    if (!this.open || this.running) return;
    const next = this.waiting.shift();
    if (!next) return;
    const refusal = this.refusal(next);
    if (refusal !== undefined) {
      this.fail(next.requestId, refusal, true);
      return;
    }
    this.running = next;
    this.executed.push(next.requestId);
  }

  complete(error: proto.BrowserErrorCode | undefined, page: string | undefined): void {
    this.page = page ?? this.page;
    if (!this.running) return;
    const id = this.running.requestId;
    this.running = undefined;
    if (error !== undefined) {
      this.fail(id, error, false);
      return;
    }
    this.ids.set(id, "ended");
    const targetOrigin = this.approved.includes(this.page) ? this.page : "";
    this.send(id, { case: "actionOk", value: create(proto.BrowserActionOkSchema, { targetOrigin }) });
  }
}

describe("browser bridge sessions", () => {
  it.each(vectors.sessions)("$id", (c) => {
    const { capabilities } = fromJson(proto.BrowserCapabilitiesSchema, { capabilities: c.capabilities });
    const scope = new ScopeSession(capabilities, c.approved_origins, c.files, c.page_origin);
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
          scope.start();
          break;
        case "complete":
          scope.complete(codeOf(step.error), step.page_origin);
          break;
        case "stop":
          scope.end(BrowserErrorCode.CANCELLED, true);
          break;
        case "close_target":
          scope.end(BrowserErrorCode.TARGET_CLOSED, true);
          break;
        case "disconnect":
          scope.end();
          break;
        default:
          throw new Error(`unknown step ${step.op}`);
      }
      expect(scope.sent.map((r) => proto.toWireJson(responseSchema, r))).toEqual(step.sends);
      for (const r of scope.sent) if (r.requestId !== "") terminal.push(`${r.sessionGeneration} ${r.requestId}`);
    }
    expect(new Set(terminal).size).toBe(terminal.length);
    expect(scope.executed).toEqual(c.executed);
    expect(scope.open).toBe(c.open);
  });
});

// No debugger command, path of the user's machine or other tab gets in unnoticed.
it("has only the known names in browser_bridge.proto", () => {
  const file = proto.file_workfort_scope_v1_browser_bridge;
  expect(file.services).toEqual([]);
  expect(file.extensions).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => `${f.name}=${f.number}`)])),
  ).toEqual(vectors.fields);
  expect(
    Object.fromEntries(file.enums.map((e) => [e.name, e.values.map((v) => `${v.name}=${v.number}`)])),
  ).toEqual(vectors.enums);
  const forbidden = new RegExp(vectors.forbidden_names);
  expect(forbidden.test("host_path") && forbidden.test("tab_id") && forbidden.test("cdp_method")).toBe(true);
  const names = [
    ...file.messages.flatMap((m) => m.fields.map((f) => f.name)),
    ...file.enums.flatMap((e) => e.values.map((v) => v.name.toLowerCase())),
  ];
  expect(names.filter((n) => forbidden.test(n))).toEqual([]);
});
