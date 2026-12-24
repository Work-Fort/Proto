import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { ListWorkItemAttachmentsResponseSchema, toWireJson } from "./index.js";

const raw = readFileSync(
  new URL("../../samples/flow/v1/list_work_item_attachments_response.json", import.meta.url),
  "utf8",
);

describe("work item attachments", () => {
  it("round-trips a signed and an unsigned attachment", () => {
    const res = fromJsonString(ListWorkItemAttachmentsResponseSchema, raw);
    expect(toWireJson(ListWorkItemAttachmentsResponseSchema, res)).toEqual(JSON.parse(raw));
    const [signed, bare] = res.attachments;
    expect(signed?.sizeBytes).toBe(5368709120n);
    expect(signed?.url).not.toBe("");
    expect(signed?.urlExpiresAt).toBeDefined();
    expect(bare?.sharkfinAttachmentId).toBe("att_sf");
    expect(bare?.url).toBe("");
    expect(bare?.urlExpiresAt).toBeUndefined();
  });
});
