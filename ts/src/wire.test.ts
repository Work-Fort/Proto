import { create, equals } from "@bufbuild/protobuf";
import { timestampFromDate } from "@bufbuild/protobuf/wkt";
import { describe, expect, it } from "vitest";

import {
  ActorRefSchema,
  AgentWakeSchema,
  EventMetaSchema,
  ScheduleFiredSchema,
  ServiceManifestSchema,
  WebhookEnvelopeSchema,
  WorkItemTransitionedSchema,
  fromStandardWebhook,
  fromWireJson,
  fromWireJsonString,
  peekStandardWebhook,
  toStandardWebhook,
  toStandardWebhookString,
  toWireJson,
  toWireJsonString,
} from "./index.js";

const firedAt = new Date(Date.UTC(2026, 11, 17, 8, 30, 0));

describe("toWireJson", () => {
  it("emits snake_case proto field names", () => {
    const msg = create(ScheduleFiredSchema, {
      meta: create(EventMetaSchema, { source: "flow", subject: "sch_1", traceId: "tr_1" }),
      scheduleId: "sch_1",
      agentId: "agt_1",
      projectId: "prj_1",
      firedAt: timestampFromDate(firedAt),
      attempt: 2,
    });
    expect(toWireJsonString(ScheduleFiredSchema, msg)).toBe(
      '{"meta":{"source":"flow","subject":"sch_1","trace_id":"tr_1"},"schedule_id":"sch_1","agent_id":"agt_1","project_id":"prj_1","fired_at":"2026-12-17T08:30:00Z","attempt":2}',
    );
  });

  it("omits unset optional fields and keeps set ones", () => {
    const json = toWireJson(
      ServiceManifestSchema,
      create(ServiceManifestSchema, { name: "sharkfin", status: "ok", wsPaths: ["/ws"] }),
    );
    expect(json).toEqual({ name: "sharkfin", ws_paths: ["/ws"], status: "ok" });
  });
});

describe("fromWireJson", () => {
  it("ignores unknown fields and accepts camelCase", () => {
    const msg = fromWireJsonString(
      ScheduleFiredSchema,
      '{"schedule_id":"sch_1","agentId":"agt_1","brand_new_field":{"x":1},"attempt":3}',
    );
    expect(msg.scheduleId).toBe("sch_1");
    expect(msg.agentId).toBe("agt_1");
    expect(msg.attempt).toBe(3);
  });

  it("accepts timestamps with a +00:00 offset (as emitted by Rust)", () => {
    const msg = fromWireJson(ScheduleFiredSchema, { fired_at: "2026-12-17T08:30:00+00:00" });
    expect(toWireJson(ScheduleFiredSchema, msg)).toEqual({ fired_at: "2026-12-17T08:30:00Z" });
  });

  it("round-trips Struct, ListValue and map fields", () => {
    const wire = {
      work_item_id: "wi_1",
      from_step_id: "stp_a",
      to_step_id: "stp_b",
      transition_id: "trn_1",
      actor: { id: "u_1", username: "kaz", kind: "user" },
      occurred_at: "2026-12-17T08:30:00Z",
      labels: { a: "first", z: "last" },
      fields: { combine_branch: "feat/x", nested: { ok: true } },
      hook_config: { bot: "sdlc" },
      payload: { count: 3, tags: ["x", "y"] },
      attachments: ["a.png", { name: "b.txt", size: 12 }],
    };
    const msg = fromWireJson(WorkItemTransitionedSchema, wire);
    expect(msg.actor).toBeDefined();
    expect(equals(ActorRefSchema, msg.actor!, create(ActorRefSchema, wire.actor))).toBe(true);
    expect(msg.labels).toEqual({ a: "first", z: "last" });
    const back = toWireJson(WorkItemTransitionedSchema, msg);
    expect(back).toEqual(wire);
    expect(equals(WorkItemTransitionedSchema, msg, fromWireJson(WorkItemTransitionedSchema, back))).toBe(true);
  });
});

describe("Standard Webhooks", () => {
  const at = new Date("2026-12-17T09:30:00.123+01:00");
  const payload = create(AgentWakeSchema, {
    meta: create(EventMetaSchema, { source: "flow", metadata: { k: "v" } }),
    wakeId: "wk_1",
    agentId: "agt_1",
    reason: "schedule",
    labels: { team: "flow" },
    context: { why: "heartbeat" },
  });

  it("builds the {type, timestamp, data} body", () => {
    const raw = toStandardWebhookString("agent.wake", at, AgentWakeSchema, payload);
    expect(raw.startsWith('{"type":"agent.wake","timestamp":"2026-12-17T08:30:00.123Z","data":{"meta":{"source":"flow"')).toBe(true);
    expect(raw).toContain('"wake_id":"wk_1"');

    const generic = fromWireJsonString(WebhookEnvelopeSchema, raw);
    expect(generic.type).toBe("agent.wake");
    expect(generic.data?.wake_id).toBe("wk_1");
  });

  it("round-trips", () => {
    const body = toStandardWebhook("agent.wake", at, AgentWakeSchema, payload);
    const peeked = peekStandardWebhook(JSON.stringify(body));
    expect(peeked.type).toBe("agent.wake");
    expect(peeked.timestamp.getTime()).toBe(at.getTime());

    const decoded = fromStandardWebhook(JSON.stringify(body), AgentWakeSchema);
    expect(decoded.type).toBe("agent.wake");
    expect(decoded.timestamp.getTime()).toBe(at.getTime());
    expect(equals(AgentWakeSchema, decoded.data, payload)).toBe(true);
  });

  it("ignores unknown envelope and data fields", () => {
    const decoded = fromStandardWebhook(
      '{"type":"schedule.fired","timestamp":"2026-12-17T08:30:00Z","extra":1,"data":{"schedule_id":"s","future":[1,2]}}',
      ScheduleFiredSchema,
    );
    expect(decoded.type).toBe("schedule.fired");
    expect(decoded.timestamp.getTime()).toBe(firedAt.getTime());
    expect(decoded.data.scheduleId).toBe("s");
  });

  it("rejects malformed bodies", () => {
    expect(() => toStandardWebhook("", at, AgentWakeSchema, payload)).toThrow();
    for (const bad of [
      "not json",
      '{"timestamp":"2026-12-17T08:30:00Z","data":{}}',
      '{"type":"x","timestamp":"yesterday","data":{}}',
      '{"type":"x","timestamp":"2026-12-17T08:30:00Z"}',
    ]) {
      expect(() => fromStandardWebhook(bad, AgentWakeSchema)).toThrow();
    }
  });
});
