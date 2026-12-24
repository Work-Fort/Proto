import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { NotificationSchema, fromWireJsonString, toWireJson } from "./index.js";

describe("notification", () => {
  it("round-trips the critical sample", () => {
    const raw = readFileSync(
      new URL("../../samples/common/v1/notification_critical.json", import.meta.url),
      "utf8",
    );
    const msg = fromWireJsonString(NotificationSchema, raw);
    expect([msg.urgency, msg.sound]).toEqual(["critical", "critical"]);
    expect(toWireJson(NotificationSchema, msg)).toEqual(JSON.parse(raw));
  });
});
