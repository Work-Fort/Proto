import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CloseUpstreamIssueRequestSchema,
  CommentUpstreamIssueRequestSchema,
  ListUpstreamIssuesResponseSchema,
  ReopenUpstreamIssueRequestSchema,
  UpstreamIssueCommentSchema,
  UpstreamIssueSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/combine/v1/${name}.json`, import.meta.url), "utf8");

describe("Combine's upstream issue endpoints", () => {
  it.each([
    ["list_upstream_issues_response", ListUpstreamIssuesResponseSchema],
    ["upstream_issue", UpstreamIssueSchema],
    ["upstream_issue_comment", UpstreamIssueCommentSchema],
    ["comment_upstream_issue_request", CommentUpstreamIssueRequestSchema],
    ["close_upstream_issue_request", CloseUpstreamIssueRequestSchema],
    ["reopen_upstream_issue_request", ReopenUpstreamIssueRequestSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads issue numbers sent as JSON numbers", () => {
    expect(fromWireJson(UpstreamIssueSchema, { number: 7 }).number).toBe(7n);
  });

  it("leaves closed_at absent while open", () => {
    expect(fromWireJson(UpstreamIssueSchema, { state: "open" }).closedAt).toBeUndefined();
  });
});
