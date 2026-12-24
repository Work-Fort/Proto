import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateBundleAssignmentRequestSchema,
  EvalPolicyRequestSchema,
  EvalPolicyResponseSchema,
  GetBundleResponseSchema,
  GetPolicyResponseSchema,
  ListBundleAssignmentsResponseSchema,
  ListBundlesResponseSchema,
  ListCapabilitiesResponseSchema,
  UpdateBundleRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/policy/v1/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("policy", () => {
  it("round-trips the JSON samples", () => {
    const samples: [DescMessage, string][] = [
      [ListCapabilitiesResponseSchema, "capabilities_bundles_unsupported.json"],
      [GetPolicyResponseSchema, "get_policy_response_bare_wildcard.json"],
      [ListBundlesResponseSchema, "list_bundles_response.json"],
      [ListBundlesResponseSchema, "list_bundles_response_editor.json"],
      [GetBundleResponseSchema, "get_bundle_response.json"],
      [UpdateBundleRequestSchema, "update_bundle_request.json"],
      [ListBundleAssignmentsResponseSchema, "list_bundle_assignments_response.json"],
      [CreateBundleAssignmentRequestSchema, "create_bundle_assignment_request.json"],
      [EvalPolicyRequestSchema, "eval_request.json"],
      [EvalPolicyResponseSchema, "eval_response.json"],
      [EvalPolicyRequestSchema, "eval_request_who_may_page.json"],
      [EvalPolicyResponseSchema, "eval_response_who_may_page.json"],
      [EvalPolicyRequestSchema, "eval_request_person.json"],
      [EvalPolicyResponseSchema, "eval_response_person.json"],
      [EvalPolicyRequestSchema, "eval_request_anywhere.json"],
      [EvalPolicyResponseSchema, "eval_response_anywhere.json"],
    ];
    for (const [schema, name] of samples) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("saves a bundle based on the revision that was read", () => {
    const got = read(GetBundleResponseSchema, "get_bundle_response.json");
    const save = read(UpdateBundleRequestSchema, "update_bundle_request.json");
    expect(got.revision).toBe(12n);
    expect(save.baseRevision).toBe(got.revision);
    const unchecked = fromWireJson(UpdateBundleRequestSchema, { name: "writer" });
    expect(unchecked.baseRevision).toBeUndefined();
    expect(toWireJson(UpdateBundleRequestSchema, unchecked)).toEqual({ name: "writer" });
  });

  it("tells the caller which bundles it may save and whether it may create one", () => {
    const list = read(ListBundlesResponseSchema, "list_bundles_response_editor.json");
    expect(list.canCreate).toBe(true);
    expect(list.bundles.map((b) => [b.privileged, b.canReplace])).toEqual([
      [false, true],
      [true, false],
    ]);
    // Left out means false.
    const reader = read(ListBundlesResponseSchema, "list_bundles_response.json");
    expect(reader.canCreate).toBe(false);
    expect(reader.bundles.some((b) => b.canReplace)).toBe(false);
  });

  it("tells an explicit false for bundle support from an older service", () => {
    const no = read(ListCapabilitiesResponseSchema, "capabilities_bundles_unsupported.json");
    expect(no.bundlesSupported).toBe(false);
    const yes = fromWireJson(ListCapabilitiesResponseSchema, { bundles_supported: true });
    expect(yes.bundlesSupported).toBe(true);
    expect(toWireJson(ListCapabilitiesResponseSchema, yes)).toEqual({ bundles_supported: true });
    const older = read(ListCapabilitiesResponseSchema, "capabilities.json");
    expect(older.bundlesSupported).toBeUndefined();
  });

  it("reads one page of who may do something", () => {
    const page = read(EvalPolicyResponseSchema, "eval_response_who_may_page.json");
    expect(page.decisions.map((d) => d.principal)).toEqual(["combine-lead", "flow-lead"]);
    expect(page.total).toBe(5);
    expect(page.nextPageToken).toBeTruthy();
  });

  it("keeps an explicit total of 0 and no next page", () => {
    const none = fromWireJson(EvalPolicyResponseSchema, { decisions: [], total: 0 });
    expect(none.total).toBe(0);
    expect(none.nextPageToken).toBeUndefined();
    expect(toWireJson(EvalPolicyResponseSchema, none)).toEqual({ total: 0 });
  });

  it("reads one decision per capability for a person", () => {
    const { capabilities } = read(ListCapabilitiesResponseSchema, "capabilities.json");
    const resp = read(EvalPolicyResponseSchema, "eval_response_person.json");
    expect(resp.permission).toBe("");
    expect(resp.total).toBeUndefined();
    expect(resp.decisions.map((d) => d.permission).sort()).toEqual(
      capabilities.map((c) => c.name).sort(),
    );
    expect(resp.decisions.some((d) => !d.allowed)).toBe(true);
  });

  it("reads the grant and assignment scopes of an anywhere answer", () => {
    expect(read(EvalPolicyRequestSchema, "eval_request_anywhere.json").anywhere).toBe(true);
    const [decision] = read(EvalPolicyResponseSchema, "eval_response_anywhere.json").decisions;
    expect(decision?.sources.map((s) => [s.grant?.scope, s.assignmentScope])).toEqual([
      [{ branch: "release/*" }, {}],
      [{}, { repo: "flow*" }],
    ]);
  });
});
