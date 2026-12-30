import { fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Identity {
  username: string;
  type: string;
}
interface Channel {
  type: string;
  public: boolean;
  members: string[];
  denied: string[];
  read_only?: string[];
  archived: boolean;
}
interface Card {
  channel: string;
  sent_at: string;
  sender: string;
  kind: string;
  for: string[];
  targets: string[];
  responses: string[];
  unticked: number;
}
interface State {
  identities: Record<string, Identity>;
  channels: Record<string, Channel>;
  cards: Record<string, Card>;
}
/** Sets the given keys of the entry with each ID, or adds it. */
interface Patch {
  identities?: Record<string, Partial<Identity>>;
  channels?: Record<string, Partial<Channel>>;
  cards?: Record<string, Partial<Card>>;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_decisions.json", import.meta.url), "utf8"),
) as {
  requests: { id: string; query: string; body: JsonValue; limit: number; scope: string; order: string }[];
  invalid_requests: { id: string; query: string }[];
  cursors: {
    id: string;
    issued_to: { caller: string; scope: string; order?: string; legacy?: boolean } | null;
    cursor?: string;
    caller: string;
    scope: string;
    order?: string;
    status: number;
  }[];
  responses: { id: string; body: JsonValue }[];
  state: State;
  lists: {
    id: string;
    caller: string;
    scope: string;
    order?: string;
    limit: number;
    open_count: number;
    pages: { ids: string[]; change_before?: Patch; limit?: number; open_count?: number }[];
  }[];
  bindings: { id: string; for: string[]; targets: string[]; untargeted: boolean }[];
  changes: {
    id: string;
    change: Patch;
    affected: string[];
    after: { caller: string; scope: string; ids: string[]; open_count: number }[];
  }[];
  withdrawals: {
    id: string;
    change_before?: Patch;
    change_during?: Patch;
    caller: string;
    card: string;
    status: number;
    responses: string[];
    sent_before: boolean;
    sent_after: boolean;
  }[];
  frames: { id: string; body: JsonValue }[];
  invalid_event_data: { id: string; body: JsonValue }[];
};

const scopes = ["for_me", "untargeted", "sent"];

const requestSchema = proto.ListMyDecisionsRequestSchema;
const responseSchema = proto.ListMyDecisionsResponseSchema;

/** Reads the query as Sharkfin does, without the cursor's text. */
function readRequest(query: string) {
  const body: JsonObject = {};
  for (const [name, value] of new URLSearchParams(query)) {
    if (name in body || !requestSchema.fields.some((f) => f.name === name)) throw new Error(`parameter ${name}`);
    if (name === "limit" && !/^-?\d+$/.test(value)) throw new Error("limit");
    body[name] = value;
  }
  const req = fromJson(requestSchema, body);
  if (req.limit < 0 || req.limit > 200) throw new Error("limit");
  if (!["", ...scopes].includes(req.scope)) throw new Error("scope");
  if (!["", "asc", "desc"].includes(req.order)) throw new Error("order");
  return req;
}

describe("decisions request", () => {
  it.each(vectors.requests)("$id", ({ query, body, limit, scope, order }) => {
    const req = readRequest(query);
    expect(proto.toWireJson(requestSchema, req)).toEqual(body);
    expect(req.limit || 50).toBe(limit);
    expect(req.scope || "for_me").toBe(scope);
    expect(req.order || "asc").toBe(order);
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ query }) => {
    expect(() => readRequest(query)).toThrow();
  });

  it("has nothing that names another user", () => {
    expect(requestSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "limit"],
      [2, "cursor"],
      [3, "scope"],
      [4, "order"],
    ]);
  });
});

describe("decisions response", () => {
  it.each(vectors.responses)("$id", ({ body }) => {
    const res = fromJson(responseSchema, body);
    expect(proto.toWireJson(responseSchema, res)).toEqual(body);
    expect(fromBinary(responseSchema, toBinary(responseSchema, res))).toEqual(res);
    for (const { message, channelUuid } of res.decisions) {
      expect(channelUuid).not.toBe("");
      expect(message?.channel).toBeTruthy();
      expect(message?.channelType).toBeTruthy();
      expect(message?.seq).toBeGreaterThan(0n);
      const { a2ui_prompt } = JSON.parse(message?.metadata ?? "{}") as { a2ui_prompt: JsonValue };
      expect(fromJson(proto.QuestionPromptSchema, a2ui_prompt).question).not.toBe("");
    }
  });

  it("keeps its fields", () => {
    expect(responseSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "decisions"],
      [2, "open_count"],
      [3, "next_cursor"],
    ]);
    expect(proto.DecisionItemSchema.fields.map((f) => [f.number, f.name])).toEqual([
      [1, "message"],
      [2, "channel_uuid"],
      [3, "channel_display_name"],
    ]);
  });
});

