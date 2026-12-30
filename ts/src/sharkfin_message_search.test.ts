import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { createHmac } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Identity {
  username: string;
  no_history?: boolean;
}
interface Channel {
  uuid: string;
  name: string;
  public: boolean;
  members: string[];
  denied: string[];
}
interface Message {
  channel: string;
  created_at: string;
  from: string;
  body: string;
  body_for?: Record<string, string>;
  deleted?: boolean;
  redacted?: boolean;
}
interface State {
  identities: Record<string, Identity>;
  channels: Record<string, Channel>;
  messages: Record<string, Message>;
}
/** Sets the given keys of the entry with each ID, or adds it. */
interface Patch {
  identities?: Record<string, Partial<Identity>>;
  channels?: Record<string, Partial<Channel>>;
  messages?: Record<string, Partial<Message>>;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_message_search.json", import.meta.url), "utf8"),
) as {
  nfc: [string, string][];
  requests: { id: string; query: string; body: JsonValue; limit: number }[];
  invalid_requests: { id: string; query: string }[];
  statuses: { id: string; caller: string | null; query: string; status: number }[];
  tokens: { id: string; text: string; tokens: string[] }[];
  matches: { id: string; q: string; body: string; match: boolean }[];
  snippets: { id: string; q: string; body: string; snippet: string; valid: boolean }[];
  responses: { id: string; body: JsonValue }[];
  equal_responses: { id: string; body: JsonValue; same_as: JsonValue }[];
  state: State;
  searches: {
    id: string;
    caller: string;
    request: JsonValue;
    pages: { ids: string[]; change_before?: Patch; limit?: number }[];
  }[];
  cursors: {
    id: string;
    issued_to: { caller: string; request: JsonValue } | null;
    cursor?: string;
    tamper?: string;
    change_first?: Patch;
    change_before?: Patch;
    caller: string;
    request: JsonValue;
    status: number;
  }[];
};

const requestSchema = proto.SearchMessagesRequestSchema;
const responseSchema = proto.SearchMessagesResponseSchema;

interface Token {
  text: string;
  start: number;
  end: number;
}

/** The simple lowercase: toLowerCase of a whole text depends on what is around a letter. */
const lower = (char: string) => [...char.toLowerCase()][0] ?? "";

/** The tokens of a text and where they are in its NFC form, in code points. */
function tokenize(text: string): Token[] {
  const normalized = text.normalize("NFC");
  return [...normalized.matchAll(/[\p{L}\p{M}\p{N}]+/gu)]
    .filter(([run]) => /[\p{L}\p{N}]/u.test(run))
    .map((found) => {
      const run = [...found[0]];
      const start = [...normalized.slice(0, found.index)].length;
      return { text: run.map(lower).join(""), start, end: start + run.length };
    });
}

function matches(q: string, body: string): boolean {
  const want = tokenize(q);
  const have = new Set(tokenize(body).map((t) => t.text));
  return want.length > 0 && want.every((t) => have.has(t.text));
}

/** The instant with nine digits of a second, so that instants compare as text. */
function readInstant(text: string): string {
  const [, seconds, fraction = ""] = /^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d{1,9}))?Z$/.exec(text) ?? [];
  if (!seconds) throw new Error("time");
  // Date moves February 30 and 24:00 to the next day.
  if (new Date(`${seconds}Z`).toISOString().slice(0, 19) !== seconds) throw new Error("time");
  return `${seconds}.${fraction.padEnd(9, "0")}Z`;
}

/** The rules of SearchMessagesRequest, except for the cursor. */
function check(req: proto.SearchMessagesRequest) {
  if (/^\p{White_Space}*$/u.test(req.q) || [...req.q.normalize("NFC")].length > 256) throw new Error("q");
  if (req.limit < 0 || req.limit > 100) throw new Error("limit");
  const after = req.after && readInstant(req.after);
  const before = req.before && readInstant(req.before);
  if (after && before && after >= before) throw new Error("after isn't before before");
}

/** Reads the query as Sharkfin does. URLSearchParams would accept text that isn't UTF-8. */
function parse(query: string) {
  const body: JsonObject = {};
  for (const pair of query.split("&").filter(Boolean)) {
    const [name = "", value = ""] = pair.split("=").map((part) => decodeURIComponent(part.replaceAll("+", " ")));
    if (name in body || !requestSchema.fields.some((f) => f.name === name)) throw new Error(`parameter ${name}`);
    if (name === "limit" && !/^-?\d+$/.test(value)) throw new Error("limit");
    body[name] = value;
  }
  return fromJson(requestSchema, body);
}

function readRequest(query: string) {
  const req = parse(query);
  check(req);
  return req;
}

describe("message search vectors", () => {
  it("list all text that NFC changes, for tests without a normalizer", () => {
    const { nfc, requests, invalid_requests, ...rest } = vectors;
    const queries = [...requests, ...invalid_requests].map((c) => c.query).filter((query) => query !== "q=%FF");
    const visit = (value: unknown): void => {
      if (typeof value === "string") {
        expect(nfc.reduce((text, [from, to]) => text.replaceAll(from, to), value)).toBe(value.normalize("NFC"));
      } else if (value && typeof value === "object") {
        Object.values(value).forEach(visit);
      }
    };
    visit(rest);
    visit(requests.map((c) => c.body));
    visit(queries.map((query) => decodeURIComponent(query)));
  });
});

