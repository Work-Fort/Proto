import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  BrowserCheckState,
  CreateBrowserCheckResponseSchema,
  GetBrowserCheckResponseSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/pylon/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [CreateBrowserCheckResponseSchema, "create_browser_check_response.json"],
  [GetBrowserCheckResponseSchema, "get_browser_check_response_passed.json"],
  [GetBrowserCheckResponseSchema, "get_browser_check_response_failed.json"],
  [GetBrowserCheckResponseSchema, "get_browser_check_response_expired.json"],
];

describe("pylon browser checks (public entry)", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("reads a new check", () => {
    const { check } = fromJsonString(CreateBrowserCheckResponseSchema, sample(cases[0][1]));
    expect(check?.state).toBe(BrowserCheckState.PENDING);
    expect(check?.failures).toEqual([]);
    expect(new URL(check!.url).hostname).toMatch(/^pylon-check-[0-9a-f]+\.localhost$/);
    expect(check!.expiresAt!.seconds - check!.createdAt!.seconds).toBe(60n);
  });

  it("reads the results", () => {
    const results = cases.slice(1).map(([, name]) => {
      const { check } = fromJsonString(GetBrowserCheckResponseSchema, sample(name));
      return [check?.state, check?.failures];
    });
    expect(results).toEqual([
      [BrowserCheckState.PASSED, []],
      [BrowserCheckState.FAILED, ["cookie_dropped"]],
      [BrowserCheckState.EXPIRED, ["not_reached"]],
    ]);
  });
});
