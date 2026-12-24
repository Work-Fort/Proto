import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AddPolicyGroupMemberRequestSchema,
  AdminEndpointSchema,
  AdminErrorSchema,
  CreatePolicyGrantRequestSchema,
  ListAdminEndpointsResponseSchema,
  ListPolicyGrantsResponseSchema,
  ListPolicyGroupMembersResponseSchema,
  ListServiceRecordsResponseSchema,
  PolicyGrantSchema,
  PolicyGroupMemberSchema,
  ProbeServiceRequestSchema,
  ProbeServiceResponseSchema,
  PylonHealthSchema,
  ServiceRecordSchema,
  ServiceSpecSchema,
  ThemePayloadSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}.json`, import.meta.url), "utf8");

const cases: [string, DescMessage][] = [
  ["pylon/v1/service_spec", ServiceSpecSchema],
  ["pylon/v1/service_spec_minimal", ServiceSpecSchema],
  ["pylon/v1/service_record", ServiceRecordSchema],
  ["pylon/v1/list_service_records_response", ListServiceRecordsResponseSchema],
  ["pylon/v1/probe_service_request", ProbeServiceRequestSchema],
  ["pylon/v1/probe_service_response", ProbeServiceResponseSchema],
  ["pylon/v1/probe_service_response_failed", ProbeServiceResponseSchema],
  ["pylon/v1/list_policy_grants_response", ListPolicyGrantsResponseSchema],
  ["pylon/v1/create_policy_grant_request", CreatePolicyGrantRequestSchema],
  ["pylon/v1/policy_grant", PolicyGrantSchema],
  ["pylon/v1/list_policy_group_members_response", ListPolicyGroupMembersResponseSchema],
  ["pylon/v1/add_policy_group_member_request", AddPolicyGroupMemberRequestSchema],
  ["pylon/v1/policy_group_member", PolicyGroupMemberSchema],
  ["pylon/v1/create_admin_endpoint_request", AdminEndpointSchema],
  ["pylon/v1/admin_endpoint", AdminEndpointSchema],
  ["pylon/v1/list_admin_endpoints_response", ListAdminEndpointsResponseSchema],
  ["pylon/v1/admin_error", AdminErrorSchema],
  ["pylon/v1/admin_error_sign_in", AdminErrorSchema],
  ["pylon/v1/pylon_health", PylonHealthSchema],
  ["pylon/v1/pylon_health_minimal", PylonHealthSchema],
  ["common/v1/theme_payload", ThemePayloadSchema],
];

describe("Pylon's admin API, health and theme (public entry)", () => {
  it.each(cases)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads the empty and null lists Pylon writes today", () => {
    const grants = fromWireJson(ListPolicyGrantsResponseSchema, { grants: [], bootstrap_admins: [] });
    expect(grants.bootstrapAdmins).toEqual([]);
    const probe = fromWireJson(ProbeServiceResponseSchema, {
      connected: false,
      manifest: { name: "a", ws_paths: null },
    });
    expect(probe.connected).toBe(false);
    expect(probe.manifest?.wsPaths).toEqual([]);
  });
});
