import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CleanUpWebBundlesResponseSchema,
  CompareRefsResponseSchema,
  DispatchCiWorkflowRequestSchema,
  ForgeDesiredSettingsSchema,
  ForgeDiffSchema,
  ImportRepoResponseSchema,
  ListPullRequestsResponseSchema,
  ListRepoPathsResponseSchema,
  PatchUpstreamPullRequestRequestSchema,
  RepoWebhookSchema,
  SearchRevisionResponseSchema,
  SetForgeDesiredRequestSchema,
  SubmitPullRequestReviewRequestSchema,
  UpdateRepoUpstreamRequestSchema,
  UpdateRepoWebhookRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/combine/v1/${name}.json`, import.meta.url), "utf8");

describe("Combine's repository, pull request, CI, forge, upstream and webhook endpoints", () => {
  it.each([
    ["import_repo_response", ImportRepoResponseSchema],
    ["update_repo_upstream_request", UpdateRepoUpstreamRequestSchema],
    ["patch_upstream_pull_request_request", PatchUpstreamPullRequestRequestSchema],
    ["compare_refs_response", CompareRefsResponseSchema],
    ["list_repo_paths_response", ListRepoPathsResponseSchema],
    ["list_repo_paths_response_empty", ListRepoPathsResponseSchema],
    ["search_revision_response", SearchRevisionResponseSchema],
    ["search_revision_response_empty", SearchRevisionResponseSchema],
    ["search_revision_response_truncated", SearchRevisionResponseSchema],
    ["list_pull_requests_response", ListPullRequestsResponseSchema],
    ["submit_pull_request_review_request", SubmitPullRequestReviewRequestSchema],
    ["dispatch_ci_workflow_request", DispatchCiWorkflowRequestSchema],
    ["set_forge_desired_request", SetForgeDesiredRequestSchema],
    ["forge_diff", ForgeDiffSchema],
    ["repo_webhook", RepoWebhookSchema],
    ["clean_up_web_bundles_response", CleanUpWebBundlesResponseSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's number IDs", () => {
    expect(fromWireJson(RepoWebhookSchema, { id: 5, url: "u" }).id).toBe(5n);
  });

  it("reads found paths, complete or not, and no match", () => {
    const found = { ref: "main", commit_sha: "00ff", paths: ["README.md", "docs/a.md"] };
    const truncated = fromWireJson(ListRepoPathsResponseSchema, { ...found, truncated: true });
    expect(truncated).toMatchObject({ ref: "main", commitSha: "00ff", paths: found.paths, truncated: true });
    expect(toWireJson(ListRepoPathsResponseSchema, truncated)).toEqual({ ...found, truncated: true });

    const complete = fromWireJson(ListRepoPathsResponseSchema, { ...found, truncated: false });
    expect(complete.truncated).toBe(false);
    expect(toWireJson(ListRepoPathsResponseSchema, complete)).toEqual(found);

    const none = fromWireJson(ListRepoPathsResponseSchema, { ref: "main", commit_sha: "00ff", paths: [], truncated: false });
    expect(none.paths).toEqual([]);
    expect(toWireJson(ListRepoPathsResponseSchema, none)).toEqual({ ref: "main", commit_sha: "00ff" });
  });

  it("tells a search that stopped early from one without matches", () => {
    const read = (name: string) => fromJsonString(SearchRevisionResponseSchema, sample(name));
    expect(read("search_revision_response_empty")).toMatchObject({ matches: [], nextPageToken: "", truncated: false });
    expect(read("search_revision_response_truncated")).toMatchObject({ matches: [], nextPageToken: "", truncated: true });
  });

  it("keeps the exact path of a match that isn't valid UTF-8", () => {
    const [, match] = fromJsonString(SearchRevisionResponseSchema, sample("search_revision_response")).matches;
    expect(match.path).toBe("caf\ufffd.txt");
    expect(Buffer.from(match.pathBytes).toString("latin1")).toBe("caf\xe9.txt");
  });

  it("tells missing fields of a change from cleared ones", () => {
    expect(fromWireJson(UpdateRepoWebhookRequestSchema, {}).events).toBeUndefined();
    const cleared = { url: "", events: [], active: false };
    expect(toWireJson(UpdateRepoWebhookRequestSchema, fromWireJson(UpdateRepoWebhookRequestSchema, cleared))).toEqual(cleared);
  });

  it("tells rules that are not managed from no rules", () => {
    expect(fromWireJson(ForgeDesiredSettingsSchema, { branch_rules: null }).branchRules).toBeUndefined();
    expect(toWireJson(ForgeDesiredSettingsSchema, fromWireJson(ForgeDesiredSettingsSchema, { branch_rules: [] }))).toEqual({ branch_rules: [] });
  });
});
