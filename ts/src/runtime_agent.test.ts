import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { RuntimeAgentResponseSchema, fromWireJsonString, toWireJson } from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = (name: string) => {
  const raw = readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(RuntimeAgentResponseSchema, raw);
  expect(toWireJson(RuntimeAgentResponseSchema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("runtime agent responses", () => {
  it("leaves was_running out of a start response", () => {
    const started = read("runtime_agent_started.json");
    expect([started.status, started.wasRunning]).toEqual(["started", undefined]);
  });

  it("reports was_running on stop, including false", () => {
    const stopped = read("runtime_agent_stopped.json");
    expect([stopped.status, stopped.wasRunning]).toEqual(["stopped", true]);
    const idle = read("runtime_agent_stopped_not_running.json");
    expect([idle.status, idle.wasRunning]).toEqual(["stopped", false]);
  });
});
