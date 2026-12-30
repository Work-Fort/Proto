import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Answer {
  id: string;
  workers: number;
  command_ms: number;
  command_complete: boolean;
  body: JsonValue;
}

interface Reread {
  id: string;
  before: JsonValue;
  after: JsonValue;
  new_attempt_ids: string[];
}

const { answers, rereads, invalid } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_job_execution_attempts.json", import.meta.url), "utf8"),
) as { answers: Answer[]; rereads: Reread[]; invalid: { id: string; body: JsonValue }[] };

const schema = proto.ListJobExecutionAttemptsResponseSchema;
const Role = proto.JobExecutionRole;
const State = proto.JobExecutionState;
const Kind = proto.JobExecutionPhaseKind;
const Evidence = proto.JobExecutionEvidence;

/** Decodes strictly and checks that JSON and binary both keep the message. */
function decode(body: JsonValue): proto.ListJobExecutionAttemptsResponse {
  const msg = fromJson(schema, body);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  const copy = fromBinary(schema, toBinary(schema, msg));
  expect(proto.toWireJson(schema, copy)).toEqual(body);
  return copy;
}

const attempts = (id: string) => decode(answers.find((v) => v.id === id)!.body).attempts;

const phaseOf = (a: proto.JobExecutionAttempt, kind: proto.JobExecutionPhaseKind) =>
  a.phases.find((p) => p.phase === kind)!;

function phaseIsValid(p: proto.JobExecutionPhase): boolean {
  if (p.phaseId === "" || (p.durationMs ?? 0n) < 0n) return false;
  if (p.evidence !== Evidence.MEASURED && p.evidenceReason === "") return false;
  switch (p.evidence) {
    case Evidence.MEASURED:
      if (p.evidenceReason === "not_launched") {
        return p.phase === Kind.COMMAND && p.durationMs === 0n && p.startedAt === "" && p.finishedAt === "";
      }
      return p.durationMs !== undefined && p.startedAt !== "" && p.finishedAt !== "";
    case Evidence.APPROXIMATE:
      return p.durationMs !== undefined;
    case Evidence.UNKNOWN:
      return p.durationMs === undefined;
    default:
      return false;
  }
}

function attemptIsValid(a: proto.JobExecutionAttempt, jobId: string): boolean {
  if (a.attemptId === "" || a.jobId === "" || a.attempt < 1 || a.nodeId === "") return false;
  if (a.jobId !== jobId && a.headJobId !== jobId) return false;
  if (a.terminalState === State.UNSPECIFIED) return false;
  if (a.terminalState === State.RUNNING && a.finishedAt !== "") return false;
  if (a.evidence === Evidence.UNSPECIFIED) return false;
  if (a.evidence !== Evidence.MEASURED && a.evidenceReason === "") return false;
  if (a.evidence === Evidence.MEASURED && (a.startedAt === "" || a.finishedAt === "")) return false;
  if (new Set(a.phases.map((p) => p.phaseId)).size !== a.phases.length) return false;
  if (a.role === Role.HEAD) {
    return (
      a.headJobId === "" &&
      a.phases.length === 0 &&
      a.allocatedMemoryMib === undefined &&
      a.allocatedVcpus === undefined &&
      a.allocatedDeviceClasses === undefined
    );
  }
  return a.role === Role.WORKER && a.memberJobId === "" && a.phases.every(phaseIsValid);
}

/** Applies the rules of job_execution_attempts.proto. */
const isValid = (r: proto.ListJobExecutionAttemptsResponse) =>
  new Set(r.attempts.map((a) => a.attemptId)).size === r.attempts.length &&
  r.attempts.every((a) => attemptIsValid(a, r.jobId));

/** Counts the workers and adds up the known command runtime. */
function commandRuntime(r: proto.ListJobExecutionAttemptsResponse) {
  const workers = r.attempts.filter((a) => a.role === Role.WORKER);
  const commands = workers.map((a) => a.phases.filter((p) => p.phase === Kind.COMMAND));
  const ran = new Set(workers.map((a) => a.jobId));
  return {
    workers: workers.length,
    ms: Number(commands.flat().reduce((sum, p) => sum + (p.durationMs ?? 0n), 0n)),
    complete:
      r.attempts.length > 0 &&
      commands.every((c) => c.length > 0 && c.every((p) => p.durationMs !== undefined)) &&
      workers.every((a) => a.phases.every((p) => p.phase !== Kind.UNSPECIFIED)) &&
      r.attempts.every((a) => a.role !== Role.HEAD || ran.has(a.memberJobId)),
  };
}

