import type { DescMessage } from "@bufbuild/protobuf";
import { describe, expect, it } from "vitest";

import {
  CreatePreviewRequestSchema,
  CreatePreviewResponseSchema,
  CreatePreviewTargetRequestSchema,
  CreatePreviewTargetResponseSchema,
  RedeemPreviewTicketRequestSchema,
  RedeemPreviewTicketResponseSchema,
  ServiceListSchema,
  file_workfort_pylon_v1_preview,
  fromWireJson,
  toWireJson,
} from "./index.js";

const at = "2026-12-17T08:30:00Z";
const origin = "https://pv-1.apps.example.com";
const web = {
  preview_id: "pv_1",
  origin,
  launch_url: `${origin}/.well-known/workfort/preview-launch/#example-ticket`,
  expires_at: at,
};

// The same cases as TestPreviewRoundTrip in wire/preview_test.go.
const cases: [string, DescMessage, Record<string, unknown>][] = [
  ["nexus target", CreatePreviewTargetRequestSchema, { nexus: { vm_id: "vm_1", endpoint_name: "dev" } }],
  ["local target", CreatePreviewTargetRequestSchema, { local: { endpoint_id: "ep_1" } }],
  ["target response", CreatePreviewTargetResponseSchema, { preview_ref: "pvr_1" }],
  ["relay-only request", CreatePreviewRequestSchema, { preview_ref: "pvr_1" }],
  ["relay-only response", CreatePreviewResponseSchema, { preview_id: "pv_1", expires_at: at }],
  ["web request", CreatePreviewRequestSchema, { preview_ref: "pvr_1", parent_origin: "https://fort.example.com" }],
  ["web response", CreatePreviewResponseSchema, web],
  ["redeem request", RedeemPreviewTicketRequestSchema, { ticket: "example-ticket" }],
  ["redeem response", RedeemPreviewTicketResponseSchema, { preview_id: "pv_1", expires_at: at }],
  ["origin pattern under app_domain", ServiceListSchema, { preview_origin_pattern: "https://*.apps.example.com" }],
  ["origin pattern on localhost", ServiceListSchema, { preview_origin_pattern: "http://*.localhost:8080" }],
  ["no origin pattern", ServiceListSchema, {}],
];

describe("Pylon's previews (public entry)", () => {
  it.each(cases)("round-trips %s", (_name, schema, body) => {
    expect(toWireJson(schema, fromWireJson(schema, JSON.parse(JSON.stringify(body))))).toEqual(body);
  });

  it("reads which kind of target is registered", () => {
    const read = (body: object) => fromWireJson(CreatePreviewTargetRequestSchema, JSON.parse(JSON.stringify(body)));
    expect(read({ nexus: { vm_id: "vm_1", endpoint_name: "dev" } }).target).toMatchObject({
      case: "nexus",
      value: { vmId: "vm_1", endpointName: "dev" },
    });
    expect(read({ local: { endpoint_id: "ep_1" } }).target).toMatchObject({
      case: "local",
      value: { endpointId: "ep_1" },
    });
  });

  it("reads a relay-only preview as one without an origin and launch URL", () => {
    const preview = fromWireJson(CreatePreviewResponseSchema, { preview_id: "pv_1", expires_at: at });
    expect(preview.origin).toBe("");
    expect(preview.launchUrl).toBe("");
    expect(preview.expiresAt).toBeDefined();
  });

  it("marks only launch_url and ticket as secrets", () => {
    const redacted = file_workfort_pylon_v1_preview.messages
      .flatMap((m) => m.fields.map((f) => ({ name: `${m.name}.${f.name}`, options: f.proto.options })))
      .filter((f) => f.options?.debugRedact)
      .map((f) => f.name);
    expect(redacted).toEqual(["CreatePreviewResponse.launch_url", "RedeemPreviewTicketRequest.ticket"]);
  });

  it("has no target in the viewer's request", () => {
    expect(CreatePreviewRequestSchema.fields.map((f) => f.name)).toEqual(["preview_ref", "parent_origin"]);
  });
});
