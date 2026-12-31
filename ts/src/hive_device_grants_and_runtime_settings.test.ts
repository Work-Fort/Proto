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

type Env = Record<string, string>;
interface EnvError {
  reason: string;
  name: string;
}
interface EnvAudit {
  action: string;
  runtime: string;
  names: string[];
}
interface Start<T> {
  do: "start";
  setting: T;
  ok: boolean;
  imported: boolean;
  error?: EnvError;
}
type EnvStep =
  | Start<Record<string, Env> | null>
  | { do: "put"; runtime: string; body: JsonValue; status: number; answer?: JsonValue; error?: EnvError; audit?: EnvAudit }
  | { do: "delete"; runtime: string; status: number; audit?: EnvAudit }
  | { do: "list"; body: JsonValue };
type KeeperStep =
  | Start<{ default_keeper?: string; default_login_keeper?: string }>
  | { do: "put"; body: JsonValue; status: number; answer?: JsonValue }
  | { do: "get"; body: JsonValue };

const vectors = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/hive_device_grants_and_runtime_settings.json", import.meta.url),
    "utf8",
  ),
) as {
  device_grants: {
    lists: { id: string; stored: JsonValue[]; body: JsonValue }[];
    callers: { id: string; auth_method: string; subject: string; status: number }[];
  };
  runtime_env: {
    names: { name: string; result: string }[];
    lookups: { id: string; stored: JsonValue[]; runtime: string; env: Env | null }[];
    sequences: { id: string; steps: EnvStep[] }[];
  };
  keepers: { sequences: { id: string; steps: KeeperStep[] }[] };
  access: { id: string; route: string; grants: { capability: string; scope: string }[]; status: number }[];
};

/** Reads a body strictly and checks what is written after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Order of ASCII strings by byte. */
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

describe("device grants list", () => {
  it.each(vectors.device_grants.lists)("$id", ({ stored, body }) => {
    const devices = stored
      .map((d) => check(proto.DeviceGrantsSchema, d))
      .filter((d) => d.grants.length > 0)
      .sort((a, b) => compare(a.kind, b.kind) || compare(a.serial, b.serial));
    const want = check(proto.ListDeviceGrantsResponseSchema, body);
    const got = create(proto.ListDeviceGrantsResponseSchema, { devices });
    expect(equals(proto.ListDeviceGrantsResponseSchema, got, want)).toBe(true);
  });

  it.each(vectors.device_grants.callers)("caller $id", ({ auth_method, subject, status }) => {
    expect(status).toBe(auth_method === "oidc" && subject !== "" ? 200 : 403);
  });
});

const SECRET_PARTS = [
  "SECRET",
  "PASSWORD",
  "PASSWD",
  "PASSPHRASE",
  "CREDENTIAL",
  "APIKEY",
  "ACCESSKEY",
  "PRIVATEKEY",
];

/** The name rules of runtime_env.proto. */
function checkEnvName(name: string): string {
  if (!/^[A-Za-z_][A-Za-z0-9_]{0,127}$/.test(name)) return "invalid";
  const upper = name.toUpperCase();
  if (upper === "ADJUTANT_AGENT_NAME") return "reserved";
  const joined = upper.replaceAll("_", "");
  const words = upper.split("_").filter((w) => w !== "");
  const secret =
    SECRET_PARTS.some((p) => joined.includes(p)) ||
    words.some((w) => w === "PAT" || w.endsWith("TOKEN")) ||
    (words.length > 1 && words.at(-1) === "KEY");
  return secret ? "secret" : "ok";
}

class Refused extends Error {
  constructor(readonly refusal: EnvError) {
    super(refusal.reason);
  }
}

function normalizeRuntime(name: string): string {
  const runtime = name.trim().toLowerCase();
  if (runtime === "" || runtime.includes("/")) throw new Refused({ reason: "runtime", name: "" });
  return runtime;
}

function checkEnv(env: Env): void {
  for (const name of Object.keys(env).sort(compare)) {
    const reason = checkEnvName(name);
    if (reason !== "ok") throw new Refused({ reason, name: reason === "invalid" ? "" : name });
  }
}

