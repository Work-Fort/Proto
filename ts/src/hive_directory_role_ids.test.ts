import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

const { directories, explicit_empty } = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_directory_role_ids.json", import.meta.url), "utf8"),
) as {
  directories: (Vector & { role_ids: Record<string, string[]> })[];
  explicit_empty: (Vector & { written: JsonValue })[];
};

/** Reads a directory, checks what is written after a binary trip, returns its members. */
function members(body: JsonValue, written: JsonValue) {
  const schema = proto.TeamDirectorySchema;
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg.teams.flatMap((team) => team.members);
}

describe("directory role ID vectors", () => {
  it.each(directories)("directory $id", ({ body, role_ids }) => {
    for (const member of members(body, body)) {
      expect(member.roleIds).toEqual(role_ids[member.principal]);
    }
  });

  it.each(explicit_empty)("omits empty: $id", ({ body, written }) => {
    expect(members(body, written).map((member) => member.roleIds)).toEqual([[]]);
  });
});
