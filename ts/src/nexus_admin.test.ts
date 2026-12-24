import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateWebhookSubscriptionRequestSchema,
  DiskStatusSchema,
  EngineConfigSchema,
  EvacuateNodeRequestSchema,
  GpuClocksConfigSchema,
  ImportNexusConfigRequestSchema,
  ListNexusApiKeysResponseSchema,
  ModelTierUnitSchema,
  NexusHealthSchema,
  NexusPolicyRevisionSchema,
  NodePublishSettingsSchema,
  NodeStatusSchema,
  PeersConfigSchema,
  PreviewScheduleRequestSchema,
  SetNexusPolicyRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/nexus/v1/${name}.json`, import.meta.url), "utf8");

describe("Nexus's admin, config, cluster, node, disk and health endpoints", () => {
  it.each([
    ["list_nexus_api_keys_response", ListNexusApiKeysResponseSchema],
    ["set_nexus_policy_request", SetNexusPolicyRequestSchema],
    ["create_webhook_subscription_request", CreateWebhookSubscriptionRequestSchema],
    ["nexus_health", NexusHealthSchema],
    ["disk_status", DiskStatusSchema],
    ["evacuate_node_request", EvacuateNodeRequestSchema],
    ["node_status", NodeStatusSchema],
    ["node_publish_settings", NodePublishSettingsSchema],
    ["preview_schedule_request", PreviewScheduleRequestSchema],
    ["import_nexus_config_request", ImportNexusConfigRequestSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("keeps empty values that mean something", () => {
    const engine = { image_name: "i", health_path: "" };
    expect(toWireJson(EngineConfigSchema, fromWireJson(EngineConfigSchema, engine))).toEqual(engine);
    const clocks = { settle_seconds: 0, verify_seconds: 0 };
    expect(toWireJson(GpuClocksConfigSchema, fromWireJson(GpuClocksConfigSchema, clocks))).toEqual(clocks);
    const peers = { allow_write: false, accept_workers_from: [], list: [] };
    expect(toWireJson(PeersConfigSchema, fromWireJson(PeersConfigSchema, peers))).toEqual(peers);
    expect(fromWireJson(PeersConfigSchema, {}).list).toBeUndefined();
  });

  it("reads today's bodies", () => {
    expect(fromWireJson(NexusPolicyRevisionSchema, { revision: 3 }).revision).toBe(3n);
    expect(fromWireJson(ModelTierUnitSchema, { on_cold: null }).onCold).toBeUndefined();
  });
});
