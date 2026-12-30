import { create, fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Channel {
  type: string;
  name: string;
  display_name: string;
  parent: string;
  public: boolean;
  members: string[];
  denied: string[];
  archived: boolean;
}
interface Step {
  change?: Record<string, Partial<Channel>>;
  caller: string;
  put?: { parent: string; body: JsonValue };
  status: number;
  order?: JsonValue;
  parents?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_sidebar_order.json", import.meta.url), "utf8"),
) as {
  cache_control: string;
  responses: { id: string; body: JsonValue }[];
  requests: { id: string; body: JsonValue; expected_revision: string; children: string[] }[];
  invalid_requests: { id: string; body: JsonValue }[];
  state: Record<string, Channel>;
  refused_parents: { status: number; caller: string; parents: { why: string; parent: string }[] };
  refused_children: { status: number; caller: string; parent: string; children: { why: string; child: string }[] };
  scenarios: { id: string; steps: Step[] }[];
};

const responseSchema = proto.GetSidebarOrderResponseSchema;
const orderSchema = proto.SidebarOrderSchema;
const requestSchema = proto.SetSidebarOrderRequestSchema;

class Refusal extends Error {
  constructor(
    readonly status: number,
    text: string,
  ) {
    super(text);
  }
}

function readRequest(body: JsonValue) {
  let req;
  try {
    req = fromJson(requestSchema, body);
  } catch {
    throw new Refusal(400, "invalid body");
  }
  const { expectedRevision, childChannelUuids } = req;
  if (expectedRevision === undefined || expectedRevision < 0n) throw new Refusal(400, "expected_revision is required");
  if (new Set(childChannelUuids).size !== childChannelUuids.length) throw new Refusal(400, "a child is listed twice");
  return { expectedRevision, childChannelUuids };
}

const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

/** A small model of the rules in sidebar_order_api.proto. */
class Server {
  readonly channels = structuredClone(vectors.state);
  private readonly saved = new Map<string, { children: string[]; revision: bigint }>();

  apply(change: Step["change"] = {}) {
    for (const [id, patch] of Object.entries(change)) {
      this.channels[id] = { ...this.channels[id], ...patch } as Channel;
    }
  }

  private visible(caller: string, id: string) {
    const ch = this.channels[id];
    return (
      ch !== undefined &&
      ch.type === "channel" &&
      !ch.archived &&
      !ch.denied.includes(caller) &&
      (ch.public || ch.members.includes(caller))
    );
  }

  /** The visible children of a visible parent, alphabetically. */
  private children(caller: string, parent: string) {
    return Object.entries(this.channels)
      .filter(([id, ch]) => ch.parent === parent && this.visible(caller, id))
      .sort(
        ([a, x], [b, y]) =>
          compare((x.display_name || x.name).toLowerCase(), (y.display_name || y.name).toLowerCase()) ||
          compare(x.name, y.name) ||
          compare(a, b),
      )
      .map(([id]) => id);
  }

  private order(caller: string, parent: string) {
    const saved = this.saved.get(`${caller} ${parent}`);
    const children = this.children(caller, parent);
    const sorted = (saved?.children ?? []).filter((id) => children.includes(id));
    return create(orderSchema, {
      parentChannelUuid: parent,
      childChannelUuids: [...sorted, ...children.filter((id) => !sorted.includes(id))],
      sortedCount: sorted.length,
      revision: saved?.revision ?? 0n,
    });
  }

  get(caller: string) {
    const parents = Object.keys(this.channels)
      .sort(compare)
      .filter((id) => this.visible(caller, id) && this.children(caller, id).length > 0)
      .map((id) => this.order(caller, id));
    return create(responseSchema, { parents });
  }

  put(caller: string, parent: string, body: JsonValue) {
    const req = readRequest(body);
    if (!this.visible(caller, parent)) throw new Refusal(404, "channel not found");
    const key = `${caller} ${parent}`;
    const revision = this.saved.get(key)?.revision ?? 0n;
    if (req.expectedRevision !== revision) throw new Refusal(409, "the order has changed");
    const children = this.children(caller, parent);
    if (!req.childChannelUuids.every((id) => children.includes(id))) {
      throw new Refusal(400, "a listed channel is not a sub-channel of this channel");
    }
    this.saved.set(key, { children: req.childChannelUuids, revision: revision + 1n });
    return this.order(caller, parent);
  }
}

function refusal(run: () => unknown): Refusal {
  try {
    run();
  } catch (e) {
    if (e instanceof Refusal) return e;
    throw e;
  }
  throw new Error("accepted");
}

describe("sidebar order messages", () => {
  it.each(vectors.responses)("$id", ({ body }) => {
    const res = fromJson(responseSchema, body);
    expect(proto.toWireJson(responseSchema, res)).toEqual(body);
    expect(fromBinary(responseSchema, toBinary(responseSchema, res))).toEqual(res);
    for (const o of res.parents) {
      expect(o.parentChannelUuid).not.toBe("");
      expect(o.sortedCount).toBeLessThanOrEqual(o.childChannelUuids.length);
    }
  });

  it.each(vectors.requests)("$id", ({ body, expected_revision, children }) => {
    expect(proto.toWireJson(requestSchema, fromJson(requestSchema, body))).toEqual(body);
    expect(readRequest(body)).toEqual({ expectedRevision: BigInt(expected_revision), childChannelUuids: children });
  });

  it.each(vectors.invalid_requests)("refuses $id", ({ body }) => {
    expect(refusal(() => readRequest(body)).status).toBe(400);
  });

  it("has nothing that names a user or says that a channel was left out", () => {
    const fields = (schema: { fields: { number: number; name: string }[] }) =>
      schema.fields.map((f) => [f.number, f.name]);
    expect(fields(responseSchema)).toEqual([[1, "parents"]]);
    expect(fields(orderSchema)).toEqual([
      [1, "parent_channel_uuid"],
      [2, "child_channel_uuids"],
      [3, "sorted_count"],
      [4, "revision"],
    ]);
    expect(fields(requestSchema)).toEqual([
      [1, "expected_revision"],
      [2, "child_channel_uuids"],
    ]);
    expect(vectors.cache_control).toBe("private, no-store");
  });
});

describe("sidebar order refusals tell nothing", () => {
  /** The text of the refusal, after checking that it changed nothing. */
  function refuse(caller: string, parent: string, children: string[], status: number, why: string) {
    const server = new Server();
    const before = server.get(caller);
    const body = proto.toWireJson(
      requestSchema,
      create(requestSchema, { expectedRevision: 0n, childChannelUuids: children }),
    );
    const refused = refusal(() => server.put(caller, parent, body));
    expect(refused.status, why).toBe(status);
    expect(server.get(caller), why).toEqual(before);
    return refused.message;
  }

  it("about a parent", () => {
    const { status, caller, parents } = vectors.refused_parents;
    expect(new Set(parents.map((p) => refuse(caller, p.parent, [], status, p.why))).size).toBe(1);
  });

  it("about a child", () => {
    const { status, caller, parent, children } = vectors.refused_children;
    expect(new Set(children.map((c) => refuse(caller, parent, [c.child], status, c.why))).size).toBe(1);
  });
});

describe("sidebar order scenarios", () => {
  it.each(vectors.scenarios)("$id", ({ steps }) => {
    const server = new Server();
    for (const { change, caller, put, status, order, parents } of steps) {
      server.apply(change);
      if (!put) {
        expect(proto.toWireJson(responseSchema, server.get(caller))).toEqual({ parents });
      } else if (status === 200) {
        expect(proto.toWireJson(orderSchema, server.put(caller, put.parent, put.body))).toEqual(order);
      } else {
        expect(refusal(() => server.put(caller, put.parent, put.body)).status).toBe(status);
      }
    }
  });
});
