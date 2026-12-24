import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  WebSearchProvidersSchema,
  WebSearchResponseSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/adjutant/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("web search", () => {
  it("reads results in rank order", () => {
    const found = read(WebSearchResponseSchema, "web_search_response.json");
    expect(found.results.map((r) => r.rank)).toEqual([1, 2]);
    expect(found.results[1]?.title).toBe("");
    expect(found.results[1]?.snippet).toBe("");
    expect(found.error).toBeUndefined();
  });

  it("tells nothing found from a failure", () => {
    const empty = read(WebSearchResponseSchema, "web_search_response_empty.json");
    expect(empty.results).toEqual([]);
    expect(empty.error).toBeUndefined();
    const failed = read(WebSearchResponseSchema, "web_search_response_error.json");
    expect(failed.query).toBe("");
    expect(failed.error?.code).toBe("usage");
  });

  it("keeps false on providers", () => {
    const { providers } = read(WebSearchProvidersSchema, "web_search_providers.json");
    expect(providers.map((p) => [p.name, p.default, p.ready])).toEqual([
      ["brave", true, true],
      ["gemini", false, false],
    ]);
    expect(providers[1]?.error?.code).toBe("key_missing");
  });
});
