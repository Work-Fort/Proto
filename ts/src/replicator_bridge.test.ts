import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

type Frame = { id: string; body: JsonValue; binary_hex: string };

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_bridge_v1.json", import.meta.url), "utf8"),
) as { client_frames: Frame[]; server_frames: Frame[]; fields: Record<string, string[]> };

const clientSchema = proto.BridgeClientFrameSchema;
const serverSchema = proto.BridgeServerFrameSchema;

describe("printer bridge, client frames", () => {
  it.each(vectors.client_frames)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(clientSchema, fromJson(clientSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(clientSchema, binary);
    expect(proto.toWireJson(clientSchema, msg)).toEqual(body);
    expect(msg.payload.case).toBeDefined();
  });

  it("has a case for every payload", () => {
    const cases = vectors.client_frames.map((f) => fromJson(clientSchema, f.body).payload.case);
    expect(new Set(cases)).toEqual(
      new Set(["hello", "linkUpdate", "telemetry", "commandReply", "heartbeat"]),
    );
  });

  it("is read-only unless the frame says otherwise", () => {
    const { payload } = fromJson(clientSchema, { hello: {} });
    expect(payload.case === "hello" && payload.value.allowControl).toBe(false);
  });

  it("keeps zero and absent apart", () => {
    const frame = vectors.client_frames.find((f) => f.id === "telemetry, zeros are values");
    const { payload } = fromJson(clientSchema, frame?.body ?? {});
    if (payload.case !== "telemetry") throw new Error("no telemetry");
    const { telemetry } = payload.value;
    expect(telemetry?.subStatus).toBe(0);
    expect(telemetry?.bedTemp).toMatchObject({ currentC: 0, targetC: 0 });
    expect(telemetry?.progress).toMatchObject({ percent: 0, elapsedSeconds: 0n });
    expect(telemetry?.nozzleTemp).toBeUndefined();
    expect(telemetry?.progress?.remainingSeconds).toBeUndefined();
  });
});

describe("printer bridge, server frames", () => {
  it.each(vectors.server_frames)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(serverSchema, fromJson(serverSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(serverSchema, binary);
    expect(proto.toWireJson(serverSchema, msg)).toEqual(body);
    expect(msg.payload.case).toBeDefined();
  });

  it("has a case for every payload and verb", () => {
    const payloads = vectors.server_frames.map((f) => fromJson(serverSchema, f.body).payload);
    expect(new Set(payloads.map((p) => p.case))).toEqual(
      new Set(["welcome", "command", "heartbeatAck"]),
    );
    const verbs = payloads.flatMap((p) => (p.case === "command" ? [p.value.verb.case] : []));
    expect(new Set(verbs)).toEqual(
      new Set(["upload", "setAutoRefill", "start", "pause", "resume", "cancel", "emergencyStop"]),
    );
  });

  it("drops a verb that it doesn't know", () => {
    const { payload } = proto.fromWireJson(serverSchema, {
      command: { command_id: "cmd_1", move_axis: { x: 1 } },
    });
    expect(payload.case === "command" && payload.value.verb.case).toBeUndefined();
  });
});

// No address, credential or generic command gets in unnoticed.
it("has only the known fields in bridge.proto", () => {
  const file = proto.file_workfort_replicator_v1_bridge;
  expect(file.services).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
