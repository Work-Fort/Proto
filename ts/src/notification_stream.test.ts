import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  NotificationBadgeSchema,
  NotificationKeepaliveSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("notification stream frames", () => {
  it("round-trips the badge, also at zero", () => {
    const badge = read(NotificationBadgeSchema, "notification_badge.json");
    expect([badge.type, badge.count]).toEqual(["badge", 3]);
    expect(read(NotificationBadgeSchema, "notification_badge_zero.json").count).toBe(0);
  });

  it("tells a badge without a count from a zero one", () => {
    expect(fromWireJsonString(NotificationBadgeSchema, '{"type":"badge"}').count).toBeUndefined();
  });

  it("round-trips the keepalive", () => {
    expect(read(NotificationKeepaliveSchema, "notification_keepalive_ping.json").type).toBe("ping");
    expect(read(NotificationKeepaliveSchema, "notification_keepalive_pong.json").type).toBe("pong");
  });
});
