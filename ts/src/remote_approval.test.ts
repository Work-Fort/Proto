import type { DescMessage, JsonValue } from "@bufbuild/protobuf";
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ApproveWorkItemRequestSchema,
  InstanceItemEventSchema,
  ItemGateSchema,
  ListWorkItemApprovalsResponseSchema,
  RejectWorkItemRequestSchema,
  RemoteApprovalRequestSchema,
  RemoteApprovalStatementSchema,
  SudoApprovalDeviceKeyFrameSchema,
  SudoApprovalErrorFrameSchema,
  SudoApprovalRequestFrameSchema,
  SudoApprovalSignFrameSchema,
  SudoApprovalSignedFrameSchema,
  TemplateStepSchema,
  fromWireJsonString,
  toWireJson,
  type RemoteApprovalRequest,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

const sha256Hex = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const text = (bytes: Uint8Array) => new TextDecoder().decode(bytes);

describe("remote approvals", () => {
  it("signs the statement about the exact request bytes", () => {
    const key = read(SudoApprovalDeviceKeyFrameSchema, "scope/v1/sudo_approval_device_key.json");
    const sign = read(SudoApprovalSignFrameSchema, "scope/v1/sudo_approval_sign.json");
    const signed = read(SudoApprovalSignedFrameSchema, "scope/v1/sudo_approval_signed.json");
    expect([key.type, sign.type, signed.type]).toEqual(["device_key", "sign", "signed"]);
    expect(key.keyId).toBe(sha256Hex(key.publicKey));
    expect([signed.keyId, signed.algorithm]).toEqual([key.keyId, key.algorithm]);

    const publicKey = createPublicKey({ key: Buffer.from(key.publicKey), format: "der", type: "spki" });
    expect(verify("sha256", signed.statement, publicKey, signed.signature)).toBe(true);

    const request = fromWireJsonString(RemoteApprovalRequestSchema, text(sign.request));
    const statement = fromWireJsonString(RemoteApprovalStatementSchema, text(signed.statement));
    expect(request).toEqual(read(RemoteApprovalRequestSchema, "scope/v1/remote_approval_request.json"));
    expect(statement).toEqual(read(RemoteApprovalStatementSchema, "scope/v1/remote_approval_statement.json"));
    expect(statement.requestSha256).toBe(sha256Hex(sign.request));
    expect([statement.requestId, signed.id]).toEqual([request.id, request.id]);
    expect(statement.machineId).toBe(request.machineId);
    expect([statement.version, statement.purpose]).toEqual([1, "workfort-remote-approval"]);
    expect(statement.decision).toBe(sign.decision);
  });

  it("keeps the output of a preparation step", () => {
    const remote = read(RemoteApprovalRequestSchema, "scope/v1/remote_approval_request_details.json");
    const local = read(SudoApprovalRequestFrameSchema, "scope/v1/sudo_approval_request_details.json");
    expect(remote.details).toBe("Changes:\n\t~ web: v1 -> v2 <b>\n1 to update\n");
    expect(local.details).toBe(remote.details);
    expect([remote.inlineApprove, local.inlineApprove]).toEqual([false, false]);
    expect(read(RemoteApprovalRequestSchema, "scope/v1/remote_approval_request.json").details).toBeUndefined();
  });

  it("shows the agent of a Fort that asks", () => {
    const remote = read(RemoteApprovalRequestSchema, "scope/v1/remote_approval_request_fort.json");
    const local = read(SudoApprovalRequestFrameSchema, "scope/v1/sudo_approval_request_fort.json");
    expect(remote.version).toBe(2);
    expect([remote.fortRequester?.fortName, remote.fortRequester?.principal]).toEqual(["Home Fort", "demo-lead"]);
    expect(remote.fortRequester?.leaseGeneration).toBe(7n);
    expect(local.fortRequester).toEqual(remote.fortRequester);
    expect([remote.reason, local.reason]).toEqual(["Install the <b>update</b>", "Install the <b>update</b>"]);
    expect([remote.inlineApprove, local.inlineApprove]).toEqual([false, false]);
  });

  it("reads an error without a request ID", () => {
    expect(read(SudoApprovalErrorFrameSchema, "scope/v1/sudo_approval_error_unparsed.json").id).toBe("");
  });
});

