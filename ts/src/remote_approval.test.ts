import type { DescMessage } from "@bufbuild/protobuf";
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

  it("reads an error without a request ID", () => {
    expect(read(SudoApprovalErrorFrameSchema, "scope/v1/sudo_approval_error_unparsed.json").id).toBe("");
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