const ALIASES: Record<string, string> = {
  "adjutant-openai": "adjutant-native",
  "adjutant-native": "adjutant-openai",
  openai: "native",
  native: "openai",
};

/** A reference for the rules of runtime_env.proto. */
class EnvServer {
  entries = new Map<string, Env>();
  /** The import is over. */
  private imported = false;

  start(setting: Record<string, Env> | null): boolean {
    if (this.imported || !setting || Object.keys(setting).length === 0) return false;
    const entries = new Map<string, Env>();
    for (const [name, env] of Object.entries(setting)) {
      const runtime = normalizeRuntime(name);
      if (entries.has(runtime)) throw new Refused({ reason: "runtime", name: "" });
      checkEnv(env);
      entries.set(runtime, env);
    }
    this.entries = entries;
    return (this.imported = true);
  }

  put(name: string, body: JsonValue): { answer: proto.RuntimeEnv; audit: EnvAudit } {
    const runtime = normalizeRuntime(name);
    let env: Env;
    try {
      // Strict, unlike fromWireJson: an unknown field is refused.
      env = fromJson(proto.PutRuntimeEnvRequestSchema, body).env;
    } catch {
      throw new Refused({ reason: "body", name: "" });
    }
    checkEnv(env);
    this.entries.set(runtime, env);
    this.imported = true;
    return {
      answer: create(proto.RuntimeEnvSchema, { runtime, env }),
      audit: { action: "put", runtime, names: Object.keys(env).sort(compare) },
    };
  }

  delete(name: string): EnvAudit | undefined {
    const runtime = normalizeRuntime(name);
    if (!this.entries.delete(runtime)) return undefined;
    this.imported = true;
    return { action: "delete", runtime, names: [] };
  }

  list(): proto.ListRuntimeEnvResponse {
    const runtimes = [...this.entries]
      .sort(([a], [b]) => compare(a, b))
      .map(([runtime, env]) => ({ runtime, env }));
    return create(proto.ListRuntimeEnvResponseSchema, { runtimes });
  }

  lookup(name: string): Env | null {
    const runtime = normalizeRuntime(name);
    return this.entries.get(runtime) ?? this.entries.get(ALIASES[runtime] ?? "") ?? null;
  }
}

function runEnvStep(server: EnvServer, step: EnvStep): void {
  let audit: EnvAudit | undefined;
  let refusal: EnvError | undefined;
  try {
    switch (step.do) {
      case "start":
        expect(server.start(step.setting)).toBe(step.imported);
        expect(step.ok).toBe(true);
        break;
      case "put": {
        const done = server.put(step.runtime, step.body);
        expect(step.status).toBe(200);
        audit = done.audit;
        check(proto.RuntimeEnvSchema, step.answer!);
        expect(proto.toWireJson(proto.RuntimeEnvSchema, done.answer)).toEqual(step.answer);
        break;
      }
      case "delete":
        audit = server.delete(step.runtime);
        expect(step.status).toBe(audit ? 204 : 404);
        break;
      case "list":
        check(proto.ListRuntimeEnvResponseSchema, step.body);
        expect(proto.toWireJson(proto.ListRuntimeEnvResponseSchema, server.list())).toEqual(step.body);
        break;
    }
  } catch (err) {
    if (!(err instanceof Refused)) throw err;
    refusal = err.refusal;
    if (step.do === "start") expect(step.ok).toBe(false);
    if (step.do === "put") expect(step.status).toBe(422);
  }
  const want = step as { error?: EnvError; audit?: EnvAudit };
  expect(refusal).toEqual(want.error);
  expect(audit).toEqual(want.audit);
  // Every value in these vectors contains "example-value".
  expect(JSON.stringify([want.error, want.audit])).not.toContain("example-value");
}

