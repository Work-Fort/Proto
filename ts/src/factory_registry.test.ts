import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { file_workfort_factory_v1_registry as registry } from "./gen/workfort/factory/v1/registry_pb.js";
import * as proto from "./index.js";

interface Vector {
  id: string;
  type: string;
  body: JsonValue;
}

interface Call {
  grants: string[];
  status: number;
  type: string;
  body: JsonValue;
}

interface Change {
  id: string;
  arrives: string;
  route: string;
  needs: string[];
  outcomes: { status: number; error?: string }[];
  kept: string[];
}

const { messages, requests, errors, discovery, gc_barrier } = JSON.parse(
  readFileSync(new URL("../../contract-tests/factory_registry.json", import.meta.url), "utf8"),
) as {
  messages: Vector[];
  requests: Vector[];
  errors: { status: number; body: JsonValue }[];
  discovery: { repositories: JsonValue[]; sequences: { id: string; calls: Call[] }[] };
  gc_barrier: { changes: Change[] };
};

const schema = (type: string) => registry.messages.find((m) => m.typeName === type)!;

function check(desc: DescMessage, body: JsonValue) {
  const copy = fromBinary(desc, toBinary(desc, fromJson(desc, body)));
  expect(proto.toWireJson(desc, copy)).toEqual(body);
}

const message = (id: string) => messages.find((v) => v.id === id)!.body;

describe("factory registry vectors", () => {
  it.each(messages)("message $id", ({ type, body }) => check(schema(type), body));
  it.each(requests)("request $id", ({ type, body }) => check(schema(type), body));
  it.each(errors)("error $body.code", ({ body }) => check(proto.FactoryErrorSchema, body));

  it.each(discovery.sequences)("discovery $id shows only what is granted", ({ calls }) => {
    const repositories = discovery.repositories.map((r) => fromJson(proto.ImageRepositorySchema, r));
    for (const { grants, type, body } of calls) {
      check(schema(type), body);
      const readable = (r: proto.ImageRepository) =>
        grants.includes(`namespace:${r.namespaceId}`) || grants.includes(`repository:${r.imageRepoId}`);
      if (type === proto.ListImageRepositoriesResponseSchema.typeName) {
        expect(fromJson(proto.ListImageRepositoriesResponseSchema, body).repositories.every(readable)).toBe(true);
      }
      if (type === proto.ListNamespacesResponseSchema.typeName) {
        for (const ns of fromJson(proto.ListNamespacesResponseSchema, body).namespaces) {
          if (grants.includes(`namespace:${ns.namespaceId}`)) continue;
          expect(ns.projectId).toBeUndefined();
          expect(ns.createdAt).toBeUndefined();
          expect(repositories.some((r) => r.namespaceId === ns.namespaceId && readable(r))).toBe(true);
        }
      }
    }
  });

  it.each([
    ["repositories-inaccessible", "repositories-missing-namespace"],
    ["repository-inaccessible", "repository-missing"],
  ])("answers %s like %s", (hidden, missing) => {
    const calls = (id: string) => discovery.sequences.find((s) => s.id === id)!.calls;
    expect(calls(hidden)).toEqual(calls(missing));
    expect(calls(hidden)[0].status).toBe(404);
  });

  it.each(gc_barrier.changes)("gc barrier $id", ({ arrives, route, needs, outcomes, kept }) => {
    const answers = [...outcomes];
    if (arrives !== "before_mark") {
      const refused = route.includes(" /api/v1/")
        ? { status: 409, error: "FACTORY_ERROR_CODE_GC_IN_PROGRESS" }
        : { status: 503 };
      expect(answers.shift()).toEqual(refused);
    }
    expect(answers).toHaveLength(1);
    expect([200, 201].includes(answers[0].status)).toBe(needs.every((n) => kept.includes(n)));
  });

  it("keeps a missing project_id apart from an empty one", () => {
    expect(fromJson(proto.NamespaceSchema, message("namespace-explicit-grants")).projectId).toBeUndefined();
    const empty = requests.find((v) => v.id === "namespace-empty-project")!.body;
    expect(fromJson(proto.CreateNamespaceRequestSchema, empty).projectId).toBe("");
  });

  it("keeps large revisions exact", () => {
    const pin = fromJson(proto.ImagePinSchema, message("revision-above-2-53"));
    expect(pin.revision).toBe(9007199254740993n);
  });

  it("reads an unknown GC mode as no mode", () => {
    const { mode } = proto.fromWireJson(proto.RunGCRequestSchema, { mode: "GC_MODE_FROM_THE_FUTURE" });
    expect(mode).toBe(proto.GCMode.GC_MODE_UNSPECIFIED);
  });

  it("exports both ListImagesResponse types", () => {
    expect(proto.ListImagesResponseSchema.typeName).toBe("workfort.nexus.v1.ListImagesResponse");
    expect(proto.FactoryListImagesResponseSchema.typeName).toBe("workfort.factory.v1.ListImagesResponse");
  });
});
