import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { ListAutoSwitchAgentsResponseSchema, toWireJson } from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}`, import.meta.url), "utf8");

describe("auto switch agents", () => {
  it("round-trips the JSON samples", () => {
    for (const name of [
      "list_auto_switch_agents_response.json",
      "list_auto_switch_agents_response_empty.json",
    ]) {
      const list = fromJsonString(ListAutoSwitchAgentsResponseSchema, sample(name));
      expect(toWireJson(ListAutoSwitchAgentsResponseSchema, list), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("reads a missing off_list as false", () => {
    const { agents } = fromJsonString(
      ListAutoSwitchAgentsResponseSchema,
      sample("list_auto_switch_agents_response.json"),
    );
    expect(agents.map((a) => a.offList)).toEqual([false, true]);
  });
});