describe("runtime environment", () => {
  it.each(vectors.runtime_env.names)("name $name is $result", ({ name, result }) => {
    expect(checkEnvName(name)).toBe(result);
  });

  it.each(vectors.runtime_env.lookups)("lookup $id", ({ stored, runtime, env }) => {
    const server = new EnvServer();
    for (const body of stored) {
      const entry = check(proto.RuntimeEnvSchema, body);
      server.entries.set(entry.runtime, entry.env);
    }
    expect(server.lookup(runtime)).toEqual(env);
  });

  it.each(vectors.runtime_env.sequences)("sequence $id", ({ steps }) => {
    const server = new EnvServer();
    for (const step of steps) runEnvStep(server, step);
  });
});

/** A reference for the rules of keeper_settings.proto. */
class KeeperServer {
  stored = create(proto.KeeperSettingsSchema);
  /** The import is over. */
  private imported = false;

  private static check(...names: (string | undefined)[]): void {
    for (const name of names) {
      if (name && !/^[\x21-\x7e]{1,256}$/.test(name)) throw new Refused({ reason: "keeper", name: "" });
    }
  }

  start(setting: { default_keeper?: string; default_login_keeper?: string }): boolean {
    const defaultKeeper = (setting.default_keeper ?? "").trim();
    const defaultLoginKeeper = (setting.default_login_keeper ?? "").trim();
    if (this.imported || (!defaultKeeper && !defaultLoginKeeper)) return false;
    KeeperServer.check(defaultKeeper, defaultLoginKeeper);
    this.stored = create(proto.KeeperSettingsSchema, { defaultKeeper, defaultLoginKeeper });
    return (this.imported = true);
  }

  put(body: JsonValue): void {
    let req: proto.PutKeeperSettingsRequest;
    try {
      req = fromJson(proto.PutKeeperSettingsRequestSchema, body);
    } catch {
      throw new Refused({ reason: "body", name: "" });
    }
    KeeperServer.check(req.defaultKeeper, req.defaultLoginKeeper);
    if (req.defaultKeeper === undefined && req.defaultLoginKeeper === undefined) return;
    this.stored.defaultKeeper = req.defaultKeeper ?? this.stored.defaultKeeper;
    this.stored.defaultLoginKeeper = req.defaultLoginKeeper ?? this.stored.defaultLoginKeeper;
    this.imported = true;
  }
}

/** Runs f and tells whether it was refused. */
function refused(f: () => void): boolean {
  try {
    f();
    return false;
  } catch (err) {
    if (err instanceof Refused) return true;
    throw err;
  }
}

describe("default keepers", () => {
  it.each(vectors.keepers.sequences)("sequence $id", ({ steps }) => {
    const server = new KeeperServer();
    const expectStored = (body: JsonValue) => {
      check(proto.KeeperSettingsSchema, body);
      expect(proto.toWireJson(proto.KeeperSettingsSchema, server.stored)).toEqual(body);
    };
    for (const step of steps) {
      switch (step.do) {
        case "start": {
          let imported = false;
          expect(refused(() => (imported = server.start(step.setting)))).toBe(!step.ok);
          expect(imported).toBe(step.imported);
          break;
        }
        case "put":
          expect(refused(() => server.put(step.body))).toBe(step.status === 422);
          if (step.status === 200) expectStored(step.answer!);
          break;
        case "get":
          expectStored(step.body);
          break;
      }
    }
  });

  it("writes an empty keeper, which clears it", () => {
    const body: JsonObject = { default_keeper: "" };
    expect(check(proto.PutKeeperSettingsRequestSchema, body).defaultLoginKeeper).toBeUndefined();
  });
});

describe("access", () => {
  // Any one of these is enough.
  const need: Record<string, string[]> = {
    "/v1/runtime-env": ["agent:manage"],
    "/v1/settings/keepers": ["policy:manage", "policy:admin"],
  };
  it.each(vectors.access)("$id", ({ route, grants, status }) => {
    expect(need[route]).toBeDefined();
    const allowed = grants.some((g) => need[route]!.includes(g.capability) && g.scope === "global");
    expect(status).toBe(allowed ? 200 : 403);
  });
});
