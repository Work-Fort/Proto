import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/sharkfin_direct_upload.json", import.meta.url), "utf8"),
) as { messages: { id: string; message: keyof typeof schemas; body: JsonValue }[] };

const schemas = {
  MediaConfig: proto.MediaConfigSchema,
  InitDirectUploadRequest: proto.InitDirectUploadRequestSchema,
  InitDirectUploadResponse: proto.InitDirectUploadResponseSchema,
  CommitDirectUploadRequest: proto.CommitDirectUploadRequestSchema,
  UploadAttachmentResponse: proto.UploadAttachmentResponseSchema,
};

describe("direct uploads", () => {
  it.each(vectors.messages)("$id", ({ message, body }) => {
    const schema = schemas[message];
    const decoded = fromJson(schema, body);
    expect(proto.toWireJson(schema, decoded)).toEqual(body);
    expect(fromBinary(schema, toBinary(schema, decoded))).toEqual(decoded);
  });

  it("has the agreed fields", () => {
    const fields = (name: keyof typeof schemas) => schemas[name].fields.map((f) => [f.number, f.name]);
    expect(fields("InitDirectUploadRequest")).toEqual([
      [1, "filename"],
      [2, "declared_content_type"],
      [3, "size_bytes"],
      [4, "sha256"],
      [5, "width"],
      [6, "height"],
      [7, "duration_ms"],
    ]);
    expect(fields("InitDirectUploadResponse")).toEqual([
      [1, "upload_id"],
      [2, "upload_url"],
      [3, "method"],
      [4, "headers"],
      [5, "expires_at"],
    ]);
    expect(fields("CommitDirectUploadRequest")).toEqual([
      [1, "width"],
      [2, "height"],
      [3, "duration_ms"],
    ]);
    expect(fields("MediaConfig")).toContainEqual([10, "direct_upload"]);
  });
});
