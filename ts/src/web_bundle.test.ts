import { fromJsonString, isFieldSet, type DescMessage } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  BeginWebBundleUploadRequestSchema,
  BeginWebBundleUploadResponseSchema,
  CompleteWebBundleUploadResponseSchema,
  GetWebBundleVisibilityRequestSchema,
  GetWebBundleVisibilityResponseSchema,
  JobFinishedSchema,
  JobOutputSinkSchema,
  ListPromotedWebBundlesRequestSchema,
  ListPromotedWebBundlesResponseSchema,
  ListWebBundleBuildsResponseSchema,
  PromoteWebBundleRequestSchema,
  PromoteWebBundleResponseSchema,
  SetWebBundleVisibilityRequestSchema,
  SetWebBundleVisibilityResponseSchema,
  WebBundleChannelKind,
  WebBundleErrorSchema,
  WebBundlePromotionSchema,
  WebBundleReleaseTargetSchema,
  WorkItemGateSchema,
  fromWireJson,
  toWireJson,
  type WebBundleManifest,
} from "./index.js";

const DIGEST = "0b84c0e90dccc32642f2638cfa41ba5107ccf4ba9a813545dda6809ca6bf1ef7";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

// The canonical form defined in web_bundle.proto.
function canonical(manifest: WebBundleManifest): Buffer {
  const parts: Buffer[] = [];
  const field = (value: string | number | bigint) => {
    const bytes = Buffer.from(String(value), "utf8");
    parts.push(Buffer.from(`${bytes.length}:`), bytes, Buffer.from("\n"));
  };
  const launch = manifest.launch!;
  field("workfort.combine.v1.web-bundle");
  field(launch.entryPoint);
  field(launch.title);
  field(launch.cover);
  field(launch.controls.length);
  for (const control of launch.controls) {
    field(control.input);
    field(control.action);
  }
  // Not the default sort: that compares UTF-16 units.
  const files = [...manifest.files].sort((a, b) =>
    Buffer.compare(Buffer.from(a.path), Buffer.from(b.path)),
  );
  field(files.length);
  for (const file of files) {
    field(file.path);
    field(file.sha256);
    field(file.size);
    field(file.mediaType);
  }
  return Buffer.concat(parts);
}

