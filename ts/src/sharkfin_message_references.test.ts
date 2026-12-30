import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHmac } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Channel {
  name: string;
  aliases: string[];
  type: string;
  public: boolean;
  members: string[];
  denied: string[];
}
interface Message {
  channel: string;
  seq: string;
  created_at: string;
  body: string;
  removed: string;
  /**
   * What Sharkfin stores for each reference in the body: the target it resolved to
   * (`<channel UUID>#<seq>`), or null. Not in the vectors.
   */
  refs?: Record<string, string | null>;
}
interface State {
  channels: Record<string, Channel>;
  messages: Record<string, Message>;
}
interface Patch {
  channels?: Record<string, Partial<Channel>>;
  messages?: Record<string, Partial<Message>>;
}
/** What a cursor is bound to. */
interface List {
  caller: string;
  channel: string;
  seq: string;
  order?: string;
}
interface Read extends List {
  limit?: number;
  next?: boolean;
  status: number;
  ids?: string[];
  more?: boolean;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_message_references.json", import.meta.url), "utf8"),
) as {
  requests: { id: string; target: string; body: JsonValue; limit: number; order: string }[];
  invalid_requests: { id: string; target: string }[];
  cursors: { id: string; issued_to: List | null; tamper?: string; cursor?: string; used_by: List; status: number }[];
  responses: { id: string; body: JsonValue }[];
  parses: { id: string; body: string; references: string[] }[];
  backfills: { id: string; channel_ref: string; led_to: string[]; resolves_to: string | null }[];
  state: State;
  scenarios: { id: string; steps: { change?: Patch; restore?: boolean; read?: Read }[] }[];
};

const requestSchema = proto.ListMessageReferencesRequestSchema;
const responseSchema = proto.ListMessageReferencesResponseSchema;

const validSeq = (text: string) => /^[1-9][0-9]*$/.test(text) && BigInt(text) < 2n ** 63n;

/** Reads the path and query as Sharkfin does, without the cursor's text. */
function readRequest(target: string) {
  const url = new URL(target, "http://sharkfin.invalid");
  const path = /^\/api\/v1\/channels\/([^/]+)\/messages\/([^/]+)\/references$/.exec(url.pathname);
  const channel = decodeURIComponent(path?.[1] ?? "");
  const seq = decodeURIComponent(path?.[2] ?? "");
  if (!validSeq(seq)) throw new Error("path");
  const body: JsonObject = { channel, seq };
  for (const [name, value] of url.searchParams) {
    if (name in body || !["limit", "order", "cursor"].includes(name)) throw new Error(`parameter ${name}`);
    if (name === "limit" && !/^-?\d+$/.test(value)) throw new Error("limit");
    body[name] = value;
  }
  const req = fromJson(requestSchema, body);
  if (req.limit < 0 || req.limit > 200) throw new Error("limit");
  if (!["", "asc", "desc"].includes(req.order)) throw new Error("order");
  return req;
}

describe("message references request", () => {
  it.each(vectors.requests)("$id", ({ target, body, limit, order }) => {
    const req = readRequest(target);
    expect(proto.toWireJson(requestSchema, req)).toEqual(body);
    expect(req.limit || 50).toBe(limit);
    expect(req.order || "asc").toBe(order);
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ target }) => {
    expect(() => readRequest(target)).toThrow();
  });

  it("keeps its fields", () => {
    expect(requestSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "channel"],
      [2, "seq"],
      [3, "limit"],
      [4, "order"],
      [5, "cursor"],
    ]);
  });
});

