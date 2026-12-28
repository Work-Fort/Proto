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

const { messages, requests, errors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/factory_registry.json", import.meta.url), "utf8"),
) as { messages: Vector[]; requests: Vector[]; errors: { status: number; body: JsonValue }[] };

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
