import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { file_workfort_starport_v1_starport as starport } from "./gen/workfort/starport/v1/starport_pb.js";
import { file_workfort_starport_v1_upstream_tls as upstreamTls } from "./gen/workfort/starport/v1/upstream_tls_pb.js";
import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

interface Refusal {
  id: string;
  base: string;
  path: (string | number)[];
  value?: JsonValue;
}

const { messages, requests, refusals, refused_bodies, errors, ingress_readbacks, ingress_switches, migrations, upstream_tls } = JSON.parse(
  readFileSync(new URL("../../contract-tests/starport_app.json", import.meta.url), "utf8"),
) as {
  messages: Vector[];
  upstream_tls: Vector[];
  requests: Vector[];
  refusals: Refusal[];
  refused_bodies: Refusal[];
  errors: { status?: number; body: JsonValue }[];
  ingress_readbacks: { id: string; intent: JsonValue; endpoint?: { revision: string }; binding: JsonValue; error?: string }[];
  ingress_switches: { id: string; calls: string[]; state: string; error?: string; after: { serves: string } }[];
  migrations: { id: string; kind: string; approval: string; rollout: JsonValue; recorded?: { migration: JsonValue }; action: string }[];
};

const schema = (type: string) => [...starport.messages, ...upstreamTls.messages].find((m) => m.typeName === type)!;
const message = (id: string) => messages.find((v) => v.id === id)!.body;

function check(desc: DescMessage, body: JsonValue) {
  const copy = fromBinary(desc, toBinary(desc, fromJson(desc, body)));
  expect(proto.toWireJson(desc, copy)).toEqual(body);
}

/** The base request with one member set, or removed if there is no value. */
function patched({ base, path, value }: Refusal) {
  const request = requests.find((v) => v.id === base)!;
  const body = structuredClone(request.body);
  const parent = path.slice(0, -1).reduce((node, key) => (node as Record<string | number, JsonValue>)[key], body);
  const key = path.at(-1) as string;
  if (value === undefined) delete (parent as JsonObject)[key];
  else (parent as JsonObject)[key] = value;
  expect(body).not.toEqual(request.body);
  return { desc: schema(request.type), body };
}

describe("starport app vectors", () => {
  it.each(messages)("message $id", ({ type, body }) => check(schema(type), body));
  it.each(requests)("request $id", ({ type, body }) => check(schema(type), body));
  it.each(upstream_tls)("upstream TLS $id", ({ type, body }) => check(schema(type), body));
  it.each(errors)("error $body.code", ({ body }) => check(proto.StarportErrorSchema, body));

  it.each(refusals)("refusal $id can be read", (refusal) => {
    const { desc, body } = patched(refusal);
    check(desc, body);
  });

  it.each(refused_bodies)("refused body $id", (refusal) => {
    const { desc, body } = patched(refusal);
    if (typeof refusal.value === "number") {
      // A strict reader keeps unknown enum numbers: the server has to check them.
      expect(proto.toWireJson(desc, fromJson(desc, body))).toEqual(body);
    } else {
      expect(() => fromJson(desc, body)).toThrow();
    }
  });

  it.each(ingress_readbacks)("ingress $id", ({ intent, endpoint, binding, error }) => {
    check(proto.IngressIntentSchema, intent);
    check(proto.IngressBindingSchema, binding);
    const { state, revisionId, pylonEndpointRevision } = fromJson(proto.IngressBindingSchema, binding);
    expect(pylonEndpointRevision).toBe(BigInt(endpoint?.revision ?? 0));
    expect(state === proto.IngressBindingState.BOUND).toBe(error === undefined);
    expect(revisionId !== "").toBe(error === undefined);
  });

  it.each(ingress_switches)("switch $id", ({ calls, state, error, after }) => {
    const { state: read } = fromJson(proto.IngressBindingSchema, { state });
    expect(read === proto.IngressBindingState.BOUND).toBe(error === undefined);
    if (read === proto.IngressBindingState.BOUND) {
      expect(calls.filter((c) => c.startsWith("PATCH")).at(-1)).toContain(` to ${after.serves} `);
    } else {
      // Never pointed back to the old revision through a route that doesn't fit.
      expect(calls.filter((c) => c.includes(" to spr_2 "))).toEqual([]);
    }
  });

  it.each(migrations)("migration $id", ({ kind, approval, rollout, recorded, action }) => {
    check(proto.MigrationBindingSchema, rollout);
    if (recorded) check(proto.MigrationBindingSchema, recorded.migration);
    const known = JSON.stringify(recorded?.migration) === JSON.stringify(rollout);
    expect(action === "run").toBe(kind === "OPERATION_KIND_ROLLOUT" && approval === "approved" && !known);
  });

  it("keeps the database after an uninstall", () => {
    const before = fromJson(proto.InstallationSchema, message("installation")).managedDatabase!;
    const {
      managedDatabase: after,
      uninstallRequested,
      lifecycleState,
    } = fromJson(proto.InstallationSchema, message("installation-uninstalled"));
    expect(uninstallRequested).toBe(true);
    expect(lifecycleState).toBe(proto.InstallationLifecycleState.UNINSTALLED);
    expect([after!.databaseId, after!.driveRef]).toEqual([before.databaseId, before.driveRef]);
    expect(after!.retentionPolicy).toBe(proto.DatabaseRetentionPolicy.RETAIN);
  });

  it("keeps exit code 0 apart from an unknown one", () => {
    expect(fromJson(proto.OneShotJobRunSchema, message("job-run-migration")).exitCode).toBe(0);
    expect(fromJson(proto.OneShotJobRunSchema, message("job-run-unknown")).exitCode).toBeUndefined();
  });

  it("keeps large generations exact", () => {
    expect(fromJson(proto.OperationSchema, message("operation-large-generation")).generation).toBe(9007199254740993n);
  });
});
