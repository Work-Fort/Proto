import {
  create,
  equals,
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

interface Create {
  id: string;
  path: string;
  body: JsonObject;
  written?: JsonObject;
  status: number;
  answer?: JsonObject;
}
interface Replay {
  id: string;
  first: JsonObject;
  again: JsonObject;
  status: number;
  answer?: JsonObject;
}
interface Mint {
  id: string;
  body: JsonObject;
  written?: JsonObject;
  vm_remaining_sec: number | null;
  status: number;
  lifetime_sec?: number;
}
interface Route {
  id: string;
  method: string;
  path: string;
  request_type?: string;
  request?: JsonObject;
  status: number;
  answer_type?: string;
  answer?: JsonObject;
}
interface Step {
  mint?: string;
  revoke?: string;
  revoke_all?: boolean;
  event?: string;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_exec_tokens.json", import.meta.url), "utf8"),
) as {
  default_ttl_sec: number;
  creates: Create[];
  replays: Replay[];
  mints: Mint[];
  routes: Route[];
  authority: { id: string; rights: string[]; mint: boolean; revoke: boolean }[];
  scope: { method: string; path: string; allowed: boolean }[];
  sequences: { id: string; steps: Step[]; active: string[] }[];
  absent_fields: { id: string; type: string; body: JsonObject }[];
};

const KEYED = "/v1/keyed/vms";

/** Reads a body, checks what is written after a binary trip, returns it. */
function read<Desc extends DescMessage>(schema: Desc, body: JsonValue, written = body): MessageShape<Desc> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toStrictEqual(written);
  return msg;
}

/** The answer to a create by a caller that may mint. */
function createStatus(path: string, { execToken, execTokenTtlSec: ttl }: proto.CreateVmRequest) {
  if (path !== KEYED && (execToken || ttl !== undefined)) return 400;
  return ttl !== undefined && (!execToken || ttl <= 0) ? 400 : 201;
}

/** Status and lifetime of a new token. */
function mint({ ttlSec }: proto.CreateExecTokenRequest, remaining: number | null) {
  if (ttlSec === undefined) return { status: 201, lifetime: remaining ?? vectors.default_ttl_sec };
  if (ttlSec <= 0) return { status: 400, lifetime: undefined };
  return { status: 201, lifetime: Math.min(ttlSec, remaining ?? Infinity) };
}

function activeAfter(steps: Step[]) {
  let active: string[] = [];
  for (const step of steps) {
    if (step.mint) active.push(step.mint);
    else if (step.revoke) active = active.filter((id) => id !== step.revoke);
    else if (step.revoke_all || ["stop", "delete", "owner_changed"].includes(step.event ?? "")) active = [];
    else expect(["start", "daemon_restart"]).toContain(step.event);
  }
  return active;
}

describe("exec token vectors", () => {
  it.each(vectors.creates)("create $id", ({ path, body, written, status, answer }) => {
    const req = read(proto.CreateVmRequestSchema, body, written);
    expect(createStatus(path, req)).toBe(status);
    expect(answer !== undefined).toBe(status === 201);
    if (!answer) return;
    if (path !== KEYED) {
      read(proto.VmSchema, answer);
      return;
    }
    const { vm, execToken } = read(proto.CreateVmResponseSchema, answer);
    expect(execToken !== undefined).toBe(req.execToken);
    if (execToken) {
      expect(execToken.vmId).toBe(vm?.id);
      for (const value of [execToken.id, execToken.token, execToken.expiresAt]) expect(value).not.toBe("");
    }
  });

  it.each(vectors.replays)("replay $id", ({ first, again, status, answer }) => {
    const schema = proto.CreateVmRequestSchema;
    const same = equals(schema, read(schema, first), read(schema, again));
    expect(status).toBe(same ? 201 : 409);
    expect(answer !== undefined).toBe(same);
    if (!answer) return;
    expect(read(proto.CreateVmResponseSchema, answer).execToken).toBeUndefined();
    const original = vectors.creates.find((c) => c.path === KEYED && c.answer && c.body.exec_token === first.exec_token);
    const { exec_token: _, ...rest } = original!.answer!;
    expect(answer).toStrictEqual(rest);
  });

  it.each(vectors.mints)("mint $id", ({ body, written, vm_remaining_sec, status, lifetime_sec }) => {
    const req = read(proto.CreateExecTokenRequestSchema, body, written);
    expect(mint(req, vm_remaining_sec)).toEqual({ status, lifetime: lifetime_sec });
  });

  it("keeps a TTL of 0 distinct from an absent one", () => {
    const schema = proto.CreateExecTokenRequestSchema;
    expect(proto.toWireJson(schema, create(schema, {}))).toStrictEqual({});
    expect(proto.toWireJson(schema, create(schema, { ttlSec: 0 }))).toStrictEqual({ ttl_sec: 0 });
    expect(
      proto.toWireJson(proto.CreateVmRequestSchema, create(proto.CreateVmRequestSchema, { execTokenTtlSec: 0 })),
    ).toStrictEqual({ exec_token_ttl_sec: 0 });
  });

  it.each(vectors.routes)("route $id", (route) => {
    if (route.method === "POST") {
      expect(route.path).toMatch(/^\/v1\/vms\/[^/]+\/exec-tokens$/);
      expect(route.status).toBe(201);
      expect(route.request_type).toBe(proto.CreateExecTokenRequestSchema.typeName);
      expect(route.answer_type).toBe(proto.ExecTokenGrantSchema.typeName);
      read(proto.CreateExecTokenRequestSchema, route.request!);
      read(proto.ExecTokenGrantSchema, route.answer!);
      return;
    }
    expect(route.method).toBe("DELETE");
    expect(route.path).toMatch(/^\/v1\/vms\/[^/]+\/exec-tokens(\/[^/]+)?$/);
    expect(route.status).toBe(204);
    expect(route.request ?? route.answer).toBeUndefined();
  });

  it.each(vectors.authority)("authority $id", ({ rights, mint: mayMint, revoke }) => {
    const launch = rights.includes("vm:launch");
    expect(mayMint).toBe(launch && rights.includes("vm:exec"));
    expect(revoke).toBe(launch);
  });

  it("allows only the three exec routes of the VM", () => {
    const allowed = vectors.scope.filter((s) => s.allowed).map((s) => `${s.method} ${s.path}`);
    expect(allowed.sort()).toEqual([
      "GET /v1/vms/vm-1/exec/stream",
      "POST /v1/vms/vm-1/exec",
      "POST /v1/vms/vm-1/exec/stream",
    ]);
  });

  it.each(vectors.sequences)("sequence $id", ({ steps, active }) => {
    expect(activeAfter(steps)).toEqual(active);
  });

  it.each(vectors.absent_fields)("no such field: $id", ({ type, body }) => {
    expect(type).toBe(proto.VmSchema.typeName);
    expect(() => fromJson(proto.VmSchema, body)).toThrow();
  });
});