describe("message search request", () => {
  it.each(vectors.requests)("$id", ({ query, body, limit }) => {
    const req = readRequest(query);
    expect(proto.toWireJson(requestSchema, req)).toEqual(body);
    expect(req.limit || 25).toBe(limit);
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ query }) => {
    expect(() => readRequest(query)).toThrow();
  });

  it("keeps its fields", () => {
    expect(requestSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "q"],
      [2, "channel"],
      [3, "from"],
      [4, "after"],
      [5, "before"],
      [6, "limit"],
      [7, "cursor"],
    ]);
  });
});

describe("message search text", () => {
  it.each(vectors.tokens)("tokens: $id", ({ text, tokens }) => {
    expect(tokenize(text).map((t) => t.text)).toEqual(tokens);
  });

  it.each(vectors.matches)("match: $id", ({ q, body, match }) => {
    expect(matches(q, body)).toBe(match);
  });
});

const maxSnippet = 240;

/** Whether the rules of SearchMessageHit.snippet allow it. */
function validSnippet(q: string, body: string, snippet: string): boolean {
  const text = body.normalize("NFC").split(/\p{White_Space}+/u).filter(Boolean).join(" ");
  const chars = [...text];
  const want = new Set(tokenize(q).map((t) => t.text));
  const found = tokenize(text).filter((t) => want.has(t.text));
  if ([...snippet].length > maxSnippet) return false;
  // Without a mark at an end, the piece reaches that end of the body.
  const allowed = (piece: string, cutStart: boolean, cutEnd: boolean) => {
    const length = [...piece].length;
    return chars.some((_, start) => {
      const end = start + length;
      if (end > chars.length || cutStart !== start > 0 || cutEnd !== end < chars.length) return false;
      if (chars.slice(start, end).join("") !== piece) return false;
      return found.some(
        (t) =>
          (start <= t.start && t.end <= end) ||
          (t.end - t.start > maxSnippet - 2 && start < t.end && t.start < end),
      );
    });
  };
  const first = snippet.startsWith("…");
  const last = snippet.endsWith("…");
  return (
    allowed(snippet, false, false) ||
    (first && allowed(snippet.slice(1), true, false)) ||
    (last && allowed(snippet.slice(0, -1), false, true)) ||
    (first && last && snippet.length > 1 && allowed(snippet.slice(1, -1), true, true))
  );
}

describe("message search snippet", () => {
  it.each(vectors.snippets)("$id", ({ q, body, snippet, valid }) => {
    expect(validSnippet(q, body, snippet)).toBe(valid);
  });
});

describe("message search response", () => {
  it.each(vectors.responses)("$id", ({ body }) => {
    const res = fromJson(responseSchema, body);
    expect(proto.toWireJson(responseSchema, res)).toEqual(body);
    expect(fromBinary(responseSchema, toBinary(responseSchema, res))).toEqual(res);
    for (const { message, channelUuid, snippet } of res.results) {
      expect(channelUuid).not.toBe("");
      expect(message?.id).toBeGreaterThan(0n);
      expect(message?.seq).toBeGreaterThan(0n);
      expect(message?.channel).toBeTruthy();
      expect(message?.channelType).toBeTruthy();
      expect(validSnippet("deploy", message?.body ?? "", snippet)).toBe(true);
    }
  });

  it.each(vectors.equal_responses)("reads $id the same", ({ body, same_as }) => {
    expect(fromJson(responseSchema, body)).toEqual(fromJson(responseSchema, same_as));
  });

  it("keeps its fields", () => {
    expect(responseSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "results"],
      [2, "next_cursor"],
    ]);
    expect(proto.SearchMessageHitSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "message"],
      [2, "channel_uuid"],
      [3, "channel_display_name"],
      [4, "snippet"],
    ]);
  });
});

/** What a cursor is bound to, as one text. */
const bind = (route: string, caller: string, req: proto.SearchMessagesRequest) =>
  JSON.stringify([
    route,
    caller,
    req.q.normalize("NFC"),
    req.channel,
    req.from,
    req.after && readInstant(req.after),
    req.before && readInstant(req.before),
  ]);

interface Position {
  createdAt: string;
  id: string;
}
/** The content of one way to make the opaque cursor: the content and its HMAC, both in base64url. */
interface Cursor extends Position {
  bound: string;
}

const searchRoute = "messages/search";
const searchKey = "key of the reference in this test";

const sign = (payload: string, key = searchKey) =>
  `${payload}.${createHmac("sha256", key).update(payload).digest("base64url")}`;
const encode = (cursor: Cursor) => Buffer.from(JSON.stringify(cursor)).toString("base64url");
const decode = (payload: string) => JSON.parse(Buffer.from(payload, "base64url").toString()) as Cursor;

