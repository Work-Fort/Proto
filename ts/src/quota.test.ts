import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { ListPoolsResponseSchema, toWireJson } from "./index.js";

const sample = readFileSync(
  new URL("../../samples/allot/v1/list_pools_response_estimated.json", import.meta.url),
  "utf8",
);

describe("quota pools", () => {
  it("round-trips the JSON sample with an estimated window", () => {
    const msg = fromJsonString(ListPoolsResponseSchema, sample);
    const windows = msg.pools.flatMap((p) => p.windows);
    expect(windows.map((w) => w.estimated)).toEqual([false, true]);
    expect(windows[1]?.remaining).toBe(75.5);
    expect(toWireJson(ListPoolsResponseSchema, msg)).toEqual(JSON.parse(sample));
  });
});
