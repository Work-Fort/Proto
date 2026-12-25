import type { DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  SudoApprovalAnswerFrameSchema,
  SudoApprovalErrorFrameSchema,
  SudoApprovalFinishedAckFrameSchema,
  SudoApprovalFinishedFrameSchema,
  SudoApprovalRequestFrameSchema,
  SudoApprovalResolvedFrameSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/scope/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("sudo approval socket frames", () => {
  it("round-trips a request for a command", () => {
    const request = read(SudoApprovalRequestFrameSchema, "sudo_approval_request.json");
    expect(request.type).toBe("request");
    expect(request.argv).toEqual(["systemctl", "restart", "nginx"]);
    expect(request.inlineApprove).toBe(true);
    expect(request.script).toBeUndefined();
    expect(request.createdAt?.seconds).toBe(1798171200n);
    expect(request.expiresAt).toBeUndefined();
    expect(request.notifyAgentId).toBe("agent-1");
  });

  it("round-trips a request for a script", () => {
    const request = read(SudoApprovalRequestFrameSchema, "sudo_approval_request_script.json");
    expect(request.argv).toEqual(["bash", "setup.sh", ""]);
    expect(request.script).toBe('#!/bin/bash\nset -eu\necho "héllo"\n');
    expect(request.warnings).toHaveLength(2);
    expect(request.inlineApprove).toBe(false);
    expect(request.createdAt?.seconds).toBe(1798171200n);
    expect(request.expiresAt?.seconds).toBe(1798171800n);
    expect(request.notifyAgentId).toBeUndefined();
  });

  it("keeps an empty script distinct from none", () => {
    const raw = '{"type":"request","id":"req-1","script":""}';
    expect(fromWireJsonString(SudoApprovalRequestFrameSchema, raw).script).toBe("");
  });

  it("round-trips an answer and never reads a missing decision as approve", () => {
    const answer = read(SudoApprovalAnswerFrameSchema, "sudo_approval_answer.json");
    expect([answer.type, answer.decision]).toEqual(["answer", "approve"]);
    expect(fromWireJsonString(SudoApprovalAnswerFrameSchema, '{"type":"answer","id":"req-1"}').decision).toBe("");
  });

  it("round-trips resolved and error", () => {
    const approved = read(SudoApprovalResolvedFrameSchema, "sudo_approval_resolved.json");
    expect([approved.type, approved.outcome, approved.resolvedBy]).toEqual(["resolved", "approved", "admin"]);
    const expired = read(SudoApprovalResolvedFrameSchema, "sudo_approval_expired.json");
    expect([expired.outcome, expired.resolvedBy]).toEqual(["expired", ""]);
    const error = read(SudoApprovalErrorFrameSchema, "sudo_approval_error.json");
    expect([error.type, error.code]).toEqual(["error", "already_resolved"]);
  });

  it("round-trips finished, with exit code 0 distinct from none, and its ack", () => {
    const completed = read(SudoApprovalFinishedFrameSchema, "sudo_approval_finished.json");
    expect([completed.type, completed.notifyAgentId, completed.result]).toEqual(["finished", "agent-1", "completed"]);
    expect(completed.exitCode).toBe(0);
    const notRun = read(SudoApprovalFinishedFrameSchema, "sudo_approval_finished_not_run.json");
    expect(notRun.result).toBe("not_run");
    expect(notRun.exitCode).toBeUndefined();
    const ack = read(SudoApprovalFinishedAckFrameSchema, "sudo_approval_finished_ack.json");
    expect([ack.type, ack.id]).toEqual(["finished_ack", "req-1"]);
  });
});