/** Why an approver that knows versions up to `known` doesn't show or sign a request. Empty: it does. */
function problem(r: RemoteApprovalRequest, known: number): string {
  if (r.version < 1 || r.version > known) return "version";
  if (known === 1) return ""; // It doesn't know the later fields.
  const f = r.fortRequester;
  if (r.version === 1 && (f || r.reason !== undefined)) return "attribution in version 1";
  if (!f) return "";
  if (!f.fortId || !f.fortName || !f.principal || !f.leaseId || !f.leaseGeneration) return "incomplete fort_requester";
  return r.inlineApprove ? "inline_approve" : "";
}

describe("remote approval versions", () => {
  const vectors = JSON.parse(
    readFileSync(new URL("../../contract-tests/scope_remote_approval_v2.json", import.meta.url), "utf8"),
  ) as {
    requests: {
      id: string;
      request: string;
      request_sha256: string;
      v1_approver: string;
      v2_approver: string;
      statement?: string;
    }[];
    frames: { id: string; body: JsonValue; inline_approve: boolean }[];
  };

  it.each(vectors.requests)("$id", ({ request, request_sha256, v1_approver, v2_approver, statement }) => {
    const r = fromWireJsonString(RemoteApprovalRequestSchema, request);
    expect(toWireJson(RemoteApprovalRequestSchema, r)).toEqual(JSON.parse(request));
    expect([problem(r, 1), problem(r, 2)]).toEqual([v1_approver, v2_approver]);
    expect(sha256Hex(new TextEncoder().encode(request))).toBe(request_sha256);
    expect(statement !== undefined).toBe(v2_approver === "");
    if (statement === undefined) return;
    const signed = fromWireJsonString(RemoteApprovalStatementSchema, statement);
    expect([signed.version, signed.requestSha256, signed.requestId]).toEqual([1, request_sha256, r.id]);
  });

  it.each(vectors.frames)("frame: $id", ({ body, inline_approve }) => {
    const frame = fromWireJsonString(SudoApprovalRequestFrameSchema, JSON.stringify(body));
    expect(toWireJson(SudoApprovalRequestFrameSchema, frame)).toEqual(body);
    expect(frame.inlineApprove && !frame.fortRequester).toBe(inline_approve);
  });
});

describe("signed decisions", () => {
  it("keeps the signature's bytes unchanged", () => {
    const approve = read(ApproveWorkItemRequestSchema, "flow/v1/approve_work_item_request_signed.json");
    expect(approve.signature?.statement).toEqual(new Uint8Array([0x00, 0xff, 0xfe, 0xfb, 0xef, 0xbe]));
    const reject = read(RejectWorkItemRequestSchema, "flow/v1/reject_work_item_request_signed.json");
    expect(reject.signature).toEqual(approve.signature);
    const { approvals } = read(ListWorkItemApprovalsResponseSchema, "flow/v1/list_work_item_approvals_response.json");
    expect(approvals[0]?.signature).toEqual(approve.signature);
    expect(approvals[1]?.signature).toBeUndefined();
  });

  it("reads the gate settings and the event hint", () => {
    const step = read(TemplateStepSchema, "flow/v1/template_step_signed_gate.json");
    expect(step.approval?.requireSignature).toBe(true);
    expect(step.approval?.allowNonApproverClose).toBe(true);
    expect(read(ItemGateSchema, "flow/v1/item_gate_signed.json").requireSignature).toBe(true);
    expect(read(ItemGateSchema, "flow/v1/item_gate_container_image.json").requireSignature).toBe(false);
    const event = read(InstanceItemEventSchema, "flow/v1/instance_item_event.json");
    expect([event.itemId, event.event]).toEqual(["wi_6450fabc", "gate.approved"]);
  });
});
