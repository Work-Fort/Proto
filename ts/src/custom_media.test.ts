import { createRegistry, fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Step {
  request_type?: string;
  request?: JsonValue;
  unknown_enum_value?: boolean;
  message_type?: string;
  message?: JsonValue;
  expect?: { response_type?: string; response?: JsonValue };
}

const { vectors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/custom_media.json", import.meta.url), "utf8"),
) as { vectors: { id: string; steps: Step[] }[] };

// Every message this package exports: a type that is missing in index.ts fails.
const registry = createRegistry(
  ...Object.values(proto as Record<string, unknown>).filter(
    (v): v is DescMessage =>
      typeof v === "object" && v !== null && (v as { kind?: string }).kind === "message",
  ),
);

/** Reads a body without ignoring anything and checks that it is written back unchanged. */
const check = (type: string, json: JsonValue) => {
  const schema = registry.getMessage(type);
  if (!schema) throw new Error(`${type} is not exported`);
  const msg = fromJson(schema, json, { registry });
  expect(proto.toWireJson(schema, msg), type).toEqual(json);
  return msg;
};

/** The text a span covers: offsets are code points, not UTF-16 units. */
const covered = (body: string, span: proto.CustomEmojiSpan) =>
  Array.from(body).slice(span.start, span.end).join("");

describe("custom media vectors", () => {
  it.each(vectors)("$id", ({ steps }) => {
    for (const s of steps) {
      if (s.request_type && !s.unknown_enum_value) check(s.request_type, s.request!);
      for (const [type, json] of [
        [s.message_type, s.message],
        [s.expect?.response_type, s.expect?.response],
      ] as const) {
        if (!type) continue;
        const msg = check(type, json!) as unknown as {
          body?: string;
          customEmojiSpans?: proto.CustomEmojiSpan[];
        };
        for (const span of (msg.body && msg.customEmojiSpans) || []) {
          expect(covered(msg.body!, span)).toBe(`:${span.fallbackName || "emoji"}:`);
        }
      }
    }
  });

  it("counts code points of the unnormalized source", () => {
    const body = "🚀e\u0301 :wave:";
    const span = proto.fromWireJson(proto.CustomEmojiSpanSchema, { start: 4, end: 10 });
    expect(covered(body, span)).toBe(":wave:");
    expect(body.indexOf(":wave:")).toBe(5);
    expect(Array.from(body.normalize("NFC")).indexOf(":")).toBe(3);
  });

  it("reads the metadata of a reaction on /notifications/subscribe", () => {
    const { message } = vectors
      .find((v) => v.id === "reaction-wake")!
      .steps.find((s) => s.message_type)!;
    const { metadata } = proto.fromWireJson(proto.NotificationSchema, message!);
    expect(proto.fromWireJson(proto.ReactionWakeMetadataSchema, metadata!)).toMatchObject({
      kind: "reaction",
      reactionId: 90n,
      emoji: ":wave:",
      targetSeq: 7n,
      customEmojiId: "cm_wave1",
      customEmoji: { id: "cm_wave1", name: "wave", kind: proto.CustomMediaKind.EMOJI },
    });
  });
});
