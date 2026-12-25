import type { DescMessage } from "@bufbuild/protobuf";
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  FixedJobRunSchema,
  RemoteJobDisableStatementSchema,
  SudoApprovalSignJobOffFrameSchema,
  SudoApprovalSignedFrameSchema,
  fromWireJsonString,
  toWireJson,
} from "./index.js";

/** The public key of the test vector in wire/remote_job_test.go. */
const publicKeyDer = Buffer.from("MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEeR4BAUagagvn7jUGjqiX+tp4fdIfgl15DriGN3NixUxG762yD0SUDAc8IqKT/ZuektiUwgHe6oQYrUE/4HWeHw==", "base64");

/** Reads a sample and checks that it is written back unchanged. */
const read = <D extends DescMessage>(schema: D, name: string) => {
  const raw = readFileSync(new URL(`../../samples/scope/v1/${name}`, import.meta.url), "utf8");
  const msg = fromWireJsonString(schema, raw);
  expect(toWireJson(schema, msg), name).toEqual(JSON.parse(raw));
  return msg;
};

describe("fixed jobs of another machine", () => {
  it("signs the statement that switches the job off", () => {
    const sign = read(SudoApprovalSignJobOffFrameSchema, "sudo_approval_sign_job_off.json");
    const signed = read(SudoApprovalSignedFrameSchema, "sudo_approval_signed_job_off.json");
    expect([sign.type, signed.type]).toEqual(["sign_job_off", "signed"]);
    expect(signed.id).toBe(sign.nonce);
    expect(signed.keyId).toBe(createHash("sha256").update(publicKeyDer).digest("hex"));

    const publicKey = createPublicKey({ key: publicKeyDer, format: "der", type: "spki" });
    expect(verify("sha256", signed.statement, publicKey, signed.signature)).toBe(true);

    const statement = fromWireJsonString(
      RemoteJobDisableStatementSchema,
      new TextDecoder().decode(signed.statement),
    );
    expect(statement).toEqual(read(RemoteJobDisableStatementSchema, "remote_job_disable_statement.json"));
    expect([statement.version, statement.purpose]).toEqual([1, "workfort-remote-job-disable"]);
    expect([statement.machineId, statement.jobName, statement.nonce]).toEqual([
      sign.machineId,
      sign.jobName,
      sign.nonce,
    ]);
  });

  it("reads runs that ended, still run or timed out", () => {
    const run = read(FixedJobRunSchema, "fixed_job_run.json");
    expect([run.result, run.exitCode]).toEqual(["completed", 0]);
    expect(run.inputs.map((input) => input.name)).toEqual(["service", "digest"]);

    const running = read(FixedJobRunSchema, "fixed_job_run_running.json");
    expect([running.result, running.exitCode, running.finishedAt]).toEqual(["", undefined, undefined]);

    const timedOut = read(FixedJobRunSchema, "fixed_job_run_timed_out.json");
    expect([timedOut.result, timedOut.exitCode]).toEqual(["timed_out", undefined]);
  });
});