describe("message references response", () => {
  it.each(vectors.responses)("$id", ({ body }) => {
    const res = fromJson(responseSchema, body);
    expect(proto.toWireJson(responseSchema, res)).toEqual(body);
    expect(fromBinary(responseSchema, toBinary(responseSchema, res))).toEqual(res);
    expect(res.targetChannelUuid).not.toBe("");
    expect(res.targetChannel).not.toBe("");
    expect(res.targetSeq).toBeGreaterThan(0n);
    for (const { message, channelUuid } of res.references) {
      expect(channelUuid).not.toBe("");
      expect(message?.channel).toBeTruthy();
      expect(message?.channelType).toBeTruthy();
      expect(message?.seq).toBeGreaterThan(0n);
    }
  });

  it("keeps its fields", () => {
    expect(responseSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "target_channel_uuid"],
      [2, "target_channel"],
      [3, "target_seq"],
      [4, "references"],
      [5, "next_cursor"],
    ]);
    expect(proto.MessageReferenceSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "message"],
      [2, "channel_uuid"],
      [3, "channel_display_name"],
    ]);
  });
});

/** One way to make the opaque cursor: JSON and its HMAC. */
interface Position extends List {
  created_at: string;
  id: string;
}

const encode = (at: Position) => Buffer.from(JSON.stringify(at)).toString("base64url");
const mac = (payload: string, key = "test key") => createHmac("sha256", key).update(payload).digest("base64url");
const writeCursor = (at: Position, key?: string) => `${encode(at)}.${mac(encode(at), key)}`;

function readCursor(text: string, list: List): Position {
  const [payload = "", code] = text.split(".");
  if (code !== mac(payload)) throw new Error("the cursor is not authentic");
  const at = JSON.parse(Buffer.from(payload, "base64url").toString()) as Position;
  if (at.caller !== list.caller || at.channel !== list.channel || at.seq !== list.seq || at.order !== list.order) {
    throw new Error("the cursor is for another list");
  }
  return at;
}

function tampered(at: Position, how: string | undefined, usedBy: List): string {
  const [payload = "", code = ""] = writeCursor(at).split(".");
  switch (how) {
    case undefined:
      return `${payload}.${code}`;
    case "position":
      return `${encode({ ...at, id: "1" })}.${code}`;
    case "caller":
      return `${encode({ ...at, caller: usedBy.caller })}.${code}`;
    case "mac":
      return `${payload}.${"A".repeat(code.length)}`;
    case "no_mac":
      return payload;
    case "other_key":
      return writeCursor(at, "other key");
    case "truncated":
      return `${payload}.${code}`.slice(0, -4);
    default:
      throw new Error(`unknown tamper ${how}`);
  }
}

describe("message references cursor", () => {
  it.each(vectors.cursors)("$id", ({ issued_to, tamper, cursor, used_by, status }) => {
    let text = cursor ?? "";
    if (issued_to) {
      const { caller, channel, seq, order } = issued_to;
      const at = { caller, channel, seq, order: order || "asc", created_at: "2026-12-01T09:00:11.000000Z", id: "102" };
      text = tampered(at, tamper, used_by);
    }
    let got = 200;
    try {
      readCursor(text, { ...used_by, order: used_by.order || "asc" });
    } catch {
      got = 400;
    }
    expect(got).toBe(status);
  });
});

