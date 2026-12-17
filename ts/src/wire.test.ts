import { create, equals } from "@bufbuild/protobuf";
import { timestampFromDate } from "@bufbuild/protobuf/wkt";
import { describe, expect, it } from "vitest";

import {
  ActorRefSchema,
  PullRequestEventSchema,
  RepoPushedSchema,
  UpstreamEventPageSchema,
  UpstreamEventSchema,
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

describe("workfort.combine.v1", () => {
  const upstreamWire = {
    meta: { source: "combine", subject: "proto", trace_id: "tr_1" },
    id: "github:pr:42:merged",
    seq: "9007199254740993",
    source: "github",
    repo: "proto",
    upstream_repo: "Work-Fort/Proto",
    type: "pull_request",
    action: "merged",
    result: "success",
    occurred_at: "2026-12-17T08:30:00Z",
    recorded_at: "2026-12-17T08:30:01Z",
    backfill: true,
    actor: "kaz",
    commit_sha: "abc123",
    branch: "feat/combine-v1",
    number: 42,
    run_id: "18446744073709551615",
    run_attempt: 2,
    labels: { a: "first", z: "last" },
    forge_extra: { draft: false, node_id: "PR_kw" },
  };

  it("round-trips UpstreamEvent with int64 seq as a JSON string", () => {
    const msg = fromWireJson(UpstreamEventSchema, upstreamWire);
    expect(msg.seq).toBe(9007199254740993n);
    expect(msg.number).toBe(42);
    expect(msg.meta?.traceId).toBe("tr_1");
    expect(msg.forgeExtra).toEqual({ draft: false, node_id: "PR_kw" });
    expect(toWireJson(UpstreamEventSchema, msg)).toEqual(upstreamWire);
    const raw = toWireJsonString(UpstreamEventSchema, msg);
    for (const camel of ["upstreamRepo", "forgeExtra", "runAttempt", "commitSha"]) {
      expect(raw).not.toContain(camel);
    }
  });

  it("wraps UpstreamEvent in a Standard Webhooks envelope", () => {
    const msg = fromWireJson(UpstreamEventSchema, upstreamWire);
    const raw = toStandardWebhookString("upstream.pull_request.merged", firedAt, UpstreamEventSchema, msg);
    expect(raw.startsWith('{"type":"upstream.pull_request.merged","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"combine"')).toBe(true);
    const decoded = fromStandardWebhook(raw, UpstreamEventSchema);
    expect(equals(UpstreamEventSchema, decoded.data, msg)).toBe(true);
  });

  it("decodes UpstreamEventPage ignoring unknown fields", () => {
    const page = fromWireJsonString(
      UpstreamEventPageSchema,
      '{"events":[{"id":"e1","seq":"7","future":1}],"feed_id":"f","next_after":7,"oldest_seq":"1","latest_seq":"7","has_more":true,"new_field":[1]}',
    );
    expect(page.events[0]?.seq).toBe(7n);
    expect(page.nextAfter).toBe(7n);
    expect(toWireJson(UpstreamEventPageSchema, page)).toEqual({
      events: [{ id: "e1", seq: "7" }],
      feed_id: "f",
      next_after: "7",
      oldest_seq: "1",
      latest_seq: "7",
      has_more: true,
    });
  });

  const repository = {
    id: "repo_1",
    name: "proto",
    project_name: "workfort",
    default_branch: "master",
    private: true,
    owner: { id: "u_1", username: "kaz", kind: "user" },
    http_url: "https://example.invalid/proto.git",
    upstream: "Work-Fort/Proto",
    created_at: "2026-12-17T08:30:00Z",
  };
  const sender = { id: "u_1", username: "kaz", kind: "user" };

  it("round-trips PullRequestEvent and RepoPushed webhooks", () => {
    const prWire = {
      meta: { source: "combine", subject: "proto" },
      action: "merged",
      repository,
      sender,
      pull_request: {
        number: 7,
        title: "feat: x",
        source_branch: "feat/x",
        target_branch: "master",
        status: "merged",
        merge_method: "squash",
        merged_by: sender,
        head_sha: "abc",
        merged_at: "2026-12-17T08:30:00Z",
      },
      forge_extra: { ci: "green" },
    };
    const pushWire = {
      meta: { source: "combine" },
      repository,
      sender,
      ref: "refs/heads/master",
      before_sha: "000",
      after_sha: "abc",
      commits: [{ sha: "abc", title: "feat: x", author: { name: "Kaz", email: "k@example.invalid", date: "2026-12-17T08:30:00Z" } }],
      forge_extra: { forced: false },
    };

    const pr = fromWireJson(PullRequestEventSchema, prWire);
    expect(pr.pullRequest?.mergeMethod).toBe("squash");
    expect(toWireJson(PullRequestEventSchema, pr)).toEqual(prWire);
    const prRaw = toStandardWebhookString("pull_request.merged", firedAt, PullRequestEventSchema, pr);
    expect(prRaw.startsWith('{"type":"pull_request.merged","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"combine"')).toBe(true);
    expect(equals(PullRequestEventSchema, fromStandardWebhook(prRaw, PullRequestEventSchema).data, pr)).toBe(true);

    const push = fromWireJson(RepoPushedSchema, pushWire);
    expect(toWireJson(RepoPushedSchema, push)).toEqual(pushWire);
    const pushRaw = toStandardWebhookString("repo.pushed", firedAt, RepoPushedSchema, push);
    expect(equals(RepoPushedSchema, fromStandardWebhook(pushRaw, RepoPushedSchema).data, push)).toBe(true);
  });

  it("tolerates unknown envelope and data fields", () => {
    const decoded = fromStandardWebhook(
      '{"type":"repo.pushed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"ref":"refs/heads/main","repository":{"name":"proto","new":true},"commits":[{"sha":"a","future":{}}],"later":[1]}}',
      RepoPushedSchema,
    );
    expect(decoded.data.ref).toBe("refs/heads/main");
    expect(decoded.data.repository?.name).toBe("proto");
    expect(decoded.data.commits[0]?.sha).toBe("a");
  });
});
