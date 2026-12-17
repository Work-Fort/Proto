// Type-level smoke test for a packed @workfort/proto tarball (tsc --noEmit).
import { create } from "@bufbuild/protobuf";
import {
  ScheduleFiredSchema,
  fromStandardWebhook,
  toStandardWebhookString,
  type ScheduleFired,
} from "@workfort/proto";

const body: string = toStandardWebhookString(
  "schedule.fired",
  new Date(),
  ScheduleFiredSchema,
  create(ScheduleFiredSchema, { scheduleId: "sch_1", agentId: "agt_1", attempt: 1 }),
);
const decoded = fromStandardWebhook(body, ScheduleFiredSchema);
const fired: ScheduleFired = decoded.data;
const type: string = decoded.type;
const timestamp: Date = decoded.timestamp;
export { fired, type, timestamp };
