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

  it("keeps usable false, and tells it from a missing value", () => {
    const usable = (json: string) => {
      const list = fromJsonString(ListAutoSwitchAgentsResponseSchema, json);
      const again = fromJsonString(
        ListAutoSwitchAgentsResponseSchema,
        JSON.stringify(toWireJson(ListAutoSwitchAgentsResponseSchema, list)),
      );
      return again.agents[0]?.accounts.map((a) => a.usable);
    };
    expect(usable(sample("list_auto_switch_agents_response.json"))).toEqual([true, false]);
    // An older Hive.
    expect(usable('{"agents":[{"id":"agt_1","accounts":[{"account":"main"}]}]}')).toEqual([
      undefined,
    ]);
  });

  it("reads a missing off_list as false", () => {
    const { agents } = fromJsonString(
      ListAutoSwitchAgentsResponseSchema,
      sample("list_auto_switch_agents_response.json"),
    );
    expect(agents.map((a) => a.offList)).toEqual([false, true]);
  });
});
