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

const load = (file: string) =>
  (
    JSON.parse(
      readFileSync(new URL(`../../contract-tests/${file}`, import.meta.url), "utf8"),
    ) as { vectors: { id: string; steps: Step[] }[] }
  ).vectors;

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

const checkSteps = ({ steps }: { steps: Step[] }) => {
  for (const s of steps) {
    if (s.request_type && !s.unknown_enum_value) check(s.request_type, s.request!);
    if (s.message_type) check(s.message_type, s.message!);
    if (s.expect?.response_type) check(s.expect.response_type, s.expect.response!);
  }
};

describe("delegated hold vectors", () => {
  it.each(load("delegated_holds.json"))("$id", checkSteps);
});

describe("ceremony vectors", () => {
  it.each(load("ceremonies.json"))("$id", checkSteps);
});

describe("ceremony origin vectors", () => {
  it.each(load("ceremony_origins.json"))("$id", checkSteps);
});

describe("certificate renewal vectors", () => {
  it.each(load("certificate_renewals.json"))("$id", checkSteps);
});

describe("project provisioning vectors", () => {
  it.each(load("project_provisioning.json"))("$id", checkSteps);

  it("reads a policy or audience it doesn't get as unspecified, which is never permission", () => {
    expect(proto.MergePolicy.UNSPECIFIED).toBe(0);
    expect(proto.ChannelAudienceMode.UNSPECIFIED).toBe(0);
    expect(proto.fromWireJson(proto.RepoSchema, { name: "orbit" }).mergePolicy).toBe(
      proto.MergePolicy.UNSPECIFIED,
    );
  });
});