/** One way to make the opaque cursor. */
interface Position {
  caller: string;
  scope: string;
  /** Absent in a cursor from before the field existed, which is ascending. */
  order?: string;
  sentAt: string;
  id: string;
}

const writeCursor = (at: Position) => Buffer.from(JSON.stringify(at)).toString("base64url");

function readCursor(text: string, caller: string, scope: string, order: string): Position {
  const at = JSON.parse(Buffer.from(text, "base64url").toString()) as Position;
  if (at.caller !== caller || at.scope !== scope || (at.order ?? "asc") !== order) throw new Error("the cursor is for another list");
  return at;
}

describe("decisions cursor", () => {
  it.each(vectors.cursors)("$id", ({ issued_to, cursor, caller, scope, order, status }) => {
    const text = issued_to
      ? writeCursor({
          caller: issued_to.caller,
          scope: issued_to.scope || "for_me",
          ...(issued_to.legacy ? {} : { order: issued_to.order || "asc" }),
          sentAt: "2026-12-01T09:00:00.000Z",
          id: "9",
        })
      : (cursor ?? "");
    let got = 200;
    try {
      readCursor(text, caller, scope || "for_me", order || "asc");
    } catch {
      got = 400;
    }
    expect(got).toBe(status);
  });
});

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
    cards: merge(state.cards, patch.cards),
  };
}

function compare(a: Position, b: Position): number {
  if (a.sentAt !== b.sentAt) return a.sentAt < b.sentAt ? -1 : 1;
  return Number(BigInt(a.id) - BigInt(b.id));
}

const isOpen = (card?: Card) =>
  card !== undefined &&
  card.responses.length === 0 &&
  (card.kind === "question" || (card.kind === "checklist" && card.unticked > 0));

function canRead(state: State, id: string, channelId: string): boolean {
  const channel = state.channels[channelId];
  return !!channel && !channel.denied.includes(id) && (channel.public || channel.members.includes(id));
}

/** All cards in the scope, oldest first. */
function open(state: State, caller: string, scope: string): Position[] {
  return Object.entries(state.cards)
    .filter(([, card]) => {
      const channel = state.channels[card.channel];
      if (!channel || channel.archived || !canRead(state, caller, card.channel) || !isOpen(card)) return false;
      if (scope === "for_me") return card.targets.includes(caller);
      if (scope === "sent") return card.sender === caller;
      const member = channel.members.includes(caller);
      const person = state.identities[caller]?.type === "user";
      return card.for.length === 0 && member && channel.type === "channel" && person;
    })
    .map(([id, card]) => ({ caller, scope, sentAt: card.sent_at, id }))
    .sort(compare);
}

function readPage(state: State, caller: string, scope: string, order: string, cursor: string, limit: number) {
  const sign = order === "desc" ? -1 : 1;
  let cards = open(state, caller, scope)
    .map((c) => ({ ...c, order }))
    .sort((a, b) => sign * compare(a, b));
  if (cursor !== "") {
    const after = readCursor(cursor, caller, scope, order);
    cards = cards.filter((c) => sign * compare(c, after) > 0);
  }
  const page = cards.slice(0, limit);
  const last = page.at(-1);
  return {
    ids: page.map((c) => c.id),
    open_count: open(state, caller, "for_me").length,
    next: last && cards.length > limit ? writeCursor(last) : "",
  };
}

describe("decisions pages", () => {
  it.each(vectors.lists)("$id", ({ caller, scope, order, limit, open_count, pages }) => {
    let state = vectors.state;
    let cursor = "";
    pages.forEach((want, i) => {
      if (i > 0) expect(cursor).not.toBe("");
      state = apply(state, want.change_before);
      const got = readPage(state, caller, scope || "for_me", order || "asc", cursor, want.limit ?? (limit || 50));
      expect(got.ids).toEqual(want.ids);
      expect(got.open_count).toBe(want.open_count ?? open_count);
      cursor = got.next;
    });
    expect(cursor).toBe("");
  });
});

