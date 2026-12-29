import { fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const { ACTIVE, DISABLED, UNSPECIFIED } = proto.AgentAccessState;
const states: Record<string, proto.AgentAccessState> = {
  AGENT_ACCESS_STATE_UNSPECIFIED: UNSPECIFIED,
  AGENT_ACCESS_STATE_ACTIVE: ACTIVE,
  AGENT_ACCESS_STATE_DISABLED: DISABLED,
};

interface Vector {
  id: string;
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_directory_access_state.json", import.meta.url), "utf8"),
) as {
  directories: (Vector & { states: Record<string, string>; allowed: string[] })[];
  unknown_directories: Vector[];
  records: (Vector & { access_state: string })[];
  requests: (Vector & { valid: boolean; access_state: string })[];
  transitions: ({ id: string } & Record<
    "before" | "record_before" | "request" | "response" | "after" | "record_after",
    JsonValue
  >)[];
};

/** Reads a body that must not change on the wire, also after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

function state(directory: proto.PrincipalDirectory, principal: string) {
  return directory.principals.find((p) => p.principal === principal)?.agentAccessState ?? UNSPECIFIED;
}

/** The access check of an agent as agent_api.proto documents it. */
function allowed(directory: proto.PrincipalDirectory, principal: string) {
  return directory.principals.some(
    (p) => p.kind === "agent" && p.principal === principal && p.agentAccessState === ACTIVE,
  );
}

/** The check Hive must make on a request. */
function validWrite(value: proto.AgentAccessState) {
  return value === ACTIVE || value === DISABLED;
}

describe("agent access vectors", () => {
  it("has vectors", () => {
    for (const list of Object.values(vectors)) {
      if (Array.isArray(list)) expect(list.length).toBeGreaterThan(0);
    }
  });

  it.each(vectors.directories)("directory $id", (v) => {
    const directory = check(proto.PrincipalDirectorySchema, v.body);
    for (const [principal, want] of Object.entries(v.states)) {
      expect(state(directory, principal)).toBe(states[want]);
      expect(allowed(directory, principal)).toBe(v.allowed.includes(principal));
    }
    for (const { principal } of directory.principals) expect(v.states).toHaveProperty(principal);
  });

  it.each(vectors.unknown_directories)("directory $id is not active", ({ body }) => {
    const directory = proto.fromWireJson(proto.PrincipalDirectorySchema, body);
    expect(directory.principals).toHaveLength(1);
    expect(allowed(directory, directory.principals[0].principal)).toBe(false);
  });

  it.each(vectors.records)("record $id", ({ body, access_state }) => {
    expect(check(proto.AgentRecordSchema, body).accessState).toBe(states[access_state]);
  });

  it.each(vectors.requests)("request $id", ({ body, valid, access_state }) => {
    const schema = proto.SetAgentAccessRequestSchema;
    expect(validWrite(proto.fromWireJson(schema, body).accessState)).toBe(valid);
    if (valid) expect(check(schema, body).accessState).toBe(states[access_state]);
  });

  it.each(vectors.transitions)("transition $id", (v) => {
    const before = check(proto.PrincipalDirectorySchema, v.before);
    const after = check(proto.PrincipalDirectorySchema, v.after);
    const recordBefore = check(proto.AgentRecordSchema, v.record_before);
    const recordAfter = check(proto.AgentRecordSchema, v.record_after);
    const request = check(proto.SetAgentAccessRequestSchema, v.request);
    const response = check(proto.SetAgentAccessResponseSchema, v.response);

    expect(validWrite(request.accessState)).toBe(true);
    expect(response.accessState).toBe(request.accessState);
    expect(response.reason).toBe(request.reason);
    expect(response.changedBy).not.toBe("");
    expect(response.changedAt).toBeDefined();

    expect(after.etag).not.toBe(before.etag);
    expect(state(before, response.agentId)).toBe(recordBefore.accessState);
    expect(recordBefore.accessState).not.toBe(request.accessState);
    expect(state(after, response.agentId)).toBe(request.accessState);
    expect(recordAfter.accessState).toBe(request.accessState);
    expect(recordAfter.switch).toEqual(recordBefore.switch);
  });
});
