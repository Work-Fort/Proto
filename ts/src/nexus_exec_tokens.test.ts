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
interface Deadline {
  id: string;
  max_duration_sec: number | null;
  started_at_sec: number | null;
  mint_at_sec: number;
  body: JsonObject;
  status: number;
  expires_at_sec?: number;
  first_start_at_sec?: number;
}
interface AuthorityVm {
  creator: string;
  owner: string;
  runs_as: string;
}
interface Caller {
  id: string;
  authenticated: boolean;
  /** The owners whose VMs each right covers. */
  rights: Record<string, string[]>;
}
interface Authority {
  id: string;
  vm?: AuthorityVm;
  caller: Caller;
  mint: boolean;
  revoke_one: boolean;
  revoke_all: boolean;
}
interface Presented {
  id: string;
  method: string;
  path: string;
  authorization?: string;
  other_rights?: boolean;
  status: number;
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
  deadlines: Deadline[];
  authority_vm: AuthorityVm;
  authority: Authority[];
  tokens: Record<string, { vm_id: string; state: string }>;
  presented: Presented[];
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

/** Status and end of a new token on the time line of its VM. */
function mintOnTimeLine({ ttlSec }: proto.CreateExecTokenRequest, d: Deadline) {
  const deadline = d.max_duration_sec === null ? undefined : (d.started_at_sec ?? d.mint_at_sec) + d.max_duration_sec;
  if (deadline !== undefined && deadline <= d.mint_at_sec) return { status: 409, expires: undefined };
  if (ttlSec === undefined) return { status: 201, expires: deadline ?? d.mint_at_sec + vectors.default_ttl_sec };
  return { status: 201, expires: Math.min(d.mint_at_sec + ttlSec, deadline ?? Infinity) };
}

/** Only the creator, never the identity that runs in the VM, with each right on the VM's owner. */
function mayManage(vm: AuthorityVm, caller: Caller, ...rights: string[]) {
  if (!caller.authenticated || caller.id !== vm.creator || caller.id === vm.runs_as) return false;
  return rights.every((right) => caller.rights[right]?.includes(vm.owner) ?? false);
}

/**
 * Status of a call. An exec token decides alone, also one that isn't sent as a
 * Bearer token; only a call without one may use other rights.
 */
function present({ method, path, authorization = "", other_rights }: Omit<Presented, "id" | "status">) {
  const ok = method === "GET" ? 101 : 200;
  // Without a scheme the whole value is the credential.
  const token = authorization.slice(authorization.lastIndexOf(" ") + 1);
  if (!token.startsWith("nxe_")) return other_rights ? ok : 401;
  const known = vectors.tokens[token];
  if (authorization !== `Bearer ${token}` || known?.state !== "active") return 401;
  const vm = `/v1/vms/${known.vm_id}`;
  return [`POST ${vm}/exec`, `POST ${vm}/exec/stream`, `GET ${vm}/exec/stream`].includes(`${method} ${path}`) ? ok : 403;
}

/** Every exit of the VM's process ends the tokens of that run. */
const ENDS = ["stop", "crash", "daemon_restart_run_lost", "delete", "owner_changed"];
const KEEPS = ["start", "auto_restart", "daemon_restart"];

function activeAfter(steps: Step[]) {
  let active: string[] = [];
  for (const step of steps) {
    if (step.mint) active.push(step.mint);
    else if (step.revoke) active = active.filter((id) => id !== step.revoke);
    else if (step.revoke_all || ENDS.includes(step.event ?? "")) active = [];
    else expect(KEEPS).toContain(step.event);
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

  it.each(vectors.deadlines)("deadline $id", (d) => {
    const got = mintOnTimeLine(read(proto.CreateExecTokenRequestSchema, d.body), d);
    expect(got).toEqual({ status: d.status, expires: d.expires_at_sec });
    if (d.first_start_at_sec !== undefined && d.max_duration_sec !== null) {
      expect(d.expires_at_sec).toBeLessThan(d.first_start_at_sec + d.max_duration_sec);
    }
  });

  it.each(vectors.authority)("authority $id", ({ vm = vectors.authority_vm, caller, ...may }) => {
    expect(may.mint).toBe(mayManage(vm, caller, "vm:launch", "vm:exec"));
    expect(may.revoke_one).toBe(mayManage(vm, caller, "vm:launch"));
    expect(may.revoke_all).toBe(may.revoke_one);
  });

  it.each(vectors.presented)("presented $id", ({ status, ...call }) => {
    expect(present(call)).toBe(status);
  });

  it("reserves the prefix nxe_", () => {
    const tokens = Object.keys(vectors.tokens);
    for (const { path, answer } of vectors.creates) {
      const grant = path === KEYED && answer ? read(proto.CreateVmResponseSchema, answer).execToken : undefined;
      if (grant) tokens.push(grant.token);
    }
    for (const { answer } of vectors.routes) if (answer) tokens.push(read(proto.ExecTokenGrantSchema, answer).token);
    for (const token of tokens) expect(token).toMatch(/^nxe_/);
  });

  it("allows only the three exec routes of the VM", () => {
    const allowed = vectors.scope.filter((s) => s.allowed).map((s) => `${s.method} ${s.path}`);
    expect(allowed.sort()).toEqual([
      "GET /v1/vms/vm-1/exec/stream",
      "POST /v1/vms/vm-1/exec",
      "POST /v1/vms/vm-1/exec/stream",
    ]);
    for (const { method, path, allowed: ok } of vectors.scope) {
      const status = present({ method, path, authorization: "Bearer nxe_example-valid", other_rights: true });
      expect(status).toBe(ok ? (method === "GET" ? 101 : 200) : 403);
    }
  });

  it.each(vectors.sequences)("sequence $id", ({ steps, active }) => {
    expect(activeAfter(steps)).toEqual(active);
  });

  it.each(vectors.absent_fields)("no such field: $id", ({ type, body }) => {
    expect(type).toBe(proto.VmSchema.typeName);
    expect(() => fromJson(proto.VmSchema, body)).toThrow();
  });
});
