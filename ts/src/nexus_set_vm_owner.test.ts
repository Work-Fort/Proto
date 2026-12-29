import { create, fromBinary, fromJson, toBinary, type JsonObject, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Request {
  id: string;
  current_owner: string;
  state: string;
  status: number;
  body: JsonValue;
  written?: JsonValue;
}
interface Transfer {
  id: string;
  before: JsonObject;
  request: JsonObject;
  after: JsonObject;
}

const { requests, transfers } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_set_vm_owner.json", import.meta.url), "utf8"),
) as { requests: Request[]; transfers: Transfer[] };

const schema = proto.SetVmOwnerRequestSchema;

/** Reads a request, checks what is written after a binary trip, returns it. */
function request(body: JsonValue, written: JsonValue) {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg;
}

/** The answer to an operator's request when quota and attachments are in order. */
function status({ owner, expectedOwner }: proto.SetVmOwnerRequest, currentOwner: string, state: string) {
  if (expectedOwner === undefined || owner === "" || owner === "*" || owner.startsWith("group:")) return 400;
  return expectedOwner === currentOwner && state === "stopped" ? 200 : 409;
}

describe("set VM owner vectors", () => {
  it.each(requests)("request $id", ({ body, written, current_owner, state, status: want }) => {
    expect(status(request(body, written ?? body), current_owner, state)).toBe(want);
  });

  it("keeps an empty expected_owner distinct from an absent one", () => {
    const owner = "agent:lead-a";
    expect(proto.toWireJson(schema, create(schema, { owner, expectedOwner: "" }))).toStrictEqual({
      owner,
      expected_owner: "",
    });
    expect(proto.toWireJson(schema, create(schema, { owner }))).toStrictEqual({ owner });
  });

  it.each(transfers)("changes only the owner: $id", ({ before, request: body, after }) => {
    const vm = fromBinary(proto.VmSchema, toBinary(proto.VmSchema, fromJson(proto.VmSchema, after)));
    expect(proto.toWireJson(proto.VmSchema, vm)).toEqual(after);
    const old = fromJson(proto.VmSchema, before);
    const req = request(body, body);
    expect(status(req, old.owner, old.state)).toBe(200);
    expect(vm).toEqual({ ...old, owner: req.owner });
  });
});
