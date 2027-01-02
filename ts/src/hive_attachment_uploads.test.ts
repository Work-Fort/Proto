import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CommitDocumentAttachmentUploadRequestSchema,
  DocumentAttachmentSchema,
  InitDocumentAttachmentUploadRequestSchema,
  InitDocumentAttachmentUploadResponseSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

interface Call {
  route: string;
  request: JsonObject;
  response: JsonObject;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_attachment_uploads.json", import.meta.url), "utf8"),
) as {
  uploads: { id: string; init: Call; sha256_verified: boolean; commits: Call[] }[];
};

/** Reads strictly, and checks that JSON and binary give the same message back. */
function read<Desc extends DescMessage>(schema: Desc, json: JsonObject) {
  const message = fromJson(schema, json);
  expect(toWireJson(schema, fromBinary(schema, toBinary(schema, message)))).toEqual(json);
  return message;
}

describe("direct uploads of document attachments", () => {
  it.each(vectors.uploads)("$id", ({ init, sha256_verified, commits }) => {
    const request = read(InitDocumentAttachmentUploadRequestSchema, init.request);
    const upload = read(InitDocumentAttachmentUploadResponseSchema, init.response);
    expect(upload.method).toBe("PUT");
    expect(new URL(upload.uploadUrl).protocol).toBe("https:");
    expect(upload.headers["Content-Length"]).toBe(request.sizeBytes.toString());
    expect(upload.expiresAt).toBeDefined();

    expect(commits).not.toEqual([]);
    for (const { route, request: body, response } of commits) {
      expect(route).toBe(`${init.route}/${upload.uploadId}/commit`);
      read(CommitDocumentAttachmentUploadRequestSchema, body);
      const attachment = read(DocumentAttachmentSchema, response);
      expect(attachment.sizeBytes).toBe(request.sizeBytes);
      expect(attachment.sha256).toBe(sha256_verified ? request.sha256 : "");
      expect(response).toEqual(commits[0]?.response);
    }
  });

  it("reads size_bytes from a number", () => {
    expect(fromWireJson(InitDocumentAttachmentUploadRequestSchema, { size_bytes: 5368709120 }).sizeBytes).toBe(
      5368709120n,
    );
  });

  it("marks only upload_url debug_redact", () => {
    const redacted = [InitDocumentAttachmentUploadRequestSchema, InitDocumentAttachmentUploadResponseSchema].flatMap(
      (schema) => schema.fields.filter((f) => f.proto.options?.debugRedact).map((f) => f.name),
    );
    expect(redacted).toEqual(["upload_url"]);
  });
});