describe("job execution attempts", () => {
  it.each(answers)("answer $id", (v) => {
    const msg = decode(v.body);
    expect(isValid(msg)).toBe(true);
    expect(commandRuntime(msg)).toEqual({
      workers: v.workers,
      ms: v.command_ms,
      complete: v.command_complete,
    });
  });

  it.each(invalid)("refuses $id", ({ body }) => {
    expect(isValid(decode(body))).toBe(false);
  });

  it("tells a known zero from an unknown duration", () => {
    const zero = phaseOf(attempts("known-zero")[0], Kind.COMMAND);
    expect(zero.durationMs).toBe(0n);
    expect(zero.evidence).toBe(Evidence.MEASURED);
    const unknown = phaseOf(attempts("unknown-duration")[0], Kind.COMMAND);
    expect(unknown.durationMs).toBeUndefined();
    expect(unknown.evidence).toBe(Evidence.UNKNOWN);
    expect(unknown.evidenceReason).not.toBe("");

    const phase = proto.JobExecutionPhaseSchema;
    const absent: JsonValue[] = [{}, { duration_ms: null }];
    for (const body of absent) {
      expect(proto.toWireJson(phase, proto.fromWireJson(phase, body))).not.toHaveProperty("duration_ms");
    }
    const present: JsonValue[] = [{ duration_ms: "0" }, { duration_ms: 0 }];
    for (const body of present) {
      expect(proto.toWireJson(phase, proto.fromWireJson(phase, body))).toEqual({ duration_ms: "0" });
    }
  });

  it.each(rereads)("keeps or mints attempt_id: $id", (v) => {
    const [before, after] = [decode(v.before), decode(v.after)];
    expect(isValid(before) && isValid(after)).toBe(true);
    const old = new Map(before.attempts.map((a) => [a.attemptId, a]));
    const identity = (a: proto.JobExecutionAttempt) => [a.jobId, a.attempt, a.nodeId, a.role, a.startedAt];
    const phases = (a: proto.JobExecutionAttempt) => a.phases.map((p) => [p.phaseId, p.phase, p.stepId]);
    const fresh: string[] = [];
    for (const a of after.attempts) {
      const b = old.get(a.attemptId);
      if (b === undefined) {
        fresh.push(a.attemptId);
        continue;
      }
      old.delete(a.attemptId);
      expect(identity(a)).toEqual(identity(b));
      expect(phases(a).slice(0, b.phases.length)).toEqual(phases(b));
    }
    expect(fresh).toEqual(v.new_attempt_ids);
    if (after.jobId === before.jobId) expect(old.size).toBe(0);
  });

  it("records a cancellation before launch as a fetch and a command of zero", () => {
    const [a] = attempts("cancelled-before-launch");
    const [fetch, command] = [phaseOf(a, Kind.FETCH), phaseOf(a, Kind.COMMAND)];
    expect(a.terminalState).toBe(State.CANCELLED);
    expect(fetch.durationMs).toBeGreaterThan(0n);
    expect(command.stepId).toBe(fetch.stepId);
    expect(command.phaseId).not.toBe(fetch.phaseId);
    expect(command.durationMs).toBe(0n);
    expect(command.startedAt).toBe("");
    expect(command.evidenceReason).toBe("not_launched");
  });

  it("never reports a missing end as zero", () => {
    const [a] = attempts("interrupted-missing-end");
    const missing = phaseOf(a, Kind.COMMAND);
    expect(a.finishedAt).toBe("");
    expect(missing.durationMs).toBeUndefined();
    expect(missing.evidence).toBe(Evidence.UNKNOWN);
    expect(missing.evidenceReason).not.toBe("");
    const derived = phaseOf(attempts("interrupted-approximate-end")[0], Kind.COMMAND);
    expect(derived.durationMs).toBeDefined();
    expect(derived.evidence).toBe(Evidence.APPROXIMATE);
    expect(derived.evidenceReason).not.toBe("");
  });

  it("links head, member and requeue without counting the head", () => {
    const [head, worker] = attempts("head-and-member");
    expect([head.role, worker.role]).toEqual([Role.HEAD, Role.WORKER]);
    expect(head.memberJobId).toBe(worker.jobId);
    expect(worker.headJobId).toBe(head.jobId);
    expect(attempts("member")).toEqual([worker]);
    const [requeued] = attempts("requeued");
    expect(requeued.retryOf).toBe("job-1");
    expect(requeued.attempt).toBe(2);
  });

  it("reads values from a newer version as unspecified", () => {
    const a = proto.fromWireJson(proto.JobExecutionAttemptSchema, {
      role: "JOB_EXECUTION_ROLE_FUTURE",
      phases: [{ phase: "JOB_EXECUTION_PHASE_KIND_FUTURE", evidence: "JOB_EXECUTION_EVIDENCE_FUTURE" }],
    });
    expect(a.role).toBe(Role.UNSPECIFIED);
    expect(a.phases[0].phase).toBe(Kind.UNSPECIFIED);
    expect(a.phases[0].evidence).toBe(Evidence.UNSPECIFIED);
  });
});
