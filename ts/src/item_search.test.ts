import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  SearchWorkItemsRequestSchema,
  SearchWorkItemsResponseSchema,
  WorkItemRefSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");

/** Reads a sample and checks that it survives a round trip. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const msg = fromJsonString(schema, sample(name));
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(sample(name)));
  return msg;
};

describe("item search by gate subject", () => {
  it("round-trips the query", () => {
    const req = read(SearchWorkItemsRequestSchema, "flow/v1/search_work_items_request_subject.json");
    expect(req.needsMyAction).toBe(true);
    expect(req.subjectKind).toBe("container-image-deploy");
    expect(req.subjectAction).toEqual([
      "destination:cluster-a",
      "image:ghcr.io/work-fort/sample:v1.2.3",
    ]);
    expect(req.include).toEqual(["subject"]);
  });

  it("round-trips a row with its subject", () => {
    const res = read(SearchWorkItemsResponseSchema, "flow/v1/search_work_items_response_subject.json");
    expect(res.total).toBe(1);
    expect(res.items[0]?.subject?.kind).toBe("container-image-deploy");
    expect(res.items[0]?.subject?.digest).toMatch(/^[0-9a-f]{64}$/);
  });
});

describe("work item tags", () => {
  it("round-trips rows with and without tags", () => {
    const res = read(SearchWorkItemsResponseSchema, "flow/v1/search_work_items_response_tags.json");
    expect(res.items.map((row) => row.tags)).toEqual([["docs", "ga", "web-ui"], []]);
  });

  it("round-trips a WorkItemRef with and without tags", () => {
    const tagged = { id: "wi_1", tags: ["docs", "ga"] };
    expect(toWireJson(WorkItemRefSchema, fromWireJson(WorkItemRefSchema, tagged))).toEqual(tagged);
    const bare = fromWireJson(WorkItemRefSchema, { id: "wi_1", tags: [] });
    expect(toWireJson(WorkItemRefSchema, bare)).toEqual({ id: "wi_1" });
  });
});
