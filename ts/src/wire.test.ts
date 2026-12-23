import { create, equals, type DescMessage, type JsonObject } from "@bufbuild/protobuf";
import { timestampFromDate } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  A2UIRespondedSchema,
  WorkerTraceConfigSchema,
  WorkerTraceEventSchema,
  AgentStateChangedSchema,
  MilestoneActivatedSchema,
  MilestoneCompletedSchema,
  MilestoneSchema,
  WorkItemRefSchema,
  TurnFinishedSchema,
  ActorRefSchema,
  AgentDisabledSchema,
  AgentProvisioningChangedSchema,
  MemoryUpdatedSchema,
  ReplacementStatusSchema,
  RolloutStatusSchema,
  PullRequestEventSchema,
  RepoPushedSchema,
  UpstreamEventPageSchema,
  UpstreamEventSchema,
  AgentWakeSchema,
  DiscoveryResponseSchema,
  JobArtifactsReadySchema,
  JobFinishedSchema,
  JobStepFinishedSchema,
  JobSubmittedSchema,
  VmEventSchema,
  WebhookDeliverySchema,
  WebhookSubscriptionSchema,
  ServiceConnectedSchema,
  ServiceDisconnectedSchema,
  ServiceListSchema,
  ThemeUpdatedSchema,
  HandleChangedSchema,
  MessagePostedSchema,
  EventMetaSchema,
  ScheduleFiredSchema,
  NotificationSchema,
  ServiceManifestSchema,
  WebhookEnvelopeSchema,
  WorkItemTransitionedSchema,
  EvalPolicyResponseSchema,
  GetPolicyResponseSchema,
  ListBundlesResponseSchema,
  ListCapabilitiesResponseSchema,
  ReplacePolicyRequestSchema,
  ServiceEntrySchema,
  ValidatePolicyResponseSchema,
  PolicyService,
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

  it("round-trips ServiceManifest commands_path when set and omits it when unset", () => {
    const set = create(ServiceManifestSchema, { name: "flow", commandsPath: "/ui/commands.json" });
    const raw = toWireJsonString(ServiceManifestSchema, set);
    expect(raw).toBe('{"name":"flow","commands_path":"/ui/commands.json"}');
    expect(equals(ServiceManifestSchema, fromWireJsonString(ServiceManifestSchema, raw), set)).toBe(true);
    const unset = create(ServiceManifestSchema, { name: "flow" });
    expect(toWireJsonString(ServiceManifestSchema, unset)).toBe('{"name":"flow"}');
    expect(fromWireJsonString(ServiceManifestSchema, '{"name":"flow"}').commandsPath).toBeUndefined();
    expect(fromWireJsonString(ServiceManifestSchema, '{"commandsPath":"/v1/commands"}').commandsPath).toBe("/v1/commands");
  });

  it("round-trips ServiceManifest notification_sounds when populated and omits it when empty", () => {
    const set = create(ServiceManifestSchema, {
      name: "sharkfin",
      notificationSounds: { urgent: "/ui/sounds/urgent.wav", default: "/ui/sounds/default.wav" },
    });
    const raw = toWireJsonString(ServiceManifestSchema, set);
    expect(JSON.parse(raw)).toEqual({
      name: "sharkfin",
      notification_sounds: { default: "/ui/sounds/default.wav", urgent: "/ui/sounds/urgent.wav" },
    });
    expect(raw).not.toContain("notificationSounds");
    expect(equals(ServiceManifestSchema, fromWireJsonString(ServiceManifestSchema, raw), set)).toBe(true);
    const empty = create(ServiceManifestSchema, { name: "sharkfin" });
    expect(toWireJsonString(ServiceManifestSchema, empty)).toBe('{"name":"sharkfin"}');
    expect(fromWireJsonString(ServiceManifestSchema, '{"name":"sharkfin"}').notificationSounds).toEqual({});
    expect(fromWireJsonString(ServiceManifestSchema, '{"notificationSounds":{"ping":"/ping.wav"}}').notificationSounds).toEqual({ ping: "/ping.wav" });
  });

  it("round-trips Notification sound when set and omits it when unset", () => {
    const set = create(NotificationSchema, { id: "n_1", urgency: "active", sound: "urgent" });
    const raw = toWireJsonString(NotificationSchema, set);
    expect(raw).toBe('{"id":"n_1","urgency":"active","sound":"urgent"}');
    expect(equals(NotificationSchema, fromWireJsonString(NotificationSchema, raw), set)).toBe(true);
    const unset = create(NotificationSchema, { id: "n_1", urgency: "passive" });
    expect(toWireJsonString(NotificationSchema, unset)).toBe('{"id":"n_1","urgency":"passive"}');
    expect(fromWireJsonString(NotificationSchema, '{"id":"n_1"}').sound).toBeUndefined();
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
    target_branch: "master",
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
    for (const camel of ["upstreamRepo", "forgeExtra", "runAttempt", "commitSha", "targetBranch"]) {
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

describe("workfort.hive.v1", () => {
  const actor = { id: "u_1", username: "kaz", kind: "user" };
  const cases: { type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      type: "agent.disabled",
      schema: AgentDisabledSchema,
      wire: {
        meta: { source: "hive", subject: "agt_1" },
        agent_id: "agt_1",
        agent_name: "flow-dev",
        team_id: "team_1",
        project: "flow",
        nexus_vm_id: "vm_1",
        step: "draining",
        now: true,
        actor,
        reason: "quota",
        occurred_at: "2026-12-17T08:30:00Z",
        metadata: { queue: "a" },
      },
    },
    {
      type: "agent.provisioning_changed",
      schema: AgentProvisioningChangedSchema,
      wire: {
        meta: { source: "hive", subject: "agt_1" },
        agent_id: "agt_1",
        agent_name: "flow-dev",
        team_id: "team_1",
        project: "flow",
        changed_sections: ["profile", "tool_set"],
        profile_revision: 7,
        restart_requested_revision: 7,
        restart_requested: true,
        profile: {
          account: "acct_main",
          account_kind: "api",
          runtime: "claude",
          harness: "acp",
          provider: "anthropic",
          model: "claude-opus-5-5",
          preset: "default",
          base_url: "https://example.invalid/v1",
          credential_ref: "anthropic-main",
          profile_revision: 7,
          restart_requested_revision: 7,
          context_window: 200000,
          max_output_tokens: 64000,
          settings: { temperature: 0.2, reasoning_effort: "high", extra_body: { x: true } },
        },
        tool_set: { name: "default", revision: 3, env: { LANG: "C.UTF-8", TZ: "UTC" } },
        actor,
        occurred_at: "2026-12-17T08:30:00Z",
      },
    },
    {
      type: "memory.updated",
      schema: MemoryUpdatedSchema,
      wire: {
        meta: { source: "hive", subject: "doc_1" },
        memory: {
          id: "doc_1",
          scope: "team",
          title: "Rules",
          owner_id: "team_1",
          author_id: "u_1",
          updated_by: "u_1",
          updated_at: "2026-12-17T08:30:00Z",
        },
        action: "updated",
        document_kind: "team_memory",
        actor,
        occurred_at: "2026-12-17T08:30:00Z",
      },
    },
    {
      type: "replacement.updated",
      schema: ReplacementStatusSchema,
      wire: {
        meta: { source: "hive", subject: "rpl_1" },
        replacement_id: "rpl_1",
        agent_id: "agt_1",
        agent_name: "flow-dev",
        team_id: "team_1",
        nexus_vm_id: "vm_1",
        target_revision: 7,
        target_runtime: "claude",
        state: "rolling_back",
        prev_image: "img:1",
        target_image: "img:2",
        source: "profile",
        error: "verify failed",
        actor,
        drain_started_at: "2026-12-17T08:30:00Z",
        drained_at: "2026-12-17T08:30:01Z",
        created_at: "2026-12-17T08:30:00Z",
        updated_at: "2026-12-17T08:30:02Z",
      },
    },
    {
      type: "rollout.progress",
      schema: RolloutStatusSchema,
      wire: {
        meta: { source: "hive", subject: "rol_1" },
        rollout_id: "rol_1",
        state: "running",
        account: "acct_main",
        model: "claude-opus-5-5",
        scope: "team",
        team_id: "team_1",
        actor,
        confirmed_all_agents: true,
        switched: 1,
        total: 2,
        agents: [
          {
            agent_id: "agt_1",
            agent_name: "flow-dev",
            team_id: "team_1",
            action: "switch",
            status: "switched",
            from_account: "acct_old",
            from_model: "m1",
            to_model: "claude-opus-5-5",
            replacement_id: "rpl_1",
            updated_at: "2026-12-17T08:30:00Z",
          },
          { agent_id: "agt_2", action: "skip", status: "skipped", reason: "disabled" },
        ],
        created_at: "2026-12-17T08:30:00Z",
        updated_at: "2026-12-17T08:30:00Z",
      },
    },
  ];

  for (const tc of cases) {
    it(`round-trips ${tc.type} in a Standard Webhooks envelope`, () => {
      const schema = tc.schema;
      const msg = fromWireJson(schema, tc.wire);
      expect(toWireJson(schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"hive"`)).toBe(true);
      for (const camel of ["agentId", "credentialRef", "contextWindow", "toolSet", "documentKind", "replacementId", "rolloutId", "occurredAt"]) {
        expect(raw).not.toContain(camel);
      }
      const decoded = fromStandardWebhook(raw, schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(schema, decoded.data, msg)).toBe(true);
    });
  }

  it("keeps ProfileRef typed integers and Struct settings", () => {
    const msg = fromWireJson(AgentProvisioningChangedSchema, cases[1]!.wire);
    expect(msg.profile?.contextWindow).toBe(200000);
    expect(msg.profile?.maxOutputTokens).toBe(64000);
    expect(msg.profile?.settings).toEqual({ temperature: 0.2, reasoning_effort: "high", extra_body: { x: true } });
    expect(msg.toolSet?.env).toEqual({ LANG: "C.UTF-8", TZ: "UTC" });
    expect(msg.restartRequestedRevision).toBe(7);
  });

  it("tolerates unknown envelope and data fields and leaves optional integers unset", () => {
    const decoded = fromStandardWebhook(
      '{"type":"agent.provisioning_changed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agent_id":"agt_1","profile":{"model":"m","profile_revision":2,"future":{}},"tool_set":{"name":"t","env":{"A":"b"}},"prev_env":{"K":"v"},"later":[1]}}',
      AgentProvisioningChangedSchema,
    );
    expect(decoded.data.agentId).toBe("agt_1");
    expect(decoded.data.profile?.model).toBe("m");
    expect(decoded.data.profile?.contextWindow).toBeUndefined();
    expect(decoded.data.toolSet?.env).toEqual({ A: "b" });
    expect(toWireJson(AgentProvisioningChangedSchema, decoded.data)).toEqual({
      agent_id: "agt_1",
      profile: { model: "m", profile_revision: 2 },
      tool_set: { name: "t", env: { A: "b" } },
    });
  });
});

describe("workfort.sharkfin.v1", () => {
  const sender = { id: "u_1", username: "kaz", kind: "user", subject: "sub_1" };
  const surfaces = [{ surfaceUpdate: { surfaceId: "q1" } }];
  const cases: { type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      type: "message.posted",
      schema: MessagePostedSchema,
      wire: {
        meta: { source: "sharkfin", subject: "msg_1" },
        message_id: "msg_1",
        seq: "9007199254740993",
        channel: "workfort",
        channel_uuid: "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
        channel_type: "channel",
        channel_public: true,
        sender,
        body: "hello @flow-dev",
        mentions: ["flow-dev"],
        mention_identity_ids: ["idn_1"],
        mentions_explicit: true,
        thread_id: "msg_0",
        attachments: [
          { id: "att_1", filename: "a.png", content_type: "image/png", size_bytes: "1024", width: 640, height: 480 },
          { id: "att_2", filename: "b.ogg", content_type: "audio/ogg", size_bytes: "2048", duration_ms: "9007199254740993" },
        ],
        sent_at: "2026-12-17T08:30:00Z",
        metadata: { sender_metadata: { bot: true } },
        a2ui_surfaces: surfaces,
        labels: { source: "cli" },
      },
    },
    {
      type: "handle.changed",
      schema: HandleChangedSchema,
      wire: {
        meta: { source: "sharkfin", subject: "sharkfin" },
        slug: "sharkfin",
        mode: "exclusive",
        holder: "sharkfin-lead",
        previous_holder: "old-lead",
        changed: true,
        action: "handed_off",
        actor: sender,
        occurred_at: "2026-12-17T08:30:00Z",
        metadata: { reason: "rotation" },
      },
    },
    {
      type: "a2ui.responded",
      schema: A2UIRespondedSchema,
      wire: {
        meta: { source: "sharkfin", subject: "msg_2" },
        channel: "workfort",
        channel_uuid: "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
        channel_type: "dm",
        message_id: "msg_2",
        seq: "42",
        responder: sender,
        choices: ["A"],
        other_text: "maybe",
        summary: "A - Ship it",
        reply_message_id: "msg_3",
        reply_seq: "43",
        responded_at: "2026-12-17T08:30:00Z",
        a2ui_surfaces: surfaces,
        metadata: { locked: true },
      },
    },
  ];

  for (const tc of cases) {
    it(`round-trips ${tc.type} in a Standard Webhooks envelope`, () => {
      const schema = tc.schema;
      const msg = fromWireJson(schema, tc.wire);
      expect(toWireJson(schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"sharkfin"`)).toBe(true);
      for (const camel of ["messageId", "channelUuid", "sizeBytes", "a2uiSurfaces", "previousHolder", "replySeq", "otherText", "sentAt", "respondedAt"]) {
        expect(raw).not.toContain(camel);
      }
      const decoded = fromStandardWebhook(raw, schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(schema, decoded.data, msg)).toBe(true);
    });
  }

  it("keeps int64 fields as bigint and JSON strings, and Struct/ListValue escape hatches", () => {
    const msg = fromWireJson(MessagePostedSchema, cases[0]!.wire);
    expect(msg.seq).toBe(9007199254740993n);
    expect(msg.attachments[0]?.sizeBytes).toBe(1024n);
    expect(msg.attachments[0]?.width).toBe(640);
    expect(msg.attachments[0]?.durationMs).toBeUndefined();
    expect(msg.attachments[1]?.durationMs).toBe(9007199254740993n);
    expect(msg.metadata).toEqual({ sender_metadata: { bot: true } });
    expect(msg.a2uiSurfaces?.values).toHaveLength(1);
    expect((toWireJson(MessagePostedSchema, msg) as JsonObject)["a2ui_surfaces"]).toEqual(surfaces);
    expect(toWireJsonString(MessagePostedSchema, msg)).toContain('"seq":"9007199254740993"');
    const answered = fromWireJson(A2UIRespondedSchema, cases[2]!.wire);
    expect(answered.replySeq).toBe(43n);
  });

  it("tolerates unknown envelope and data fields and leaves optionals unset", () => {
    const decoded = fromStandardWebhook(
      '{"type":"message.posted","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"message_id":"msg_1","seq":7,"attachments":[{"id":"att_1","size_bytes":"5","signed_url":"https://example.invalid/x"}],"future":{"a":[1]}}}',
      MessagePostedSchema,
    );
    expect(decoded.data.messageId).toBe("msg_1");
    expect(decoded.data.seq).toBe(7n);
    expect(decoded.data.threadId).toBeUndefined();
    expect(decoded.data.attachments[0]?.width).toBeUndefined();
    expect(toWireJson(MessagePostedSchema, decoded.data)).toEqual({
      message_id: "msg_1",
      seq: "7",
      attachments: [{ id: "att_1", size_bytes: "5" }],
    });
    const answered = fromStandardWebhook(
      '{"type":"a2ui.responded","timestamp":"2026-12-17T08:30:00Z","data":{"messageId":"msg_2","choices":["B"],"extra":true}}',
      A2UIRespondedSchema,
    );
    expect(answered.data.messageId).toBe("msg_2");
    expect(answered.data.otherText).toBeUndefined();
    expect(answered.data.replySeq).toBeUndefined();
  });
});

describe("workfort.pylon.v1", () => {
  const entry = {
    name: "flow",
    label: "Flow",
    route: "/flow",
    base_url: "http://flow:8080",
    ui: true,
    connected: true,
    admin_only: true,
    display: "nav",
    ws_paths: ["/ws"],
    notification_path: "/api/notifications",
    version: "v1.2.3",
    ui_hash: "abc123",
    metadata: { icon: "flow" },
    commands_path: "/v1/commands",
    notification_sounds: { default: "/ui/sounds/default.wav" },
  };
  const actor = { id: "u_1", username: "kaz", kind: "user" };
  const bodies: { name: string; schema: DescMessage; wire: JsonObject }[] = [
    { name: "ServiceList", schema: ServiceListSchema, wire: { services: [entry, { name: "hive", base_url: "http://hive:8080" }] } },
    {
      name: "DiscoveryResponse",
      schema: DiscoveryResponseSchema,
      wire: { fort: "home", oidc: { issuer_url: "https://id.example.invalid", client_id: "scope", scopes: ["openid", "profile"] } },
    },
  ];
  const events: { type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      type: "service.connected",
      schema: ServiceConnectedSchema,
      wire: {
        meta: { source: "pylon", subject: "svc_flow" },
        service_id: "svc_flow",
        service: entry,
        http_status: 267,
        occurred_at: "2026-12-17T08:30:00Z",
        labels: { fort: "home" },
        metadata: { probe_ms: 12 },
      },
    },
    {
      type: "service.disconnected",
      schema: ServiceDisconnectedSchema,
      wire: {
        meta: { source: "pylon", subject: "svc_flow" },
        service_id: "svc_flow",
        name: "flow",
        base_url: "http://flow:8080",
        reason: "http_error",
        http_status: 502,
        occurred_at: "2026-12-17T08:30:00Z",
        labels: { fort: "home" },
        metadata: { attempts: 3 },
      },
    },
    {
      type: "theme.updated",
      schema: ThemeUpdatedSchema,
      wire: {
        meta: { source: "pylon", subject: "home" },
        fort: "home",
        theme: { theme: "dark", skin: "void", knobs: { accent: "#ff00aa" } },
        actor,
        occurred_at: "2026-12-17T08:30:00Z",
        metadata: { via: "api" },
      },
    },
    {
      type: "theme.updated",
      schema: ThemeUpdatedSchema,
      wire: { meta: { source: "pylon", subject: "home" }, fort: "home", cleared: true, actor, occurred_at: "2026-12-17T08:30:00Z" },
    },
  ];
  const camels = ["serviceId", "baseUrl", "httpStatus", "occurredAt", "wsPaths", "notificationPath", "setupMode", "adminOnly", "uiHash", "commandsPath", "notificationSounds", "issuerUrl", "clientId"];

  for (const tc of bodies) {
    it(`round-trips ${tc.name} as snake_case ProtoJSON`, () => {
      const msg = fromWireJson(tc.schema, tc.wire);
      expect(toWireJson(tc.schema, msg)).toEqual(tc.wire);
      const raw = toWireJsonString(tc.schema, msg);
      for (const camel of camels) expect(raw).not.toContain(camel);
      expect(equals(tc.schema, fromWireJsonString(tc.schema, raw), msg)).toBe(true);
    });
  }

  for (const tc of events) {
    it(`round-trips ${tc.type}${tc.wire["cleared"] ? " (cleared)" : ""} in a Standard Webhooks envelope`, () => {
      const schema = tc.schema;
      const msg = fromWireJson(schema, tc.wire);
      expect(toWireJson(schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"pylon"`)).toBe(true);
      for (const camel of camels) expect(raw).not.toContain(camel);
      const decoded = fromStandardWebhook(raw, schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(schema, decoded.data, msg)).toBe(true);
    });
  }

  it("keeps optionals, uint32 status and Struct escape hatches", () => {
    const list = fromWireJson(ServiceListSchema, bodies[0]!.wire);
    expect(list.services[0]?.uiHash).toBe("abc123");
    expect(list.services[0]?.metadata).toEqual({ icon: "flow" });
    expect(list.services[0]?.commandsPath).toBe("/v1/commands");
    expect(list.services[0]?.notificationSounds).toEqual({ default: "/ui/sounds/default.wav" });
    expect(list.services[1]?.version).toBeUndefined();
    expect(list.services[1]?.commandsPath).toBeUndefined();
    expect(list.services[1]?.notificationSounds).toEqual({});
    expect(list.services[1]?.display).toBe("");
    const connected = fromWireJson(ServiceConnectedSchema, events[0]!.wire);
    expect(connected.httpStatus).toBe(267);
    expect(connected.service?.wsPaths).toEqual(["/ws"]);
    const updated = fromWireJson(ThemeUpdatedSchema, events[2]!.wire);
    expect(updated.cleared).toBe(false);
    expect(updated.theme?.knobs).toEqual({ accent: "#ff00aa" });
    const cleared = fromWireJson(ThemeUpdatedSchema, events[3]!.wire);
    expect(cleared.cleared).toBe(true);
    expect(cleared.theme).toBeUndefined();
  });

  it("tolerates unknown fields and leaves optionals unset", () => {
    const list = fromWireJsonString(ServiceListSchema, '{"services":[{"name":"flow","baseUrl":"http://flow:8080","future":true}],"next":"x"}');
    expect(list.services[0]?.baseUrl).toBe("http://flow:8080");
    expect(list.services[0]?.version).toBeUndefined();
    expect(list.services[0]?.notificationPath).toBeUndefined();
    expect(list.services[0]?.commandsPath).toBeUndefined();
    expect(list.services[0]?.notificationSounds).toEqual({});
    const disc = fromWireJsonString(DiscoveryResponseSchema, '{"oidc":{"issuer_url":"https://id.example.invalid","extra":1},"x":[1]}');
    expect(disc.fort).toBeUndefined();
    expect(disc.oidc?.issuerUrl).toBe("https://id.example.invalid");
    const decoded = fromStandardWebhook(
      '{"type":"service.disconnected","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"serviceId":"svc_flow","reason":"timeout","future":{"a":[1]}}}',
      ServiceDisconnectedSchema,
    );
    expect(decoded.data.serviceId).toBe("svc_flow");
    expect(decoded.data.reason).toBe("timeout");
    expect(decoded.data.httpStatus).toBeUndefined();
    expect(toWireJson(ServiceDisconnectedSchema, decoded.data)).toEqual({ service_id: "svc_flow", reason: "timeout" });
    const theme = fromStandardWebhook(
      '{"type":"theme.updated","timestamp":"2026-12-17T08:30:00Z","data":{"cleared":true,"theme":{"palette":"x"},"extra":true}}',
      ThemeUpdatedSchema,
    );
    expect(theme.data.cleared).toBe(true);
    expect(theme.data.fort).toBeUndefined();
    expect(theme.data.theme?.theme).toBeUndefined();
  });
});

describe("workfort.nexus.v1", () => {
  const links = { api: "https://nexus.example.invalid/v1/jobs/job_1", web: "https://nexus.example.invalid/jobs/job_1" };
  const meta = (subject: string) => ({ source: "nexus", subject });
  const events: { name: string; type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      name: "JobSubmitted",
      type: "job.submitted",
      schema: JobSubmittedSchema,
      wire: {
        meta: meta("job_1"),
        job_id: "job_1",
        owner: "flow",
        labels: { repo: "proto" },
        state: "queued",
        at: "2026-12-17T08:30:00Z",
        links,
        priority: 5,
        lane: "build",
        attempt: 2,
        retry_of: "job_0",
        metadata: { trace: "x" },
      },
    },
    {
      name: "JobStepFinished (exit_code 0)",
      type: "job.step_finished",
      schema: JobStepFinishedSchema,
      wire: {
        meta: meta("job_1"),
        job_id: "job_1",
        state: "running",
        at: "2026-12-17T08:30:00Z",
        links,
        step: "build",
        tool: "sh",
        outcome: "ok",
        exit_code: 0,
        skip_when: "false",
        pass_when: "true",
        output: { stdout_tail: "ok", files: ["a", "b"] },
      },
    },
    {
      name: "JobStepFinished (no exit_code)",
      type: "job.step_finished",
      schema: JobStepFinishedSchema,
      wire: { meta: meta("job_1"), job_id: "job_1", state: "running", step_index: 2, step: "deploy", tool: "sh", outcome: "skipped", skip_when: "true" },
    },
    {
      name: "JobArtifactsReady",
      type: "job.artifacts_ready",
      schema: JobArtifactsReadySchema,
      wire: {
        meta: meta("job_1"),
        job_id: "job_1",
        state: "collecting",
        commit: "0123abcd",
        artifacts: [
          { name: "app.tar", bytes: "9007199254740992", sha256: "deadbeef", url: "https://nexus.example.invalid/a/app.tar" },
          { name: "log.txt", bytes: "1" },
        ],
        artifact_bytes: "9007199254740993",
      },
    },
    {
      name: "JobFinished",
      type: "job.finished",
      schema: JobFinishedSchema,
      wire: {
        meta: meta("job_1"),
        job_id: "job_1",
        owner: "flow",
        state: "failed",
        at: "2026-12-17T08:30:00Z",
        links,
        error: "step test failed",
        error_detail: "step 0 exited 3",
      },
    },
    {
      name: "VmEvent (exit_code 0)",
      type: "vm.exited",
      schema: VmEventSchema,
      wire: {
        meta: meta("vm_1"),
        type: "exited",
        vm_id: "vm_1",
        vm_name: "worker-1",
        node_id: "node_1",
        owner: "adjutant",
        runs_as: "flow-dev",
        state: "stopped",
        exit_code: 0,
        reason: "exited",
        timestamp: "2026-12-17T08:30:00Z",
        tags: ["worker"],
        labels: { repo: "proto" },
      },
    },
    {
      name: "VmEvent (no exit_code)",
      type: "vm.draining",
      schema: VmEventSchema,
      wire: { meta: meta("vm_1"), type: "draining", vm_id: "vm_1", state: "running", timestamp: "2026-12-17T08:30:00Z", drain_deadline: "2026-12-17T08:31:00Z", metadata: { by: "admin" } },
    },
  ];
  const bodies: { name: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      name: "WebhookSubscription",
      schema: WebhookSubscriptionSchema,
      wire: {
        id: "wh_1",
        url: "https://hooks.example.invalid/nexus",
        label_filter: [{ key: "repo", value: "proto", has_value: true }, { key: "ci" }],
        events: ["job.finished", "vm.exited"],
        created_at: "2026-12-17T08:30:00Z",
        disabled: true,
        disabled_reason: "too_many_failures",
        owner: "flow",
        metadata: { team: "flow" },
      },
    },
    {
      name: "WebhookDelivery",
      schema: WebhookDeliverySchema,
      wire: {
        webhook_id: "msg_01JFZ0000000000000000000",
        type: "job.finished",
        attempted_at: "2026-12-17T08:30:00Z",
        status_code: 503,
        error: "service unavailable",
        next_retry_at: "2026-12-17T08:31:00Z",
        replay: true,
      },
    },
  ];
  const camels = ["jobId", "retryOf", "stepIndex", "exitCode", "skipWhen", "passWhen", "artifactBytes", "errorDetail", "labelFilter", "createdAt", "disabledReason", "vmId", "vmName", "nodeId", "runsAs", "drainDeadline", "webhookId", "attemptedAt", "statusCode", "nextRetryAt"];

  for (const tc of events) {
    it(`round-trips ${tc.name} in a Standard Webhooks envelope`, () => {
      const schema = tc.schema;
      const msg = fromWireJson(schema, tc.wire);
      expect(toWireJson(schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"nexus"`)).toBe(true);
      for (const camel of camels) expect(raw).not.toContain(camel);
      const decoded = fromStandardWebhook(raw, schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(schema, decoded.data, msg)).toBe(true);
    });
  }

  for (const tc of bodies) {
    it(`round-trips ${tc.name} as snake_case ProtoJSON`, () => {
      const msg = fromWireJson(tc.schema, tc.wire);
      expect(toWireJson(tc.schema, msg)).toEqual(tc.wire);
      const raw = toWireJsonString(tc.schema, msg);
      for (const camel of camels) expect(raw).not.toContain(camel);
      expect(equals(tc.schema, fromWireJsonString(tc.schema, raw), msg)).toBe(true);
    });
  }

  it("keeps exit_code 0 distinct from absent, int64 byte counts, Struct escape hatches and string error_detail", () => {
    const ok = fromWireJson(JobStepFinishedSchema, events[1]!.wire);
    expect(ok.exitCode).toBe(0);
    expect(ok.output).toEqual({ stdout_tail: "ok", files: ["a", "b"] });
    const skipped = fromWireJson(JobStepFinishedSchema, events[2]!.wire);
    expect(skipped.exitCode).toBeUndefined();
    expect(toWireJson(JobStepFinishedSchema, skipped)).not.toHaveProperty("exit_code");
    const ready = fromWireJson(JobArtifactsReadySchema, events[3]!.wire);
    expect(ready.artifactBytes).toBe(9007199254740993n);
    expect(ready.artifacts[0]?.bytes).toBe(9007199254740992n);
    const finished = fromWireJson(JobFinishedSchema, events[4]!.wire);
    expect(finished.errorDetail).toBe("step 0 exited 3");
    const exited = fromWireJson(VmEventSchema, events[5]!.wire);
    expect(exited.exitCode).toBe(0);
    const draining = fromWireJson(VmEventSchema, events[6]!.wire);
    expect(draining.exitCode).toBeUndefined();
    const sub = fromWireJson(WebhookSubscriptionSchema, bodies[0]!.wire);
    expect(sub.labelFilter[1]?.hasValue).toBe(false);
  });

  it("tolerates unknown fields and decodes int64 from numbers", () => {
    const vm = fromStandardWebhook(
      '{"type":"vm.stopped","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"type":"stopped","vmId":"vm_1","future":{"a":[1]}}}',
      VmEventSchema,
    );
    expect(vm.data.vmId).toBe("vm_1");
    expect(vm.data.exitCode).toBeUndefined();
    expect(toWireJson(VmEventSchema, vm.data)).toEqual({ type: "stopped", vm_id: "vm_1" });
    const ready = fromWireJsonString(JobArtifactsReadySchema, '{"artifact_bytes":42,"artifacts":[{"name":"a","bytes":"7","extra":true}]}');
    expect(ready.artifactBytes).toBe(42n);
    expect(ready.artifacts[0]?.bytes).toBe(7n);
    const sub = fromWireJsonString(WebhookSubscriptionSchema, '{"id":"wh_1","labelFilter":[{"key":"repo"}],"secret":"write-only","future":1}');
    expect(sub.id).toBe("wh_1");
    expect(sub.labelFilter[0]?.key).toBe("repo");
  });
});

describe("workfort.adjutant.v1", () => {
  const meta = { source: "adjutant", subject: "agt_1" };
  const events: { name: string; type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      name: "TurnFinished (ok)",
      type: "turn.finished",
      schema: TurnFinishedSchema,
      wire: {
        meta,
        agent_id: "agt_1",
        agent_name: "adjutant-lead",
        runtime: "adjutant-acp",
        harness: "claude-agent-acp",
        provider: "anthropic",
        account: "claude-work",
        model: "claude-opus-5-5",
        session_id: "ses_1",
        turn_id: "turn_1",
        status: "ok",
        duration: "12.500s",
        tokens: { input_tokens: 1200, output_tokens: 300, total_tokens: 1500, cached_input_tokens: 0 },
        usage: { cache_creation: { ephemeral_5m: 10 } },
        finished_at: "2026-12-17T08:30:00Z",
        labels: { project: "proto" },
        metadata: { work_item: "wi_1" },
        harness_version: "1.2.3",
        adjutant_version: "0.9.0",
        started_at: "2026-12-17T08:29:47.500Z",
      },
    },
    {
      name: "TurnFinished (error)",
      type: "turn.finished",
      schema: TurnFinishedSchema,
      wire: {
        meta,
        agent_name: "adjutant-lead",
        runtime: "adjutant-openai",
        harness: "openai",
        provider: "openai",
        status: "error",
        tokens: {},
        finished_at: "2026-12-17T08:30:00Z",
        error: "provider returned 429",
      },
    },
    {
      name: "AgentStateChanged (drain)",
      type: "agent.state_changed",
      schema: AgentStateChangedSchema,
      wire: {
        meta,
        agent_id: "agt_1",
        agent_name: "adjutant-lead",
        runtime: "adjutant-acp",
        previous_state: "running",
        state: "draining",
        since: "2026-12-17T08:30:00Z",
        occurred_at: "2026-12-17T08:30:00Z",
        ready: true,
        unhealthy_reason: "provider_limit",
        unhealthy_since: "2026-12-17T08:29:00Z",
        unhealthy_detail: "rate limited",
        profile_revision: 7,
        awaiting_sign_in: true,
        labels: { project: "proto" },
        metadata: { by: "admin" },
        adjutant_version: "0.9.0",
        reason: "drain_requested",
      },
    },
    {
      name: "AgentStateChanged (boot failed)",
      type: "agent.state_changed",
      schema: AgentStateChangedSchema,
      wire: {
        meta,
        agent_name: "adjutant-lead",
        previous_state: "starting",
        state: "stopped",
        occurred_at: "2026-12-17T08:30:00Z",
        unhealthy_reason: "start_failed",
        boot_error: "profile not found",
        reason: "boot",
      },
    },
  ];
  const camels = ["agentId", "agentName", "sessionId", "turnId", "finishedAt", "startedAt", "harnessVersion", "adjutantVersion", "inputTokens", "outputTokens", "totalTokens", "cachedInputTokens", "reasoningTokens", "previousState", "occurredAt", "unhealthyReason", "unhealthySince", "unhealthyDetail", "profileRevision", "awaitingSignIn", "bootError"];

  for (const tc of events) {
    it(`round-trips ${tc.name} in a Standard Webhooks envelope`, () => {
      const schema = tc.schema;
      const msg = fromWireJson(schema, tc.wire);
      expect(toWireJson(schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"adjutant"`)).toBe(true);
      for (const camel of camels) expect(raw).not.toContain(camel);
      const decoded = fromStandardWebhook(raw, schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(schema, decoded.data, msg)).toBe(true);
    });
  }

  it("keeps absent token counts distinct from 0, typed Duration, Struct usage and profile_revision numbers", () => {
    const ok = fromWireJson(TurnFinishedSchema, events[0]!.wire);
    expect(ok.tokens?.inputTokens).toBe(1200);
    expect(ok.tokens?.cachedInputTokens).toBe(0);
    expect(ok.tokens?.reasoningTokens).toBeUndefined();
    expect(ok.duration?.seconds).toBe(12n);
    expect(ok.duration?.nanos).toBe(500_000_000);
    expect(ok.usage).toEqual({ cache_creation: { ephemeral_5m: 10 } });
    const raw = toWireJsonString(TurnFinishedSchema, ok);
    expect(raw).toContain('"tokens":{"input_tokens":1200,"output_tokens":300,"total_tokens":1500,"cached_input_tokens":0}');
    expect(raw).not.toContain("reasoning_tokens");
    const failed = fromWireJson(TurnFinishedSchema, events[1]!.wire);
    expect(failed.tokens?.inputTokens).toBeUndefined();
    expect(failed.duration).toBeUndefined();
    const drain = fromWireJson(AgentStateChangedSchema, events[2]!.wire);
    expect(drain.profileRevision).toBe(7);
    expect(drain.healthy).toBe(false);
    expect(toWireJsonString(AgentStateChangedSchema, drain)).toContain('"profile_revision":7');
    const boot = fromWireJson(AgentStateChangedSchema, events[3]!.wire);
    expect(toWireJson(AgentStateChangedSchema, boot)).not.toHaveProperty("profile_revision");
  });

  it("tolerates unknown fields and decodes camelCase and string counts", () => {
    const turn = fromStandardWebhook(
      '{"type":"turn.finished","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agentName":"a","duration":"1.5s","tokens":{"input_tokens":0,"outputTokens":"42"},"future":{"a":[1]}}}',
      TurnFinishedSchema,
    );
    expect(turn.data.agentName).toBe("a");
    expect(turn.data.tokens?.inputTokens).toBe(0);
    expect(turn.data.tokens?.outputTokens).toBe(42);
    expect(turn.data.tokens?.totalTokens).toBeUndefined();
    const state = fromWireJsonString(AgentStateChangedSchema, '{"profileRevision":3,"awaitingSignIn":true,"state":"running"}');
    expect(state.profileRevision).toBe(3);
    expect(state.awaitingSignIn).toBe(true);
  });
});

describe("workfort.flow.v1 milestones", () => {
  const meta = { source: "flow", subject: "ms_1" };
  const actor = { id: "u_1", username: "kaz", kind: "user" };
  const camels = ["milestoneId", "scopeType", "scopeId", "targetDate", "completedAt", "createdAt", "updatedAt", "occurredAt", "carryOverMilestoneId", "carriedCount", "promotedMilestoneId", "instanceId", "currentStepId"];
  const bodies: { name: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      name: "WorkItemRef (planned)",
      schema: WorkItemRefSchema,
      wire: { id: "wi_1", instance_id: "ins_1", project_id: "prj_1", title: "t", current_step_id: "stp_a", priority: "high", milestone_id: "ms_1", bucket: "backlog", rank: "9007199254740993" },
    },
    {
      name: "Milestone (active)",
      schema: MilestoneSchema,
      wire: {
        id: "ms_1",
        key: "m1",
        name: "Milestone 1",
        description: "first",
        scope_type: "project",
        scope_id: "prj_1",
        status: "active",
        position: 1,
        target_date: "2026-12-18T08:30:00Z",
        created_at: "2026-12-17T07:30:00Z",
        updated_at: "2026-12-17T08:30:00Z",
      },
    },
    {
      name: "Milestone (completed org)",
      schema: MilestoneSchema,
      wire: { id: "ms_0", key: "m0", name: "Milestone 0", scope_type: "org", scope_id: "default", status: "completed", completed_at: "2026-12-17T08:30:00Z" },
    },
  ];
  for (const tc of bodies) {
    it(`round-trips ${tc.name}`, () => {
      const msg = fromWireJson(tc.schema, tc.wire);
      expect(toWireJson(tc.schema, msg)).toEqual(tc.wire);
      const raw = toWireJsonString(tc.schema, msg);
      for (const camel of camels) expect(raw).not.toContain(camel);
      expect(equals(tc.schema, fromWireJsonString(tc.schema, raw), msg)).toBe(true);
    });
  }

  const events: { type: string; schema: DescMessage; wire: JsonObject }[] = [
    {
      type: "milestone.activated",
      schema: MilestoneActivatedSchema,
      wire: { meta, milestone_id: "ms_1", key: "m1", scope_type: "team", scope_id: "tm_1", position: 1, actor, occurred_at: "2026-12-17T08:30:00Z" },
    },
    {
      type: "milestone.completed",
      schema: MilestoneCompletedSchema,
      wire: {
        meta,
        milestone_id: "ms_1",
        key: "m1",
        scope_type: "project",
        scope_id: "prj_1",
        carry_over_milestone_id: "ms_2",
        carried_count: 3,
        promoted_milestone_id: "ms_2",
        actor,
        occurred_at: "2026-12-17T08:30:00Z",
      },
    },
  ];
  for (const tc of events) {
    it(`round-trips ${tc.type} in a Standard Webhooks envelope`, () => {
      const msg = fromWireJson(tc.schema, tc.wire);
      expect(toWireJson(tc.schema, msg)).toEqual(tc.wire);
      const raw = toStandardWebhookString(tc.type, firedAt, tc.schema, msg);
      expect(raw.startsWith(`{"type":"${tc.type}","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"flow"`)).toBe(true);
      for (const camel of camels) expect(raw).not.toContain(camel);
      const decoded = fromStandardWebhook(raw, tc.schema);
      expect(decoded.type).toBe(tc.type);
      expect(equals(tc.schema, decoded.data, msg)).toBe(true);
    });
  }

  it("keeps int64 rank exact, omits unset planning fields and tolerates camelCase and unknown fields", () => {
    const ref = fromWireJson(WorkItemRefSchema, bodies[0]!.wire);
    expect(ref.rank).toBe(9007199254740993n);
    expect(toWireJson(WorkItemRefSchema, create(WorkItemRefSchema, { id: "wi_2" }))).toEqual({ id: "wi_2" });
    const loose = fromWireJsonString(WorkItemRefSchema, '{"milestoneId":"ms_1","bucket":"icebox","rank":5,"future":[1]}');
    expect(loose.milestoneId).toBe("ms_1");
    expect(loose.bucket).toBe("icebox");
    expect(loose.rank).toBe(5n);
    const done = fromStandardWebhook(
      '{"type":"milestone.completed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"carryOverMilestoneId":"ms_2","carriedCount":"4","future":true}}',
      MilestoneCompletedSchema,
    );
    expect(done.data.carryOverMilestoneId).toBe("ms_2");
    expect(done.data.carriedCount).toBe(4);
  });
});

describe("workfort.adjutant.v1 worker trace", () => {
  it("round-trips the golden fail->fix->pass fixture", () => {
    const lines = readFileSync(
      new URL("../../wire/testdata/worker_trace_v1_fail_fix_pass.jsonl", import.meta.url),
      "utf8",
    ).trim().split("\n");
    expect(lines).toHaveLength(10);
    lines.forEach((line, i) => {
      const ev = fromWireJsonString(WorkerTraceEventSchema, line);
      expect(ev.seq).toBe(BigInt(i + 1));
      expect(JSON.parse(toWireJsonString(WorkerTraceEventSchema, ev))).toEqual(JSON.parse(line));
    });
    const result = fromWireJsonString(WorkerTraceEventSchema, lines[5]!);
    expect(result.body.case === "toolResult" && result.body.value.exitCode).toBe(0);
  });

  it("parses the worker trace config", () => {
    const cfg = fromWireJsonString(
      WorkerTraceConfigSchema,
      '{"enabled":true,"attempt_id":"att_1","max_bytes":16777216}',
    );
    expect(cfg.enabled).toBe(true);
    expect(cfg.maxBytes).toBe(16777216n);
  });
});

describe("workfort.policy.v1", () => {
  const sample = (name: string) =>
    readFileSync(new URL(`../../samples/policy/v1/${name}`, import.meta.url), "utf8").trim();

  it("round-trips the JSON samples", () => {
    const cases: [string, DescMessage][] = [
      ["capabilities.json", ListCapabilitiesResponseSchema],
      ["get_policy_response.json", GetPolicyResponseSchema],
      ["replace_policy_request.json", ReplacePolicyRequestSchema],
      ["eval_response.json", EvalPolicyResponseSchema],
      ["list_bundles_response.json", ListBundlesResponseSchema],
      ["get_policy_response_service_settings.json", GetPolicyResponseSchema],
      ["validate_policy_response_comments_dropped.json", ValidatePolicyResponseSchema],
      ["eval_response_who_may.json", EvalPolicyResponseSchema],
      ["eval_response_team_unknown.json", EvalPolicyResponseSchema],
    ];
    for (const [name, schema] of cases) {
      const raw = sample(name);
      expect(JSON.parse(toWireJsonString(schema, fromWireJsonString(schema, raw)))).toEqual(JSON.parse(raw));
    }
  });

  it("reads drafts, revisions and eval sources", () => {
    const req = fromWireJsonString(ReplacePolicyRequestSchema, sample("replace_policy_request.json"));
    expect(req.baseRevision).toBe(41n);
    expect(req.draft?.source.case).toBe("policy");
    const imported = fromWireJsonString(ReplacePolicyRequestSchema, '{"draft":{"hujson":"{}"},"future":1}');
    expect(imported.draft?.source).toEqual({ case: "hujson", value: "{}" });
    expect(imported.baseRevision).toBeUndefined();

    const evalResp = fromWireJsonString(EvalPolicyResponseSchema, sample("eval_response.json"));
    expect(evalResp.revision).toBe(42n);
    const [rule, bundle] = evalResp.decisions[0]!.sources;
    expect(rule!.grant?.scope).toEqual({ branch: "release/*" });
    expect(bundle!.bundle).toBe("writer");

    const caps = fromWireJsonString(ListCapabilitiesResponseSchema, sample("capabilities.json"));
    const cap = (name: string) => caps.capabilities.find((c) => c.name === name)!;
    expect(cap("combine:policy:admin").scopeKeys).toEqual([]);
    expect(cap("combine:repo:forge_admin").scopeKeys).toEqual(["repo"]);
    expect(caps.capabilities.filter((c) => c.explicitOnly).map((c) => c.name)).toEqual(["combine:bundle:act-for-user"]);
  });

  it("reads settings, can_replace, dropped comments, assignments and unknown teams", () => {
    const own = fromWireJsonString(GetPolicyResponseSchema, sample("get_policy_response.json"));
    expect(own.canReplace).toBe(true);
    const nexus = fromWireJsonString(GetPolicyResponseSchema, sample("get_policy_response_service_settings.json"));
    expect(nexus.canReplace).toBe(false);
    expect(nexus.snapshot?.policy?.serviceSettings?.limits).toEqual({ "group:leads": { memory: "16GiB" } });

    const checked = fromWireJsonString(
      ValidatePolicyResponseSchema,
      sample("validate_policy_response_comments_dropped.json"),
    );
    expect(checked.report?.valid).toBe(true);
    expect(checked.report?.commentsDropped).toBe(3);

    const bundles = fromWireJsonString(ListBundlesResponseSchema, sample("list_bundles_response.json"));
    expect(bundles.assignments[0]!.scope).toEqual({ repo: "flow*" });
    expect(bundles.assignments[1]!.principals).toEqual(["kaz", "workfort-lead"]);

    const who = fromWireJsonString(EvalPolicyResponseSchema, sample("eval_response_who_may.json")).decisions[0]!;
    expect([who.principal, who.sources[0]!.matchedPrincipal]).toEqual(["team:flow", "team:flow"]);
    const one = fromWireJsonString(EvalPolicyResponseSchema, sample("eval_response_team_unknown.json")).decisions[0]!;
    expect([one.allowed, one.deniedReason]).toEqual([false, "team_membership_unknown"]);
  });

  it("describes the REST contract as a service", () => {
    expect(Object.keys(PolicyService.method)).toContain("evalPolicy");
    expect(PolicyService.typeName).toBe("workfort.policy.v1.PolicyService");
  });

  it("advertises the contract in the service manifest", () => {
    const raw =
      '{"name":"combine","capabilities":["workfort.policy.v1"],"capability_base_paths":{"workfort.policy.v1":"/api/v1/policy/shared"}}';
    for (const schema of [ServiceManifestSchema, ServiceEntrySchema]) {
      const m = fromWireJsonString(schema, raw);
      expect(m.capabilities).toEqual(["workfort.policy.v1"]);
      expect(m.capabilityBasePaths).toEqual({ "workfort.policy.v1": "/api/v1/policy/shared" });
      expect(JSON.parse(toWireJsonString(schema, m))).toEqual(JSON.parse(raw));
    }
    expect(toWireJson(ServiceManifestSchema, create(ServiceManifestSchema, { name: "x" }))).toEqual({ name: "x" });
  });
});