/** Each reference in the body once, as channel#N. Knows enough GFM for the vectors. */
function parseReferences(body: string): string[] {
  const text = body
    .replace(/^ {0,3}(`{3,}(?=[^`\n]*$)|~{3,})[^\n]*\n(?:[\s\S]*?^ {0,3}\1[`~]*[ \t]*$|[\s\S]*(?![\s\S]))/gm, " ")
    .replace(/(?<!`)(`+)(?!`)[\s\S]*?(?<!`)\1(?!`)/g, " ");
  const refs = [...text.matchAll(/#([A-Za-z0-9][A-Za-z0-9_.-]*)[#/]([0-9]+)(?!\w)/g)]
    .filter(([, , seq = ""]) => validSeq(seq))
    .map(([, channel, seq]) => `${channel}#${seq}`);
  return [...new Set(refs)];
}

describe("message reference text", () => {
  it.each(vectors.parses)("$id", ({ body, references }) => {
    expect(parseReferences(body)).toEqual(references);
  });

  it.each(vectors.backfills)("backfills $id", ({ led_to, resolves_to }) => {
    expect(led_to.length === 1 ? led_to[0] : null).toBe(resolves_to);
  });
});

function find(state: State, channel: string, seq: string): { uuid: string; id?: string } | undefined {
  const uuid = Object.entries(state.channels).find(
    ([u, ch]) => u === channel || ch.name === channel || ch.aliases.includes(channel),
  )?.[0];
  if (uuid === undefined) return undefined;
  const id = Object.entries(state.messages).find(([, m]) => m.channel === uuid && m.seq === seq)?.[0];
  return id === undefined ? { uuid } : { uuid, id };
}

/** Resolves the references that the bodies of these messages have now and hadn't before. */
function store(state: State, ids: string[]): void {
  for (const id of ids.sort((a, b) => Number(BigInt(a) - BigInt(b)))) {
    const message = state.messages[id];
    if (!message) throw new Error(`no message ${id}`);
    const before = message.refs ?? {};
    message.refs = Object.fromEntries(
      parseReferences(message.body).map((ref) => {
        const stored = before[ref];
        if (stored !== undefined) return [ref, stored];
        const [channel = "", seq = ""] = ref.split("#");
        const target = find(state, channel, seq);
        return [ref, target?.id === undefined ? null : `${target.uuid}#${seq}`];
      }),
    );
  }
}

function apply(state: State, { channels = {}, messages = {} }: Patch): void {
  for (const [id, keys] of Object.entries(channels)) {
    state.channels[id] = { ...state.channels[id], ...keys } as Channel;
  }
  for (const [id, keys] of Object.entries(messages)) {
    state.messages[id] = { ...state.messages[id], ...keys } as Message;
  }
  store(state, Object.keys(messages).filter((id) => messages[id]?.body !== undefined));
}

function canRead(state: State, caller: string, uuid: string): boolean {
  const channel = state.channels[uuid];
  return !!channel && !channel.denied.includes(caller) && (channel.public || channel.members.includes(caller));
}

function compare(a: Position, b: Position): number {
  if (a.created_at !== b.created_at) return a.created_at < b.created_at ? -1 : 1;
  return Number(BigInt(a.id) - BigInt(b.id));
}

function readPage(state: State, read: Read, cursor: string): { status: number; ids?: string[]; next: string } {
  const { caller, seq } = read;
  const found = find(state, read.channel, seq);
  const target = found?.id === undefined ? undefined : state.messages[found.id];
  if (!found?.id || !target || target.removed || !canRead(state, caller, found.uuid)) return { status: 404, next: "" };
  const list = { caller, channel: found.uuid, seq, order: read.order || "asc" };
  let after: Position | undefined;
  if (cursor) {
    try {
      after = readCursor(cursor, list);
    } catch {
      return { status: 400, next: "" };
    }
  }
  const sign = list.order === "desc" ? -1 : 1;
  const at = { ...list, created_at: target.created_at, id: found.id };
  const rows = Object.entries(state.messages)
    .filter(([, m]) => Object.values(m.refs ?? {}).includes(`${found.uuid}#${seq}`))
    .filter(([, m]) => !m.removed && canRead(state, caller, m.channel))
    .map(([id, m]) => ({ ...list, created_at: m.created_at, id }))
    .filter((row) => compare(row, at) > 0 && (!after || sign * compare(row, after) > 0))
    .sort((a, b) => sign * compare(a, b));
  const page = rows.slice(0, read.limit || 50);
  const last = page.at(-1);
  return { status: 200, ids: page.map((row) => row.id), next: last && rows.length > page.length ? writeCursor(last) : "" };
}

describe("message references scenarios", () => {
  it.each(vectors.scenarios)("$id", ({ steps }) => {
    let state = structuredClone(vectors.state);
    store(state, Object.keys(state.messages));
    let cursor = "";
    for (const { change, restore, read } of steps) {
      if (change) apply(state, change);
      if (restore) state = JSON.parse(JSON.stringify(state)) as State;
      if (!read) continue;
      if (read.next) expect(cursor).not.toBe("");
      const got = readPage(state, read, read.next ? cursor : "");
      expect(got.status).toBe(read.status);
      expect(got.ids).toEqual(read.ids);
      expect(got.next !== "").toBe(read.more ?? false);
      cursor = got.next || cursor;
    }
  });
});
