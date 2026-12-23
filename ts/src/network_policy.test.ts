import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ListNetworkPoliciesResponseSchema,
  NetworkPolicyErrorSchema,
  UpdateNetworkPolicyRequestSchema,
} from "./index.js";

const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, readFileSync(new URL(`../../samples/pylon/v1/${name}`, import.meta.url), "utf8"));

describe("pylon network access policies (public entry)", () => {
  it("reads a page of policies", () => {
    const page = read(ListNetworkPoliciesResponseSchema, "list_network_policies_response.json");
    expect(page.policies.map((p) => p.name)).toEqual(["pol_data_clients", "pol_lab_networks"]);
    expect(page.policies[1].sourceCidrs).toEqual(["192.168.40.0/24", "fd00:40::/64"]);
    expect(page.nextPageToken).toBe("p2");
  });

  it("reads an update and an error", () => {
    const req = read(UpdateNetworkPolicyRequestSchema, "update_network_policy_request.json");
    expect(req.sourceCidrs).toEqual(["10.20.0.0/16", "fd00:20::/64"]);
    expect(req.baseRevision).toBe(1n);
    const err = read(NetworkPolicyErrorSchema, "network_policy_error_invalid_policy.json");
    expect([err.code, err.field]).toEqual(["invalid_policy", "policy.source_cidrs[0]"]);
  });
});
