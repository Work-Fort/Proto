import { create, toJson, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AddAdminRequestSchema,
  ApproveSubmissionRequestSchema,
  BlockPublisherRequestSchema,
  CatalogSchema,
  CreateSubmissionRequestSchema,
  DelistAppRequestSchema,
  GetAppResponseSchema,
  HealthResponseSchema,
  ListAppsResponseSchema,
  ListCategoriesResponseSchema,
  RejectSubmissionRequestSchema,
  SubmissionResponseSchema,
  TransferAppOwnerRequestSchema,
  UpdateSubmissionRequestSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a file and checks that it is written back unchanged, also without the wire helpers. */
const read = <D extends DescMessage>(schema: D, path: string) => {
  const raw = readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), path).toEqual(JSON.parse(raw));
  expect(toJson(schema, msg), path).toEqual(JSON.parse(raw));
  return msg;
};

describe("app catalog", () => {
  it.each(["samples/armory/v1/catalog.json", "wire/testdata/armory_catalog_v1.json"])("keeps %s", (path) => {
    const app = read(CatalogSchema, path).apps[0]!;
    expect(app.commands.map((c) => c.usage)).toEqual(["<title>", undefined]);
    expect(app.container?.image).toMatch(/:0\.1\.0@sha256:[0-9a-f]{64}$/);
    expect(app.container?.volumes.map((v) => [v.kind, v.required])).toEqual([
      ["data", undefined],
      ["bind", true],
      ["bind", false],
    ]);
  });

  it("writes an empty app list with alwaysEmitImplicit", () => {
    const catalog = create(CatalogSchema, { schemaVersion: 1, updatedAt: "2026-12-18T06:20:00Z" });
    expect(toJson(CatalogSchema, catalog, { useProtoFieldName: true, alwaysEmitImplicit: true })).toEqual({
      schema_version: 1,
      updated_at: "2026-12-18T06:20:00Z",
      apps: [],
    });
  });
});

describe("public API", () => {
  it("reads every response", () => {
    const list = read(ListAppsResponseSchema, "samples/armory/v1/list_apps_response.json");
    expect([list.total, list.page, list.limit]).toEqual([21, 2, 20]);
    expect(list.items[0]?.ownerLogin).toBe("example-org");
    expect(read(GetAppResponseSchema, "samples/armory/v1/get_app_response.json").app?.app?.id).toBe("example-app");
    expect(read(ListCategoriesResponseSchema, "samples/armory/v1/list_categories_response.json").categories).toHaveLength(2);
    expect(read(HealthResponseSchema, "samples/armory/v1/health_response.json").status).toBe("ok");
  });
});

describe("submissions", () => {
  it("reads every body", () => {
    const created = read(CreateSubmissionRequestSchema, "samples/armory/v1/create_submission_request.json");
    expect(created.iconSha256).toMatch(/^[0-9a-f]{64}$/);
    expect(created.app?.iconUrl).toBeUndefined();
    expect(read(UpdateSubmissionRequestSchema, "samples/armory/v1/update_submission_request.json").expectedRevision).toBe(1);
    expect(read(ApproveSubmissionRequestSchema, "samples/armory/v1/approve_submission_request.json").revision).toBe(2);
    const rejected = read(RejectSubmissionRequestSchema, "samples/armory/v1/reject_submission_request.json");
    expect([rejected.revision, rejected.reason]).toEqual([2, "The image is not public"]);
    for (const status of ["pending", "rejected"]) {
      const { submission } = read(SubmissionResponseSchema, `samples/armory/v1/submission_response_${status}.json`);
      expect([submission?.status, submission?.revision]).toEqual([status, 2]);
    }
  });
});

describe("administration", () => {
  it("reads every request", () => {
    expect(read(DelistAppRequestSchema, "samples/armory/v1/delist_app_request.json").reason).toBe("No longer maintained");
    expect(read(TransferAppOwnerRequestSchema, "samples/armory/v1/transfer_app_owner_request.json").githubUserId).toBe(583231n);
    expect(read(AddAdminRequestSchema, "samples/armory/v1/add_admin_request.json").githubUserId).toBe(583231n);
    expect(read(BlockPublisherRequestSchema, "samples/armory/v1/block_publisher_request.json").githubUserId).toBe(583231n);
  });

  it("accepts a GitHub user ID as a number, but never a login", () => {
    expect(fromWireJsonString(BlockPublisherRequestSchema, '{"github_user_id":583231}').githubUserId).toBe(583231n);
    expect(() => fromWireJsonString(BlockPublisherRequestSchema, '{"github_user_id":"example-user"}')).toThrow();
  });
});