describe("web bundles", () => {
  it("round-trips the JSON samples", () => {
    const samples: [DescMessage, string][] = [
      [BeginWebBundleUploadRequestSchema, "combine/v1/begin_web_bundle_upload_request.json"],
      [BeginWebBundleUploadResponseSchema, "combine/v1/begin_web_bundle_upload_response.json"],
      [CompleteWebBundleUploadResponseSchema, "combine/v1/complete_web_bundle_upload_response.json"],
      [PromoteWebBundleRequestSchema, "combine/v1/promote_web_bundle_request.json"],
      [PromoteWebBundleResponseSchema, "combine/v1/promote_web_bundle_response.json"],
      [WebBundleErrorSchema, "combine/v1/web_bundle_error_stale_revision.json"],
      [WebBundleErrorSchema, "combine/v1/web_bundle_error_job_conflict.json"],
      [WebBundleErrorSchema, "combine/v1/web_bundle_error_test_channel.json"],
      [GetWebBundleVisibilityRequestSchema, "combine/v1/get_web_bundle_visibility_request.json"],
      [GetWebBundleVisibilityResponseSchema, "combine/v1/get_web_bundle_visibility_response.json"],
      [
        GetWebBundleVisibilityResponseSchema,
        "combine/v1/get_web_bundle_visibility_response_default.json",
      ],
      [SetWebBundleVisibilityRequestSchema, "combine/v1/set_web_bundle_visibility_request.json"],
      [
        SetWebBundleVisibilityRequestSchema,
        "combine/v1/set_web_bundle_visibility_request_kind.json",
      ],
      [SetWebBundleVisibilityResponseSchema, "combine/v1/set_web_bundle_visibility_response.json"],
      [ListPromotedWebBundlesRequestSchema, "combine/v1/list_promoted_web_bundles_request.json"],
      [
        ListPromotedWebBundlesRequestSchema,
        "combine/v1/list_promoted_web_bundles_request_all_projects.json",
      ],
      [ListPromotedWebBundlesResponseSchema, "combine/v1/list_promoted_web_bundles_response.json"],
      [ListWebBundleBuildsResponseSchema, "combine/v1/list_web_bundle_builds_response.json"],
      [WorkItemGateSchema, "flow/v1/work_item_gate.json"],
      [WorkItemGateSchema, "flow/v1/work_item_gate_no_target.json"],
      [JobFinishedSchema, "nexus/v1/job_finished_sink_receipt.json"],
      [JobOutputSinkSchema, "nexus/v1/job_output_sink.json"],
    ];
    for (const [schema, name] of samples) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("computes the known digest", () => {
    const { manifest } = read(
      BeginWebBundleUploadRequestSchema,
      "combine/v1/begin_web_bundle_upload_request.json",
    );
    const bytes = canonical(manifest!);
    expect(bytes.toString("utf8")).toBe(sample("combine/v1/web_bundle_canonical.txt"));
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(DIGEST);
  });

  it("gives identical content from two commits one digest and two receipts", () => {
    const { builds } = read(
      ListWebBundleBuildsResponseSchema,
      "combine/v1/list_web_bundle_builds_response.json",
    );
    expect(builds.map((b) => b.receipt?.digest)).toEqual([DIGEST, DIGEST]);
    expect(new Set(builds.map((b) => b.receipt?.sourceSha)).size).toBe(2);
    expect(builds.map((b) => b.liveChannels)).toEqual([[], ["live", "preview"]]);
  });

  it("keeps prior revision 0 distinct from a missing one", () => {
    const { target } = read(
      PromoteWebBundleRequestSchema,
      "combine/v1/promote_web_bundle_request.json",
    );
    expect(target?.expectedPriorRevision).toBe(0n);
    const missing = fromWireJson(WebBundleReleaseTargetSchema, { channel: "live" });
    expect(isFieldSet(missing, WebBundleReleaseTargetSchema.field.expectedPriorRevision)).toBe(false);
  });

  it("carries visibility, owner and list filters", () => {
    const set = read(
      GetWebBundleVisibilityResponseSchema,
      "combine/v1/get_web_bundle_visibility_response.json",
    ).visibility;
    expect(set?.visibility).toBe("signed_in");
    expect(set?.updatedBy?.username).toBe("kaz");
    expect(set?.canChange).toBe(true);
    const untouched = read(
      GetWebBundleVisibilityResponseSchema,
      "combine/v1/get_web_bundle_visibility_response_default.json",
    ).visibility;
    expect(untouched?.visibility).toBe("team");
    expect(untouched?.updatedBy).toBeUndefined();
    expect(untouched?.updatedAt).toBeUndefined();
    expect(untouched?.canChange).toBe(false);

    const [entry] = read(
      ListPromotedWebBundlesResponseSchema,
      "combine/v1/list_promoted_web_bundles_response.json",
    ).bundles;
    expect(entry).toMatchObject({
      visibility: "signed_in",
      projectName: "Antler Dash",
      teamId: "team_moose",
      teamDisplayName: "Moose Studio",
    });

    const all = read(
      ListPromotedWebBundlesRequestSchema,
      "combine/v1/list_promoted_web_bundles_request_all_projects.json",
    );
    expect(all.allProjects).toBe(true);
    expect(all.projectIds).toEqual([]);
    expect(all.teamIds).toEqual(["team_moose", "team_elk"]);
    expect(fromWireJson(ListPromotedWebBundlesRequestSchema, {}).allProjects).toBe(false);
  });

  it("carries the kind of a channel", () => {
    const [entry] = read(
      ListPromotedWebBundlesResponseSchema,
      "combine/v1/list_promoted_web_bundles_response.json",
    ).bundles;
    expect(entry?.promotion?.kind).toBe(WebBundleChannelKind.RELEASE);
    const setting = read(
      GetWebBundleVisibilityResponseSchema,
      "combine/v1/get_web_bundle_visibility_response_default.json",
    ).visibility;
    expect(setting?.kind).toBe(WebBundleChannelKind.TEST);
    const change = read(
      SetWebBundleVisibilityRequestSchema,
      "combine/v1/set_web_bundle_visibility_request_kind.json",
    );
    expect(change.kind).toBe(WebBundleChannelKind.TEST);

    // Missing, or added later: unspecified, never release.
    const older = read(
      SetWebBundleVisibilityRequestSchema,
      "combine/v1/set_web_bundle_visibility_request.json",
    );
    expect(older.kind).toBe(WebBundleChannelKind.UNSPECIFIED);
    const later = fromWireJson(WebBundlePromotionSchema, { kind: "WEB_BUNDLE_CHANNEL_KIND_LATER" });
    expect(later.kind).toBe(WebBundleChannelKind.UNSPECIFIED);

    const refused = read(WebBundleErrorSchema, "combine/v1/web_bundle_error_test_channel.json");
    expect(refused.code).toBe("test_channel");
  });

  it("returns the existing receipt with job_conflict", () => {
    const error = read(WebBundleErrorSchema, "combine/v1/web_bundle_error_job_conflict.json");
    expect(error.code).toBe("job_conflict");
    expect(error.existingReceipt?.digest).toBe(DIGEST);
    expect(fromWireJson(WebBundleErrorSchema, { code: "x" }).existingReceipt).toBeUndefined();
  });

  it("leaves the gate target and job receipt unset when there is none", () => {
    const gate = fromWireJson(WorkItemGateSchema, { can_approve: true });
    expect(gate.canApprove).toBe(true);
    expect(gate.canReject).toBe(false);
    expect(gate.releaseTarget).toBeUndefined();
    const job = fromWireJson(JobFinishedSchema, { job_id: "job_1" });
    expect(job.sinkReceipt).toBeUndefined();
    expect(job.bundleReceipt).toBeUndefined();
    expect(JobFinishedSchema.field.sinkReceipt.number).toBe(11);
    expect(JobFinishedSchema.field.bundleReceipt.number).toBe(20);
  });
});
