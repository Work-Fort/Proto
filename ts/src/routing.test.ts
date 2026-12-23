import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { ResolveCandidatesResponseSchema, toWireJson } from "./index.js";

const sample = readFileSync(
  new URL("../../samples/hive/v1/resolve_candidates_response.json", import.meta.url),
  "utf8",
);

describe("profile candidates", () => {
  it("round-trips the JSON sample", () => {
    const msg = fromJsonString(ResolveCandidatesResponseSchema, sample);
    expect(msg.candidates.map((c) => c.credentialShare)).toEqual(["team-main-auth", ""]);
    expect(toWireJson(ResolveCandidatesResponseSchema, msg)).toEqual(JSON.parse(sample));
  });
});
