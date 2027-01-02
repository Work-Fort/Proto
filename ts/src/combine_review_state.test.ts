import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/combine_review_state.json", import.meta.url), "utf8"),
) as {
  states: {
    id: string;
    body: JsonValue;
    head_sha: string;
    viewed_files: string[];
    drafts: [id: string, path: string, line: number, side: string, body: string][];
  }[];
};

const schema = proto.PullRequestReviewStateSchema;

describe("pull request review state", () => {
  it.each(vectors.states)("$id", ({ body, head_sha, viewed_files, drafts }) => {
    const state = fromJson(schema, body);
    expect(state.headSha).toBe(head_sha);
    expect(state.viewedFiles).toEqual(viewed_files);
    expect(state.drafts.map((d) => [d.id, d.path, d.line, d.side, d.body])).toEqual(drafts);
    expect(proto.toWireJson(schema, state)).toEqual(body);
    expect(fromBinary(schema, toBinary(schema, state))).toEqual(state);
  });

  it("has nothing that names a user", () => {
    const fields = (s: { fields: { number: number; name: string }[] }) => s.fields.map((f) => [f.number, f.name]);
    expect(fields(schema)).toEqual([
      [1, "head_sha"],
      [2, "viewed_files"],
      [3, "drafts"],
    ]);
    expect(fields(proto.ReviewDraftCommentSchema)).toEqual([
      [1, "id"],
      [2, "path"],
      [3, "line"],
      [4, "side"],
      [5, "body"],
    ]);
  });
});
