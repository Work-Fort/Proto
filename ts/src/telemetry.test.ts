import { fromJson, type DescMessage, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

/** Reads a sample without ignoring anything and checks that it is written back unchanged. */
const sample = <D extends DescMessage>(schema: D, name: string) => {
  const url = new URL(`../../samples/${name}.json`, import.meta.url);
  const json = JSON.parse(readFileSync(url, "utf8")) as JsonValue;
  const msg = fromJson(schema, json);
  expect(proto.toWireJson(schema, msg), name).toEqual(json);
  return msg;
};

describe("usage telemetry and update notices (public entry)", () => {
  it("reads the producers' ranges", () => {
    const hive = sample(proto.GetHiveUsageSnapshotResponseSchema, "hive/v1/get_hive_usage_snapshot_response");
    expect(hive.configuredAgents).toBe(proto.SmallCountBucket.SIX_TO_TWENTY);
    const chat = sample(
      proto.GetSharkfinUsageActivityResponseSchema,
      "sharkfin/v1/get_sharkfin_usage_activity_response",
    );
    expect(chat.chatAgentsSending).toBe(proto.SmallCountBucket.ZERO);
    const flow = sample(proto.GetFlowUsageActivityResponseSchema, "flow/v1/get_flow_usage_activity_response");
    expect(flow.flowStepChanges).toBe(proto.FlowActivityBucket.ONE_HUNDRED_ONE_PLUS);
    sample(proto.GetSharkfinUsageActivityRequestSchema, "sharkfin/v1/get_sharkfin_usage_activity_request");
    sample(proto.GetFlowUsageActivityRequestSchema, "flow/v1/get_flow_usage_activity_request");
  });

  it("tells unavailable from zero", () => {
    const full = sample(proto.TelemetryReportSchema, "pylon/v1/telemetry_report");
    expect(full.chatAgentsSending).toBe(proto.SmallCountBucket.ZERO);
    expect(full.connectedServices).toEqual([
      proto.CanonicalService.FLOW,
      proto.CanonicalService.HIVE,
      proto.CanonicalService.SHARKFIN,
    ]);
    const partial = sample(proto.TelemetryReportSchema, "pylon/v1/telemetry_report_unavailable");
    expect([
      partial.bundleVersion,
      partial.configuredAgents,
      partial.chatPeopleSending,
      partial.chatAgentsSending,
      partial.flowItemsCreated,
      partial.flowItemsWorkedOn,
      partial.flowStepChanges,
    ]).toEqual(Array(7).fill(undefined));
    expect(JSON.stringify(proto.toWireJson(proto.TelemetryReportSchema, partial))).not.toMatch(/ZERO|UNSPECIFIED|null/);
  });

  it("reads the telemetry settings", () => {
    const off = sample(proto.GetTelemetrySettingsResponseSchema, "pylon/v1/get_telemetry_settings_response_off").settings!;
    expect(off).toMatchObject({ enabled: false, previewIsExample: true, consentVersion: 0 });
    expect(off.preview!.installId).toBe("");
    expect(off.lastSentReport).toBeUndefined();
    expect(off.destinationOrigin).toBe("https://telemetry.example.com");
    expect(off.destinationRevision).not.toBe("");
    const sent = sample(proto.GetTelemetrySettingsResponseSchema, "pylon/v1/get_telemetry_settings_response_sent").settings!;
    expect(sent.preview).toEqual(sample(proto.TelemetryReportSchema, "pylon/v1/telemetry_report"));
    expect(sent.lastSentReport).toEqual(sample(proto.TelemetryReportSchema, "pylon/v1/telemetry_report_unavailable"));
    const stop = sample(proto.PatchTelemetrySettingsRequestSchema, "pylon/v1/patch_telemetry_settings_request_off");
    expect([stop.enabled, stop.consentVersion, stop.expectedDestinationRevision]).toEqual([false, undefined, undefined]);
    const on = sample(proto.PatchTelemetrySettingsRequestSchema, "pylon/v1/patch_telemetry_settings_request_on");
    expect(on.expectedDestinationRevision).toBe(off.destinationRevision);
    sample(proto.PatchTelemetrySettingsResponseSchema, "pylon/v1/patch_telemetry_settings_response_on");
  });

  it("never names the destination in a report", () => {
    expect(Object.keys(proto.TelemetryReportSchema.field).filter((name) => /destination/i.test(name))).toEqual([]);
    const { settings } = sample(proto.GetTelemetrySettingsResponseSchema, "pylon/v1/get_telemetry_settings_response_sent");
    for (const report of [settings!.preview!, settings!.lastSentReport!]) {
      const json = JSON.stringify(proto.toWireJson(proto.TelemetryReportSchema, report));
      expect(json).not.toContain("destination");
      expect(json).not.toContain(settings!.destinationOrigin);
    }
  });

  it("reads the update notices", () => {
    const off = sample(proto.GetUpdateNoticesResponseSchema, "pylon/v1/get_update_notices_response_off").settings!;
    expect([off.updateNoticesEnabled, off.lastCheckedAt, off.latestAvailableVersion]).toEqual([false, undefined, undefined]);
    const found = sample(proto.GetUpdateNoticesResponseSchema, "pylon/v1/get_update_notices_response_advisory").settings!;
    expect([found.updateNoticesEnabled, found.latestAvailableVersion]).toEqual([true, "v1.0.1"]);
    expect(off.destinationOrigin).toBe("https://releases.example.com:8443");
    const on = sample(proto.PatchUpdateNoticesRequestSchema, "pylon/v1/patch_update_notices_request");
    expect(on.expectedDestinationRevision).toBe(off.destinationRevision);
    const stop = sample(proto.PatchUpdateNoticesRequestSchema, "pylon/v1/patch_update_notices_request_off");
    expect([stop.updateNoticesEnabled, stop.expectedDestinationRevision]).toEqual([false, undefined]);
    sample(proto.PatchUpdateNoticesResponseSchema, "pylon/v1/patch_update_notices_response");
  });
});

/** Turning on needs the current revision; anything else must not carry one. */
const checkRevision = (outcome: string, enabled: boolean | undefined, expected: string | undefined, current: string) => {
  if (enabled ? !expected : expected !== undefined) expect(outcome).toBe("refused");
  else if (enabled && expected !== current) expect(["conflict", "refused"]).toContain(outcome);
  else expect(outcome).not.toBe("conflict");
};

interface ConsentVector {
  id: string;
  before: JsonValue;
  body: JsonValue;
  outcome: string;
  consent_version: number;
}

const consent = JSON.parse(
  readFileSync(new URL("../../contract-tests/telemetry_consent.json", import.meta.url), "utf8"),
) as { requests: ConsentVector[] };

describe("telemetry consent vectors", () => {
  it.each(consent.requests)("$id", ({ before, body, outcome, consent_version }) => {
    const stored = fromJson(proto.TelemetrySettingsSchema, before);
    const req = fromJson(proto.PatchTelemetrySettingsRequestSchema, body);
    // Version 0 is written, so it can't pass for a missing one.
    expect(proto.toWireJson(proto.PatchTelemetrySettingsRequestSchema, req)).toEqual(body);
    if (outcome === "refused" || outcome === "conflict") expect(consent_version).toBe(stored.consentVersion);
    if (req.enabled && !req.consentVersion) expect(outcome).toBe("refused");
    checkRevision(outcome, req.enabled, req.expectedDestinationRevision, stored.destinationRevision);
  });

  it("refuses version 0 while telemetry is off", () => {
    const zero = consent.requests.find((v) => v.id === "off-zero")!;
    const req = fromJson(proto.PatchTelemetrySettingsRequestSchema, zero.body);
    expect([req.enabled, req.consentVersion, zero.outcome]).toEqual([true, 0, "refused"]);
  });
});

interface NoticesVector {
  id: string;
  before: JsonValue;
  body: JsonValue;
  outcome: string;
  enabled: boolean;
}

const notices = JSON.parse(
  readFileSync(new URL("../../contract-tests/update_notices_destination.json", import.meta.url), "utf8"),
) as { requests: NoticesVector[] };

describe("update notices destination vectors", () => {
  it.each(notices.requests)("$id", ({ before, body, outcome, enabled }) => {
    const stored = fromJson(proto.UpdateNoticeSettingsSchema, before);
    const req = fromJson(proto.PatchUpdateNoticesRequestSchema, body);
    // An empty revision is written, so it can't pass for a missing one.
    expect(proto.toWireJson(proto.PatchUpdateNoticesRequestSchema, req)).toEqual(body);
    if (outcome === "refused" || outcome === "conflict") expect(enabled).toBe(stored.updateNoticesEnabled);
    checkRevision(outcome, req.updateNoticesEnabled, req.expectedDestinationRevision, stored.destinationRevision);
  });
});