function readCursor(text: string): Cursor {
  const [payload = ""] = text.split(".");
  if (text !== sign(payload)) throw new Error("the cursor isn't authentic");
  return decode(payload);
}

/** Changes a cursor as the vectors name it. */
function tamper(text: string, how?: string): string {
  const [payload = "", mac = ""] = text.split(".");
  const cursor = decode(payload);
  const rebind = (index: number, value: string) => {
    const bound = JSON.parse(cursor.bound) as string[];
    bound[index] = value;
    return encode({ ...cursor, bound: JSON.stringify(bound) });
  };
  switch (how) {
    case undefined:
      return text;
    case "position":
      return `${encode({ ...cursor, id: `${BigInt(cursor.id) + 1n}` })}.${mac}`;
    case "caller":
      return `${rebind(1, "id-2")}.${mac}`;
    case "signature":
      return `${payload}.${mac.startsWith("A") ? "B" : "A"}${mac.slice(1)}`;
    case "no-signature":
      return payload;
    case "truncated":
      return text.slice(0, -1);
    case "other-key":
      return sign(payload, "another key");
    case "other-route":
      return sign(rebind(0, "me/decisions"));
    default:
      throw new Error(`unknown tamper ${how}`);
  }
}

function apply(state: State, patch: Patch = {}): State {
  const merge = <T>(entries: Record<string, T>, changes: Record<string, Partial<T>> = {}) => ({
    ...entries,
    ...Object.fromEntries(
      Object.entries(changes).map(([id, keys]) => [id, { ...entries[id], ...keys } as T]),
    ),
  });
  return {
    identities: merge(state.identities, patch.identities),
    channels: merge(state.channels, patch.channels),
    messages: merge(state.messages, patch.messages),
  };
}

function compare(a: Position, b: Position): number {
  if (a.createdAt !== b.createdAt) return a.createdAt < b.createdAt ? -1 : 1;
  return Number(BigInt(a.id) - BigInt(b.id));
}

/** Answers a request of a caller, null when not signed in. */
function search(state: State, caller: string | null, req: proto.SearchMessagesRequest) {
  const refuse = (status: number) => ({ status, ids: [] as string[], next: "" });
  if (caller === null) return refuse(401);
  if (state.identities[caller]?.no_history) return refuse(403);
  let last: Cursor | undefined;
  let bound: string;
  try {
    check(req);
    bound = bind(searchRoute, caller, req);
    if (req.cursor) last = readCursor(req.cursor);
    if (last && last.bound !== bound) throw new Error("the cursor is for another search");
  } catch {
    return refuse(400);
  }
  const after = req.after && readInstant(req.after);
  const before = req.before && readInstant(req.before);
  const rows = Object.entries(state.messages)
    .map(([id, message]) => ({ id, message, createdAt: readInstant(message.created_at) }))
    .filter(({ id, message, createdAt }) => {
      const channel = state.channels[message.channel];
      if (!channel || message.deleted || message.redacted) return false;
      if (channel.denied.includes(caller) || !(channel.public || channel.members.includes(caller))) return false;
      if (req.channel && req.channel !== channel.name && req.channel !== channel.uuid) return false;
      if (req.from && req.from !== state.identities[message.from]?.username) return false;
      if ((after && createdAt <= after) || (before && createdAt >= before)) return false;
      if (last && compare({ id, createdAt }, last) >= 0) return false;
      return matches(req.q, message.body_for?.[caller] ?? message.body);
    })
    .sort((a, b) => compare(b, a));
  const page = rows.slice(0, req.limit || 25);
  const end = page.at(-1);
  return {
    status: 200,
    ids: page.map((row) => row.id),
    next: end && rows.length > page.length ? sign(encode({ bound, createdAt: end.createdAt, id: end.id })) : "",
  };
}

describe("message search status", () => {
  it.each(vectors.statuses)("$id", ({ caller, query, status }) => {
    expect(search(vectors.state, caller, parse(query)).status).toBe(status);
  });
});

describe("message search pages", () => {
  it.each(vectors.searches)("$id", ({ caller, request, pages }) => {
    const req = fromJson(requestSchema, request);
    const { limit } = req;
    let state = vectors.state;
    pages.forEach((want, i) => {
      if (i > 0) expect(req.cursor).not.toBe("");
      state = apply(state, want.change_before);
      req.limit = want.limit ?? limit;
      const got = search(state, caller, req);
      expect(got.status).toBe(200);
      expect(got.ids).toEqual(want.ids);
      req.cursor = got.next;
    });
    expect(req.cursor).toBe("");
  });
});

describe("message search cursor", () => {
  it.each(vectors.cursors)("$id", (c) => {
    const state = apply(vectors.state, c.change_first);
    const req = fromJson(requestSchema, c.request);
    req.cursor = c.cursor ?? "";
    if (c.issued_to) {
      const first = search(state, c.issued_to.caller, fromJson(requestSchema, c.issued_to.request));
      expect(first.next).not.toBe("");
      req.cursor = tamper(first.next, c.tamper);
    }
    expect(search(apply(state, c.change_before), c.caller, req).status).toBe(c.status);
  });
});
