import { fromBinary, fromJson, toBinary, type DescMessage, type JsonObject } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CommitWorkItemAttachmentUploadRequestSchema,
  InitWorkItemAttachmentUploadRequestSchema,
  InitWorkItemAttachmentUploadResponseSchema,
  WorkItemAttachmentSchema,
  WorkItemAttachmentUrlSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

interface Call {
  route: string;
  request: JsonObject;
  response: JsonObject;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/flow_attachment_uploads.json", import.meta.url), "utf8"),
) as {
  uploads: { id: string; init: Call; commits: Call[] }[];
  resolved_urls: { id: string; base_url: string; url: string; resolved: string }[];
};

/** Reads strictly, and checks that JSON and binary give the same message back. */
function read<Desc extends DescMessage>(schema: Desc, json: JsonObject) {
  const message = fromJson(schema, json);
  expect(toWireJson(schema, fromBinary(schema, toBinary(schema, message)))).toEqual(json);
  return message;
}

describe("direct uploads of work item files", () => {
  it.each(vectors.uploads)("$id", ({ init, commits }) => {
    const request = read(InitWorkItemAttachmentUploadRequestSchema, init.request);
    const upload = read(InitWorkItemAttachmentUploadResponseSchema, init.response);
    expect(upload.method).toBe("PUT");
    expect(new URL(upload.uploadUrl).protocol).toBe("https:");
    expect(upload.headers["Content-Length"]).toBe(request.sizeBytes.toString());
    expect(upload.expiresAt).toBeDefined();

    expect(commits).not.toEqual([]);
    const ids = commits.map(({ route, request: body, response }) => {
      expect(route).toContain(`/uploads/${upload.uploadId}/commit`);
      read(CommitWorkItemAttachmentUploadRequestSchema, body);
      const attachment = read(WorkItemAttachmentSchema, response);
      expect(attachment.sizeBytes).toBe(request.sizeBytes);
      return attachment.id;
    });
    expect(new Set(ids).size).toBe(1);
  });

  it("reads size_bytes from a number", () => {
    expect(fromWireJson(InitWorkItemAttachmentUploadRequestSchema, { size_bytes: 5368709120 }).sizeBytes).toBe(
      5368709120n,
    );
  });

  it.each(vectors.resolved_urls)("resolves a URL that is $id", ({ base_url, url, resolved }) => {
    expect(new URL(url, base_url).href).toBe(resolved);
  });

  it("marks the signed URLs debug_redact", () => {
    const redacted = [
      InitWorkItemAttachmentUploadResponseSchema,
      WorkItemAttachmentSchema,
      WorkItemAttachmentUrlSchema,
    ].flatMap((schema) => schema.fields.filter((f) => f.proto.options?.debugRedact).map((f) => f.name));
    expect(redacted).toEqual(["upload_url", "url", "download_url", "url"]);
  });
});
