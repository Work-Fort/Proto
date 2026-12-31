import { fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
}

type RequestVector = Vector & { expected_revision: string | null; status: number };

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_agent_pause.json", import.meta.url), "utf8"),
) as {
  states: (Vector & { paused: boolean; mode: number; revision: string; last_stop_revision: string })[];
  scoped: (Vector & { target_id: string })[];
  snapshots: (Vector & { revision: string; fort_paused: boolean; teams: string[]; agents: string[] })[];
  provisioning: (Vector & { has_pause: boolean; paused: boolean })[];
  pauses: RequestVector[];
  resumes: RequestVector[];
  resolved: { id: string; scopes: JsonValue[]; paused: boolean; mode: number; last_stop_revision: string }[];
  cancels: { id: string; started_at_stop: string; state: JsonValue; cancel: boolean }[];
};

/** Reads a body and checks that it is written the same after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Checks what both requests share: expected_revision and the refusals. */
function checkRequest(
  msg: proto.PauseAgentsRequest | proto.ResumeAgentsRequest,
  { expected_revision, status }: RequestVector,
  modeOk: boolean,
) {
  expect(msg.expectedRevision?.toString() ?? null).toBe(expected_revision);
  const scoped = msg.teamIds.length + msg.agentIds.length > 0;
  expect(msg.all !== scoped && modeOk ? 200 : 400).toBe(status);
}

describe("agent pause vectors", () => {
  it("has vectors", () => {
    for (const list of Object.values(vectors)) {
      if (Array.isArray(list)) expect(list.length).toBeGreaterThan(0);
    }
  });

  it.each(vectors.states)("state $id", ({ body, paused, mode, revision, last_stop_revision }) => {
    const msg = check(proto.AgentPauseStateSchema, body);
    expect(msg.paused).toBe(paused);
    expect(msg.mode).toBe(mode);
    expect(msg.revision).toBe(BigInt(revision));
    expect(msg.lastStopRevision).toBe(BigInt(last_stop_revision));
  });

  it.each(vectors.scoped)("scoped $id", ({ body, target_id }) => {
    const msg = check(proto.ScopedAgentPauseSchema, body);
    expect(msg.targetId).toBe(target_id);
    expect(msg.state?.paused).toBe(true);
  });

  it.each(vectors.snapshots)("snapshot $id", ({ body, revision, fort_paused, teams, agents }) => {
    const msg = check(proto.FleetPauseSnapshotSchema, body);
    expect(msg.revision).toBe(BigInt(revision));
    expect(msg.fort?.paused).toBe(fort_paused);
    expect(msg.teams.map((p) => p.targetId)).toEqual(teams);
    expect(msg.agents.map((p) => p.targetId)).toEqual(agents);
  });

  it.each(vectors.provisioning)("provisioning $id", ({ body, has_pause, paused }) => {
    const msg = check(proto.ProvisioningResponseSchema, body);
    expect(msg.agentPause !== undefined).toBe(has_pause);
    expect(msg.agentPause?.paused ?? false).toBe(paused);
  });

  it.each(vectors.pauses)("pause $id", (v) => {
    const msg = check(proto.PauseAgentsRequestSchema, v.body);
    checkRequest(msg, v, [proto.AgentPauseMode.AFTER_TURN, proto.AgentPauseMode.IMMEDIATE].includes(msg.mode));
  });

  it.each(vectors.resumes)("resume $id", (v) => {
    checkRequest(check(proto.ResumeAgentsRequestSchema, v.body), v, true);
  });

  it.each(vectors.resolved)("resolved $id", ({ scopes, paused, mode, last_stop_revision }) => {
    const states = scopes.map((s) => check(proto.AgentPauseStateSchema, s));
    expect(states.some((s) => s.paused)).toBe(paused);
    expect(Math.max(...states.map((s) => s.mode))).toBe(mode);
    const stop = states.reduce((max, s) => (s.lastStopRevision > max ? s.lastStopRevision : max), 0n);
    expect(stop).toBe(BigInt(last_stop_revision));
  });

  it.each(vectors.cancels)("cancel $id", ({ started_at_stop, state, cancel }) => {
    expect(check(proto.AgentPauseStateSchema, state).lastStopRevision > BigInt(started_at_stop)).toBe(cancel);
  });
});
