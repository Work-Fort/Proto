import { createRegistry, fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  kind: "call" | "event" | "message";
  request_type?: string;
  request?: JsonValue;
  unknown_enum_value?: boolean;
  message_type?: string;
  message?: JsonValue;
  expect?: { response_type?: string; response?: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/project_provisioning.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

// Every message this package exports: a type that is missing in index.ts fails.
const registry = createRegistry(
  ...Object.values(proto as Record<string, unknown>).filter(
    (v): v is DescMessage =>
      typeof v === "object" && v !== null && (v as { kind?: string }).kind === "message",
  ),
);

/** Reads a body without ignoring anything and checks that it is written back unchanged. */
const check = (type: string, json: JsonValue) => {
  const schema = registry.getMessage(type);
  if (!schema) throw new Error(`${type} is not exported`);
  expect(proto.toWireJson(schema, fromJson(schema, json, { registry })), type).toEqual(json);
};

describe("project provisioning vectors", () => {
  it.each(vectors)("$id", ({ steps }) => {
    for (const s of steps) {
      if (s.request_type && !s.unknown_enum_value) check(s.request_type, s.request!);
      if (s.message_type) check(s.message_type, s.message!);
      if (s.expect?.response_type) check(s.expect.response_type, s.expect.response!);
    }
  });

  it("reads a policy or audience it doesn't get as unspecified, which is never permission", () => {
    expect(proto.MergePolicy.UNSPECIFIED).toBe(0);
    expect(proto.ChannelAudienceMode.UNSPECIFIED).toBe(0);
    expect(proto.fromWireJson(proto.RepoSchema, { name: "orbit" }).mergePolicy).toBe(
      proto.MergePolicy.UNSPECIFIED,
    );
  });
});
