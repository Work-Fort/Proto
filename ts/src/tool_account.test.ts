import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ListToolBindingsResponseSchema,
  ToolAccountSchema,
  ToolGrantSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [ToolAccountSchema, "create_tool_account_request.json"],
  [ToolAccountSchema, "tool_account.json"],
  [ToolGrantSchema, "tool_grant.json"],
  [ListToolBindingsResponseSchema, "list_tool_bindings_response.json"],
  [ListToolBindingsResponseSchema, "list_tool_bindings_response_empty.json"],
];

describe("tool accounts", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });
});