describe("decisions targets", () => {
  it.each(vectors.bindings)("$id", ({ for: names, targets, untargeted }) => {
    const bound = names.flatMap((name) => {
      const found = Object.entries(vectors.state.identities).filter(([, who]) => who.username === name);
      return found.length === 1 ? found.map(([id]) => id) : [];
    });
    expect([...new Set(bound)]).toEqual(targets);
    // Not bound.length === 0: that would show a private question to everyone.
    expect(names.length === 0).toBe(untargeted);
  });
});

/** Who gets the event when cards are posted or closed, each once, by the rule of DecisionsChangedEvent. */
function told(before: State, after: State, cards: Patch["cards"] = {}): string[] {
  const ids = Object.keys(cards).flatMap((id) => {
    const card = after.cards[id];
    if (!card || isOpen(card) === isOpen(before.cards[id])) return [];
    const channel = after.channels[card.channel];
    const people =
      card.for.length === 0 && channel?.type === "channel"
        ? channel.members.filter((m) => after.identities[m]?.type === "user")
        : [];
    return [card.sender, ...card.targets, ...people].filter((who) => canRead(after, who, card.channel));
  });
  return [...new Set(ids)].sort();
}

describe("decisions.changed", () => {
  it.each(vectors.changes)("$id", ({ change, affected, after }) => {
    const state = apply(vectors.state, change);
    const changed = Object.keys(state.identities).filter((id) =>
      scopes.some(
        (scope) => JSON.stringify(open(vectors.state, id, scope)) !== JSON.stringify(open(state, id, scope)),
      ),
    );
    expect(changed.sort()).toEqual(affected);
    if (!change.identities && !change.channels) {
      expect(told(vectors.state, state, change.cards)).toEqual(affected);
    }
    for (const { caller, scope, ids, open_count } of after) {
      expect(readPage(state, caller, scope, "asc", "", 200)).toEqual({ ids, open_count, next: "" });
    }
  });

  it.each(vectors.frames)("$id", ({ body }) => {
    const frame = fromJson(proto.SocketFrameSchema, body);
    expect(proto.toWireJson(proto.SocketFrameSchema, frame)).toEqual(body);
    expect(frame.type).toBe("decisions.changed");
    expect(frame.d ?? {}).toEqual({});
    expect(proto.toWireJson(proto.DecisionsChangedEventSchema, fromJson(proto.DecisionsChangedEventSchema, {}))).toEqual({});
  });

  it.each(vectors.invalid_event_data)("never holds a $id", ({ body }) => {
    expect(() => fromJson(proto.DecisionsChangedEventSchema, body)).toThrow();
  });

  it("has no fields", () => {
    expect(proto.DecisionsChangedEventSchema.fields).toEqual([]);
  });
});

/** ResolveQuestionRequest with `withdrawn`, by a caller who is no prompt resolver. */
function withdraw(state: State, caller: string, id: string, during?: Patch): { state: State; status: number } {
  const card = state.cards[id];
  const channel = card && state.channels[card.channel];
  if (!card || !channel) throw new Error(`no card ${id}`);
  const canWrite = canRead(state, caller, card.channel) && !channel.read_only?.includes(caller);
  if (!canWrite || card.sender !== caller) return { state, status: 403 };
  if (channel.archived || card.responses.length > 0) return { state, status: 409 };
  // What others commit between the checks and storing the response.
  const now = apply(state, during);
  if (now.cards[id]?.responses.length) return { state: now, status: 409 };
  return { state: apply(now, { cards: { [id]: { responses: ["withdrawn"] } } }), status: 200 };
}

describe("decisions withdrawal", () => {
  it.each(vectors.withdrawals)("$id", (c) => {
    const listed = (state: State) => open(state, c.caller, "sent").some(({ id }) => id === c.card);
    const before = apply(vectors.state, c.change_before);
    expect(listed(before)).toBe(c.sent_before);
    const { state, status } = withdraw(before, c.caller, c.card, c.change_during);
    expect(status).toBe(c.status);
    expect(state.cards[c.card]?.responses).toEqual(c.responses);
    expect(listed(state)).toBe(c.sent_after);
  });
});
