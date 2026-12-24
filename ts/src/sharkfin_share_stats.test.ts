import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AttachmentShareExistsErrorSchema,
  AttachmentShareLinkSchema,
  CreateAttachmentShareRequestSchema,
  GetAttachmentShareResponseSchema,
  GetMessageStatsResponseSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}.json`, import.meta.url), "utf8");

describe("Sharkfin's file sharing and message statistics endpoints", () => {
  it.each([
    ["get_attachment_share_response", GetAttachmentShareResponseSchema],
    ["create_attachment_share_request", CreateAttachmentShareRequestSchema],
    ["attachment_share_link", AttachmentShareLinkSchema],
    ["attachment_share_exists_error", AttachmentShareExistsErrorSchema],
    ["get_message_stats_response", GetMessageStatsResponseSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's counts, which are JSON numbers", () => {
    const got = fromWireJson(GetMessageStatsResponseSchema, {
      totals: { all_time: { count: 12, previous: 7 } },
      hourly: [0, 2],
    });
    expect(got.totals?.allTime).toMatchObject({ count: 12n, previous: 7n });
    expect(got.hourly).toEqual([0n, 2n]);
  });
});
