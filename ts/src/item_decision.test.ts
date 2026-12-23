import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ApproveWorkItemRequestSchema,
  ItemGateSchema,
  RejectWorkItemRequestSchema,
  WorkItemSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/flow/v1/${name}`, import.meta.url), "utf8");

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const msg = fromJsonString(schema, sample(name));
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(sample(name)));
  return msg;
};

describe("work item decisions", () => {
  it("approves the subject of the gate", () => {
    const req = read(ApproveWorkItemRequestSchema, "approve_work_item_request_subject.json");
    const gate = read(ItemGateSchema, "item_gate_container_image.json");
    expect(req.subjectDigest).toBe(gate.subject?.digest);
    expect(req.commit).toBeUndefined();
    expect(req.fieldsPatch).toEqual({ window: "tonight", last_error: null });
  });

  it("approves a commit", () => {
    const req = read(ApproveWorkItemRequestSchema, "approve_work_item_request_commit.json");
    expect(req.commit).toMatch(/^[0-9a-f]{40}$/);
    expect(req.fieldsPatch).toBeUndefined();
    expect(req.transitionId).toBe("");
  });

  it("rejects", () => {
    const req = read(RejectWorkItemRequestSchema, "reject_work_item_request.json");
    expect(req.comment).not.toBe("");
  });

  it("reads the work item", () => {
    const item = read(WorkItemSchema, "work_item.json");
    expect(item.rank).toBe(2048n);
    expect(item.sharkfin?.seq).toBe(1234n);
    expect([item.canWrite, item.canComment]).toEqual([true, false]);
    expect(item.externalLinks.map((l) => l.adapter)).toEqual(["github", "flow"]);
    expect(item.fields).toEqual({ requester: "sample-lead", urgent: true });
  });

  it("reads rank as a number and keeps GET-only fields unset", () => {
    const item = fromJsonString(WorkItemSchema, '{"id":"wi_1","rank":1024}');
    expect(item.rank).toBe(1024n);
    expect(item.canWrite).toBeUndefined();
    expect(item.sharkfin).toBeUndefined();
  });
});
