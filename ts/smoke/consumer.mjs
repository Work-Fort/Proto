// Runtime smoke test for a packed @workfort/proto tarball, run from a
// consumer directory where @workfort/proto and @bufbuild/protobuf resolve.
import assert from "node:assert/strict";
import { create } from "@bufbuild/protobuf";
import {
  ScheduleFiredSchema,
  fromStandardWebhook,
  toStandardWebhookString,
} from "@workfort/proto";

const at = new Date("2026-01-02T03:04:05Z");
const body = toStandardWebhookString(
  "schedule.fired",
  at,
  ScheduleFiredSchema,
  create(ScheduleFiredSchema, { scheduleId: "sch_1", agentId: "agt_1", attempt: 1 }),
);
assert.match(body, /"schedule_id":"sch_1"/);

const { type, timestamp, data } = fromStandardWebhook(body, ScheduleFiredSchema);
assert.equal(type, "schedule.fired");
assert.equal(timestamp.toISOString(), at.toISOString());
assert.equal(data.scheduleId, "sch_1");
assert.equal(data.agentId, "agt_1");
assert.equal(data.attempt, 1);

console.log("consumer.mjs: @workfort/proto ESM import ok");
