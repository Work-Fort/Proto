import { create, fromBinary, toBinary, type DescMessage, type JsonObject, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vectors {
  paths: { path: string; completions_endpoint: boolean; route: boolean }[];
  requests: { id: string; q: string; repeat: number; limit: number; accepted: boolean }[];
  manifests: { id: string; manifest: JsonValue; kept: string[]; completing: string[] }[];
  completions: {
    id: string;
    response: JsonValue;
    written?: JsonValue;
    shown: string[];
    tones: string[];
    opens: string | null;
  }[];
  answers: { id: string; answer: JsonObject; written?: JsonValue; shows: string; tones?: string[] }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/command_completions_and_summary.json", import.meta.url), "utf8"),
) as Vectors;

// The functions below are a reader as command.proto documents it.

function safeRoute(route: string) {
  const path = route.split(/[?#]/, 1)[0] ?? "";
  if (!path.startsWith("/") || route.includes("\\") || route.includes("{arg}")) return false;
  let decoded: string;
  try {
    decoded = decodeURIComponent(path);
  } catch {
    return false;
  }
  return !/\/\/|\\/.test(decoded) && !decoded.split("/").some((s) => s === "." || s === "..");
}

const safeCompletionsEndpoint = (path: string) => safeRoute(path) && !/[?#]/.test(path);

const shownTone = (tone: string) => (["info", "success", "warning", "danger"].includes(tone) ? tone : "neutral");

const validPercent = (p?: number) => p === undefined || (p >= 0 && p <= 100);

function validSummary(summary?: proto.SlashCommandSummary) {
  return (
    summary !== undefined &&
    summary.groups.length > 0 &&
    (summary.route === "" || safeRoute(summary.route)) &&
    summary.groups.every((g) => g.meters.every((m) => validPercent(m.percent) && validPercent(m.targetPercent)))
  );
}

/** Decodes an answer, without its summary if that is what doesn't decode. */
function readAnswer(answer: JsonObject) {
  try {
    return proto.fromWireJson(proto.SlashCommandAnswerSchema, answer);
  } catch {
    const { summary: _, ...rest } = answer;
    return proto.fromWireJson(proto.SlashCommandAnswerSchema, rest);
  }
}

/** Checks what is written after a binary trip. */
function checkWritten<Desc extends DescMessage>(schema: Desc, msg: MessageShape<Desc>, written: JsonValue) {
  expect(proto.toWireJson(schema, fromBinary(schema, toBinary(schema, msg)))).toEqual(written);
}

describe("slash-command completion vectors", () => {
  it.each(vectors.paths)("path $path", ({ path, completions_endpoint, route }) => {
    expect(safeCompletionsEndpoint(path)).toBe(completions_endpoint);
    expect(safeRoute(path)).toBe(route);
  });

  it.each(vectors.requests)("request $id", ({ q, repeat, limit, accepted }) => {
    const bytes = new TextEncoder().encode(q.repeat(repeat)).length;
    expect(bytes <= 256 && limit >= 1 && limit <= 15).toBe(accepted);
  });

  it.each(vectors.manifests)("manifest $id", ({ manifest, kept, completing }) => {
    const msg = proto.fromWireJson(proto.SlashCommandManifestSchema, manifest);
    checkWritten(proto.SlashCommandManifestSchema, msg, manifest);
    const usable = msg.commands.filter(
      ({ completionsEndpoint: path }) => path === undefined || safeCompletionsEndpoint(path),
    );
    expect(usable.map((c) => c.name)).toEqual(kept);
    expect(usable.filter((c) => c.completionsEndpoint !== undefined).map((c) => c.name)).toEqual(completing);
  });

  it.each(vectors.completions)("completions $id", ({ response, written, shown, tones, opens }) => {
    const msg = proto.fromWireJson(proto.SlashCommandCompletionsResponseSchema, response);
    checkWritten(proto.SlashCommandCompletionsResponseSchema, msg, written ?? response);
    const items = msg.items.slice(0, 15).filter((i) => i.id !== "" && (i.route === "" || safeRoute(i.route)));
    expect(items.map((i) => i.id)).toEqual(shown);
    expect(items.map((i) => shownTone(i.tone))).toEqual(tones);
    const first = items[0];
    expect(first ? first.route || `/prs/${encodeURIComponent(first.id)}` : null).toBe(opens);
  });
});

describe("slash-command summary vectors", () => {
  it.each(vectors.answers)("answer $id", ({ answer, written, shows, tones }) => {
    const msg = readAnswer(answer);
    checkWritten(proto.SlashCommandAnswerSchema, msg, written ?? answer);
    const summary = validSummary(msg.summary) ? msg.summary : undefined;
    expect(msg.body === undefined ? "nothing" : summary ? "summary" : "markdown").toBe(shows);
    if (shows === "summary") {
      expect(summary?.groups.flatMap((g) => g.meters.map((m) => shownTone(m.tone)))).toEqual(tones);
    }
  });

  it("keeps an explicit 0 percent distinct from an absent one", () => {
    const schema = proto.SlashCommandMeterSchema;
    expect(proto.toWireJson(schema, create(schema, { percent: 0 }))).toStrictEqual({ percent: 0 });
    expect(proto.toWireJson(schema, create(schema))).toStrictEqual({});
  });

  it.each([
    [
      { label: "Weekly", state: "Over pace", targetHint: "14 points over pace" },
      { label: "Weekly", state: "Over pace", target_hint: "14 points over pace" },
    ],
    [{ label: "Weekly", state: "On pace" }, { label: "Weekly", state: "On pace" }],
    [{ label: "Weekly", targetHint: "On target" }, { label: "Weekly", target_hint: "On target" }],
    [{ label: "Weekly" }, { label: "Weekly" }],
  ])("writes a meter's state and target_hint only when set: %j", (init, json) => {
    const schema = proto.SlashCommandMeterSchema;
    const meter = create(schema, init);
    expect(proto.toWireJson(schema, meter)).toStrictEqual(json);
    expect(proto.fromWireJson(schema, json)).toEqual(meter);
    checkWritten(schema, meter, json);
  });
});
