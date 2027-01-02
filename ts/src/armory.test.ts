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
  GetAdminSubmissionResponseSchema,
  GetAppResponseSchema,
  HealthResponseSchema,
  ListAdminSubmissionsResponseSchema,
  ListAdminsResponseSchema,
  ListAppsResponseSchema,
  ListAuditLogResponseSchema,
  ListBlockedPublishersResponseSchema,
  ListCategoriesResponseSchema,
  ListMySubmissionsResponseSchema,
  MeResponseSchema,
  ProblemSchema,
  RejectSubmissionRequestSchema,
  SubmissionResponseSchema,
  TransferAppOwnerRequestSchema,
  UpdateSubmissionRequestSchema,
  UploadIconResponseSchema,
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
      workflows: [],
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
    expect(read(ApproveSubmissionRequestSchema, "samples/armory/v1/approve_submission_request.json").securityWaiverReason).toBeUndefined();
    expect(read(ApproveSubmissionRequestSchema, "samples/armory/v1/approve_submission_request.json").revision).toBe(2);
    const waiver = read(ApproveSubmissionRequestSchema, "samples/armory/v1/approve_submission_request_waiver.json");
    expect([waiver.revision, waiver.note, waiver.securityWaiverReason]).toEqual([1, "Welcome", "The vulnerable function is never called."]);
    const rejected = read(RejectSubmissionRequestSchema, "samples/armory/v1/reject_submission_request.json");
    expect([rejected.revision, rejected.reason]).toEqual([2, "The image is not public"]);
    for (const status of ["pending", "rejected"]) {
      const { submission } = read(SubmissionResponseSchema, `samples/armory/v1/submission_response_${status}.json`);
      expect([submission?.status, submission?.revision]).toEqual([status, 2]);
      expect([submission?.submitterGithubId, submission?.submitterGithubLogin]).toEqual([583231n, "example-user"]);
    }
    expect(read(ListMySubmissionsResponseSchema, "samples/armory/v1/list_my_submissions_response.json").items).toHaveLength(1);
    const icon = read(UploadIconResponseSchema, "samples/armory/v1/upload_icon_response.json");
    expect(icon.url).toBe(`/icons/${icon.sha256}.${icon.ext}`);
  });
});

describe("session", () => {
  it("reads a user, and an empty object as signed out", () => {
    const me = read(MeResponseSchema, "samples/armory/v1/me_response.json");
    expect([me.authenticated, me.user?.githubUserId, me.user?.isAdmin, me.user?.isBlocked]).toEqual([true, 583231n, true, false]);
    const out = read(MeResponseSchema, "samples/armory/v1/me_response_signed_out.json");
    expect([out.authenticated, out.user]).toEqual([false, undefined]);
  });
});

describe("review queue", () => {
  it("tells an update from a new app", () => {
    const list = read(ListAdminSubmissionsResponseSchema, "samples/armory/v1/list_admin_submissions_response.json");
    expect([list.total, list.page, list.limit]).toEqual([22, 1, 2]);
    expect(list.items.map((i) => [i.publishedApp?.version, i.warnings.length])).toEqual([["0.1.0", 1], [undefined, 0]]);
    const { review } = read(GetAdminSubmissionResponseSchema, "samples/armory/v1/get_admin_submission_response.json");
    expect(review?.submission?.app?.version).toBe("0.2.0");
    expect(review?.warnings[0]?.code).toBe("registry_owner_mismatch");
    expect([review?.securityScan?.status, review?.securityScan?.severityCounts?.high]).toEqual(["failed", 1]);
    expect(review?.submission?.securityScan).toEqual(review?.securityScan);
    expect(review?.submission?.app?.securityScan).toBeUndefined();
    expect(list.items[1]?.securityScan).toBeUndefined();
  });
});

describe("errors", () => {
  it("reads a problem with and without errors", () => {
    const problem = read(ProblemSchema, "samples/armory/v1/problem.json");
    expect([problem.status, problem.code, ...problem.errors.map((e) => e.location)]).toEqual([422, "invalid_app", "body.app.container.image", ""]);
    const minimal = read(ProblemSchema, "samples/armory/v1/problem_minimal.json");
    expect([minimal.detail, minimal.code, minimal.errors]).toEqual(["Sign in first", "", []]);
  });
});

describe("administration", () => {
  it("reads every request", () => {
    expect(read(DelistAppRequestSchema, "samples/armory/v1/delist_app_request.json").reason).toBe("No longer maintained");
    expect(read(TransferAppOwnerRequestSchema, "samples/armory/v1/transfer_app_owner_request.json").githubUserId).toBe(583231n);
    expect(read(AddAdminRequestSchema, "samples/armory/v1/add_admin_request.json").githubUserId).toBe(583231n);
    expect(read(BlockPublisherRequestSchema, "samples/armory/v1/block_publisher_request.json").githubUserId).toBe(583231n);
  });

  it("reads every list", () => {
    const admins = read(ListAdminsResponseSchema, "samples/armory/v1/list_admins_response.json").items;
    expect(admins.map((a) => [a.isBootstrap, a.githubLogin, a.addedByGithubId])).toEqual([
      [true, undefined, undefined],
      [false, "example-user", 1n],
    ]);
    const blocked = read(ListBlockedPublishersResponseSchema, "samples/armory/v1/list_blocked_publishers_response.json");
    expect(blocked.items[0]?.blockedByGithubId).toBe(1n);
    const log = read(ListAuditLogResponseSchema, "samples/armory/v1/list_audit_log_response.json");
    expect(log.items[0]?.details).toEqual({ reason: "No longer maintained" });
  });

  it("accepts a GitHub user ID as a number, but never a login", () => {
    expect(fromWireJsonString(BlockPublisherRequestSchema, '{"github_user_id":583231}').githubUserId).toBe(583231n);
    expect(() => fromWireJsonString(BlockPublisherRequestSchema, '{"github_user_id":"example-user"}')).toThrow();
  });
});
