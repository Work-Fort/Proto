import {
  type DescMessage,
  type JsonObject,
  type JsonValue,
  type MessageShape,
  fromBinary,
  fromJson,
  toBinary,
} from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Body {
  id: string;
  body: JsonValue;
}
interface Encoded extends Body {
  binary_hex: string;
}
interface TokenUse {
  caller: string;
  printer_id: string;
}
interface Step {
  type: string;
  job_status: string;
  status?: number;
  code?: string | null;
  ready?: boolean;
  state?: string;
  /** Decides nothing. */
  file_name?: string;
  attempt_id?: string;
  printer_job_uuid?: string;
  caller_kind?: string;
  may_reconcile?: boolean;
  outcome?: string;
  observed_printer_job_uuid?: string;
}
/** What Replicator knows when a confirmation arrives. */
interface ConfirmationState {
  now: string;
  path_job_id: string;
  caller: { kind: string; issuer: string; subject: string; may_read: boolean; may_confirm: boolean };
  challenge: {
    confirmation_token: string;
    printer_id: string;
    job_id: string;
    queue_version: number;
    connection_generation: number;
    printable_sha256: string;
    options_hash: string;
    bound_human_issuer: string;
    bound_human_subject: string;
    expires_at: string;
    state: string;
  };
  current: {
    printer_id: string;
    job_id: string;
    job_status: string;
    position: number;
    queue_version: number;
    connection_generation: number;
    printable_sha256: string;
    options_hash: string;
    fenced: boolean;
    printer: {
      link: string;
      freshness: string;
      observed_generation: number;
      state: string;
      exception_codes: number[];
    };
  };
  body: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_queue_v1.json", import.meta.url), "utf8"),
) as {
  jobs: Encoded[];
  invalid_jobs: Body[];
  statuses: { status: number; may_run: boolean; fences: boolean; in_queue: boolean }[];
  lists: Encoded[];
  page_sizes: { page_size: number; limit: number | null }[];
  page_tokens: { id: string; issued_to: TokenUse | null; sent_by: TokenUse; status: number }[];
  access: {
    callers: Record<string, { kind: string; grants: Record<string, string[]> }>;
    printers: string[];
    calls: { caller: string; call: string; printer_id: string; status: number }[];
    jobs: { job_id: string; printer_id: string; position: number; updated_at: string }[];
    lists: { caller: string; printer_id: string; page_size: number; pages: string[][] }[];
  };
  enqueues: (Body & {
    path_printer_id: string;
    /** Artifacts that exist and that the caller may read. */
    artifacts: Record<string, { kind: string; printer_id?: string }>;
    status: number;
  })[];
  reorders: (Body & {
    queue_version: number;
    waiting: string[];
    fenced: boolean;
    status: number;
    code: string | null;
  })[];
  challenges: Encoded[];
  invalid_challenges: Body[];
  confirmations: {
    base: JsonObject;
    cases: {
      id: string;
      set: Record<string, JsonValue>;
      remove?: string[];
      status: number;
      code: string | null;
    }[];
  };
  dispatches: { id: string; attempt_id: string; starts_sent: number; steps: Step[] }[];
  reconcile_requests: (Body & { path_job_id: string; printer_id: string; status: number })[];
  controls: {
    call: string;
    job_status: string;
    status: number;
    code: string | null;
    printer_write: boolean;
  }[];
  path_ids: { message: string; field: string; path_id: string; body: JsonValue; status: number }[];
  emergency_stops: {
    id: string;
    link: string;
    job_status: string | null;
    status: number;
    sent: boolean;
    job_status_after: string | null;
  }[];
  enums: Record<string, Record<string, number>>;
  fields: Record<string, string[]>;
};

const { DispatchReconciliationOutcome, JobStatus } = proto;

/** The three properties of a status. An unknown one counts as DISPATCH_UNKNOWN. */
function statusProperties(s: proto.JobStatus) {
  switch (s) {
    case JobStatus.QUEUED:
    case JobStatus.AWAITING_CONFIRMATION:
      return { may_run: false, fences: false, in_queue: true };
    case JobStatus.DISPATCHING:
    case JobStatus.PRINTING:
    case JobStatus.PAUSED:
      return { may_run: true, fences: false, in_queue: true };
    case JobStatus.COMPLETED:
    case JobStatus.FAILED:
    case JobStatus.CANCELLED:
      return { may_run: false, fences: false, in_queue: false };
    default:
      return { may_run: true, fences: true, in_queue: true };
  }
}

const isDigest = (s: string) => /^[0-9a-f]{64}$/.test(s);

/** The names that the driver in the vectors knows. */
const bedTypes = ["Textured PEI Plate", "High Temp Plate"];

function optionsProblem(o: proto.PrintOptions | undefined): string | undefined {
  if (!o) return "no options";
  if (!bedTypes.includes(o.bedType)) return "bed_type";
  if (o.slotMap.some((s) => s.tool < 0 || s.unitId < 0 || s.slotId < 0)) return "slot_map";
  if (new Set(o.slotMap.map((s) => s.tool)).size !== o.slotMap.length) return "slot_map";
  return undefined;
}

/** The rule of queue.proto that a job breaks, if any. */
function jobProblem(j: proto.PrintJob): string | undefined {
  const { may_run, in_queue } = statusProperties(j.status);
  if (!/^pjob_.+$/.test(j.jobId)) return "job_id";
  if (j.printerId === "") return "no printer_id";
  if (j.queueVersion < 1n) return "queue_version";
  if (j.status === JobStatus.UNSPECIFIED) return "no status";
  if (j.position < 0 || in_queue !== j.position > 0 || (may_run && j.position !== 1)) return "position";
  if (j.sourceArtifactId === "") return "empty source_artifact_id";
  if (j.printableArtifactId === "") return "no printable_artifact_id";
  if (!isDigest(j.printableSha256)) return "printable_sha256";
  if (!isDigest(j.optionsHash)) return "options_hash";
  if (!j.createdAt || !j.updatedAt) return "no time";
  const reasonOk =
    j.status === JobStatus.DISPATCH_UNKNOWN
      ? /^[a-z][a-z0-9_]{0,63}$/.test(j.dispatchFenceReason)
      : j.dispatchFenceReason === "";
  if (!reasonOk) return "dispatch_fence_reason";
  return optionsProblem(j.options);
}

function challengeProblem(c: proto.ConfirmationChallenge): string | undefined {
  if (c.confirmationToken === "" || c.printerId === "" || c.jobId === "") return "no token, printer or job";
  if (c.queueVersion < 1n || c.connectionGeneration < 1n) return "no version or generation";
  if (!isDigest(c.printableSha256) || !isDigest(c.optionsHash)) return "digest";
  if (c.boundHumanIssuer === "" || c.boundHumanSubject === "") return "no person";
  if (!c.expiresAt) return "no expires_at";
  return undefined;
}

function roundTrip<D extends DescMessage>(schema: D, { body, binary_hex }: Encoded): MessageShape<D> {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

describe("messages of the print queue", () => {
  it.each(vectors.jobs)("job: $id", (c) => {
    const { job } = roundTrip(proto.PrintJobResponseSchema, c);
    expect(job).toBeDefined();
    expect(job && jobProblem(job)).toBeUndefined();
  });

  it.each(vectors.invalid_jobs)("never a job: $id", ({ body }) => {
    expect(jobProblem(fromJson(proto.PrintJobSchema, body))).toBeDefined();
  });

  it.each(vectors.lists)("list: $id", (c) => {
    roundTrip(proto.ReplicatorListJobsResponseSchema, c);
  });

  it.each(vectors.challenges)("challenge: $id", (c) => {
    const { challenge } = roundTrip(proto.ConfirmationChallengeResponseSchema, c);
    expect(challenge).toBeDefined();
    expect(challenge && challengeProblem(challenge)).toBeUndefined();
  });

  it.each(vectors.invalid_challenges)("never a challenge: $id", ({ body }) => {
    expect(challengeProblem(fromJson(proto.ConfirmationChallengeSchema, body))).toBeDefined();
  });

  it.each(vectors.statuses)("status $status", ({ status, ...properties }) => {
    const job = proto.fromWireJson(proto.PrintJobSchema, { status });
    expect(statusProperties(job.status)).toEqual(properties);
  });
});

function pageLimit(size: number): number | null {
  if (size < 0 || size > 200) return null;
  return size === 0 ? 50 : size;
}

describe("access to the print queue", () => {
  const { callers, printers, calls, jobs, lists } = vectors.access;
  const may = (caller: string, permission: string, printer: string) =>
    printers.includes(printer) && (callers[caller]?.grants[printer] ?? []).includes(permission);
  const permissions: Record<string, string> = {
    list: "read",
    get: "read",
    enqueue: "enqueue",
    reorder: "reorder",
    pause: "control",
    resume: "control",
    cancel: "control",
    "confirmation-challenge": "confirm",
    "confirm-start": "confirm",
    "reconcile-dispatch": "reconcile",
    "emergency-stop": "emergency_stop",
  };
  const humanOnly = ["confirmation-challenge", "confirm-start", "reconcile-dispatch"];

  it.each(calls)("$caller: $call on $printer_id", ({ caller, call, printer_id, status }) => {
    const permission = permissions[call];
    if (!permission) throw new Error(`unknown call ${call}`);
    const allowed = may(caller, permission, printer_id);
    let want = call === "enqueue" ? 201 : 200;
    if (call === "emergency-stop" && allowed) want = 204;
    else if (!may(caller, "read", printer_id)) want = 404;
    else if (!allowed) want = 403;
    else if (humanOnly.includes(call) && callers[caller]?.kind !== "interactive_human") want = 403;
    expect(want).toBe(status);
  });

  it.each(lists)("list of $caller by $page_size", ({ caller, printer_id, page_size, pages }) => {
    const ids = jobs
      .filter((j) => j.printer_id === printer_id && may(caller, "read", printer_id))
      .sort(
        (a, b) =>
          (a.position || Infinity) - (b.position || Infinity) ||
          Date.parse(b.updated_at) - Date.parse(a.updated_at) ||
          (a.job_id < b.job_id ? -1 : 1),
      )
      .map((j) => j.job_id);
    const got: string[][] = [];
    while (ids.length > 0) got.push(ids.splice(0, pageLimit(page_size) ?? 1));
    expect(got).toEqual(pages);
  });

  it.each(vectors.page_sizes)("page_size $page_size", ({ page_size, limit }) => {
    expect(pageLimit(page_size)).toBe(limit);
  });

  it.each(vectors.page_tokens)("$id", ({ issued_to, sent_by, status }) => {
    const own = issued_to?.caller === sent_by.caller && issued_to.printer_id === sent_by.printer_id;
    expect(own ? 200 : 400).toBe(status);
  });
});

/** Reads a body as Replicator does: an unknown field is an error. */
function strictBody<D extends DescMessage>(schema: D, body: JsonValue): MessageShape<D> | undefined {
  try {
    return fromJson(schema, body);
  } catch {
    return undefined;
  }
}

const isPathId = (id: string, pathId: string) => id === "" || id === pathId;
const isKnownOutcome = (o: proto.DispatchReconciliationOutcome) =>
  o === DispatchReconciliationOutcome.RUNNING_ON_PRINTER ||
  o === DispatchReconciliationOutcome.NOT_RUNNING_CLEAR_FENCE;

describe("requests to the print queue", () => {
  it.each(vectors.enqueues)("add: $id", ({ path_printer_id, artifacts, body, status }) => {
    const answer = () => {
      const req = strictBody(proto.EnqueueJobRequestSchema, body);
      if (!req || !isPathId(req.printerId, path_printer_id)) return 400;
      if (req.printableArtifactId === "" || req.sourceArtifactId === "" || optionsProblem(req.options)) return 400;
      const file = artifacts[req.printableArtifactId];
      if (!file || (req.sourceArtifactId !== undefined && !artifacts[req.sourceArtifactId])) return 404;
      const ownPrinter = file.printer_id === undefined || file.printer_id === path_printer_id;
      return file.kind === "ARTIFACT_KIND_GCODE" && ownPrinter ? 201 : 400;
    };
    expect(answer()).toBe(status);
  });

  it.each(vectors.reorders)("reorder: $id", ({ queue_version, waiting, fenced, body, status, code }) => {
    const answer = () => {
      const req = strictBody(proto.ReorderQueueRequestSchema, body);
      if (!req || !isPathId(req.printerId, vectors.access.printers[0] ?? "")) return [400, null];
      if (req.expectedQueueVersion < 1n) return [400, null];
      if (fenced) return [409, "dispatch_unknown"];
      if (req.expectedQueueVersion !== BigInt(queue_version)) return [409, "queue_changed"];
      const same = JSON.stringify([...req.jobIds].sort()) === JSON.stringify([...waiting].sort());
      return [same ? 200 : 400, null];
    };
    expect(answer()).toEqual([status, code]);
  });

  it.each(vectors.reconcile_requests)("reconcile: $id", ({ path_job_id, printer_id, body, status }) => {
    const req = strictBody(proto.ReconcileDispatchUnknownRequestSchema, body);
    const ok =
      req !== undefined &&
      isPathId(req.jobId, path_job_id) &&
      req.printerId === printer_id &&
      isKnownOutcome(req.outcome) &&
      new TextEncoder().encode(req.note).length <= 2000 &&
      req.observedPrinterJobUuid !== "";
    expect(ok ? 200 : 400).toBe(status);
  });

  it.each(vectors.path_ids)("$message $body", ({ message, path_id, body, status }) => {
    const id = {
      CreateConfirmationChallengeRequest: () =>
        strictBody(proto.CreateConfirmationChallengeRequestSchema, body)?.jobId,
      JobControlRequest: () => strictBody(proto.JobControlRequestSchema, body)?.jobId,
      EmergencyStopRequest: () => strictBody(proto.EmergencyStopRequestSchema, body)?.printerId,
    }[message];
    if (!id) throw new Error(`unknown message ${message}`);
    const got = id();
    expect(got !== undefined && isPathId(got, path_id)).toBe(status !== 400);
  });
});

/** Decides a confirmation in the order of queue.proto. */
function confirmStart(s: ConfirmationState): [number, string | null] {
  const { caller, challenge: ch, current } = s;
  if (!caller.may_read) return [404, null];
  if (!caller.may_confirm || caller.kind !== "interactive_human") return [403, null];
  const req = strictBody(proto.ConfirmStartRequestSchema, s.body);
  if (
    !req ||
    !isPathId(req.jobId, s.path_job_id) ||
    !req.confirmationToken ||
    !req.bedClearConfirmed ||
    req.expectedQueueVersion < 1n ||
    req.expectedConnectionGeneration < 1n ||
    !req.expectedPrintableSha256 ||
    !req.expectedOptionsHash
  ) {
    return [400, null];
  }
  if (current.fenced) return [409, "dispatch_unknown"];
  if (current.job_status !== "JOB_STATUS_AWAITING_CONFIRMATION" || current.position !== 1) {
    return [409, "job_state"];
  }
  const valid =
    req.confirmationToken === ch.confirmation_token &&
    ch.state === "valid" &&
    Date.parse(s.now) < Date.parse(ch.expires_at) &&
    ch.bound_human_issuer === caller.issuer &&
    ch.bound_human_subject === caller.subject &&
    ch.job_id === s.path_job_id &&
    ch.job_id === current.job_id &&
    ch.printer_id === current.printer_id &&
    ch.queue_version === current.queue_version &&
    ch.connection_generation === current.connection_generation &&
    ch.printable_sha256 === current.printable_sha256 &&
    ch.options_hash === current.options_hash;
  if (!valid) return [409, "confirmation_invalid"];
  const expected =
    req.expectedQueueVersion === BigInt(ch.queue_version) &&
    req.expectedConnectionGeneration === BigInt(ch.connection_generation) &&
    req.expectedPrintableSha256 === ch.printable_sha256 &&
    req.expectedOptionsHash === ch.options_hash;
  if (!expected) return [409, "confirmation_stale"];
  const { printer } = current;
  const ready =
    printer.link === "LINK_PHASE_UP" &&
    printer.freshness === "OBSERVATION_FRESHNESS_FRESH" &&
    printer.observed_generation === ch.connection_generation &&
    printer.exception_codes.length === 0 &&
    ["PRINTER_STATE_IDLE", "PRINTER_STATE_COMPLETED", "PRINTER_STATE_STOPPED"].includes(printer.state);
  return ready ? [200, null] : [409, "printer_not_ready"];
}

it.each(vectors.confirmations.cases)("confirm: $id", ({ set, remove, status, code }) => {
  const root = structuredClone(vectors.confirmations.base);
  /** The object that has the last name of a dotted path, and that name. */
  const at = (path: string): [JsonObject, string] => {
    const names = path.split(".");
    const last = names.pop() ?? "";
    return [names.reduce((o, name) => o[name] as JsonObject, root), last];
  };
  for (const [path, value] of Object.entries(set)) {
    const [o, name] = at(path);
    if (!(name in o) && !path.startsWith("body.")) throw new Error(`no ${path} to set`);
    o[name] = value;
  }
  for (const path of remove ?? []) {
    const [o, name] = at(path);
    delete o[name];
  }
  expect(confirmStart(root as unknown as ConfirmationState)).toEqual([status, code]);
});

/** Follows one confirmed start. */
class Dispatch {
  status = "JOB_STATUS_AWAITING_CONFIRMATION";
  startsSent = 0;
  /** Undefined while the link is down or nothing was observed. */
  private observed: Step | undefined;

  constructor(private readonly attemptId: string) {}

  apply(e: Step): [number?, (string | null)?] {
    const dispatching = this.status === "JOB_STATUS_DISPATCHING";
    switch (e.type) {
      case "confirm":
        if (this.status === "JOB_STATUS_DISPATCH_UNKNOWN") return [409, "dispatch_unknown"];
        if (this.status !== "JOB_STATUS_AWAITING_CONFIRMATION") return [409, "job_state"];
        this.status = "JOB_STATUS_DISPATCHING";
        return [200, null];
      case "last_check":
        if (dispatching && !e.ready) this.status = "JOB_STATUS_QUEUED";
        return [];
      case "start_sent":
        this.startsSent++;
        return [];
      case "accepted":
        this.status = "JOB_STATUS_PRINTING";
        return [];
      case "refused":
        this.status = "JOB_STATUS_FAILED";
        return [];
      case "reply_lost":
      case "link_lost":
      case "restart":
      case "emergency_stop":
        if (e.type !== "emergency_stop") this.observed = undefined;
        if (dispatching) this.status = "JOB_STATUS_DISPATCH_UNKNOWN";
        return [];
      case "reconnected":
        return [];
      case "observe": {
        this.observed = e;
        // Only the identifier of this attempt says anything about it. The file
        // name, the state and the ID of some printer job don't.
        if (e.attempt_id !== this.attemptId) return [];
        const next: Record<string, string> = {
          PRINTER_STATE_PRINTING: "JOB_STATUS_PRINTING",
          PRINTER_STATE_PAUSED: "JOB_STATUS_PAUSED",
          PRINTER_STATE_COMPLETED: "JOB_STATUS_COMPLETED",
          PRINTER_STATE_ERROR: "JOB_STATUS_FAILED",
        };
        this.status = next[e.state ?? ""] ?? this.status;
        return [];
      }
      case "reconcile":
        return this.reconcile(e);
      default:
        throw new Error(`unknown step ${e.type}`);
    }
  }

  private reconcile(e: Step): [number, string | null] {
    if (!e.may_reconcile || e.caller_kind !== "interactive_human") return [403, null];
    const outcome = proto.DispatchReconciliationOutcomeSchema.values.find((v) => v.name === e.outcome)?.number;
    if (outcome === undefined || !isKnownOutcome(outcome)) return [400, null];
    if (this.status !== "JOB_STATUS_DISPATCH_UNKNOWN") return [409, "job_state"];
    if (outcome === DispatchReconciliationOutcome.NOT_RUNNING_CLEAR_FENCE) {
      this.status = "JOB_STATUS_FAILED";
      return [200, null];
    }
    const next: Record<string, string> = {
      PRINTER_STATE_PRINTING: "JOB_STATUS_PRINTING",
      PRINTER_STATE_PAUSED: "JOB_STATUS_PAUSED",
    };
    const status = next[this.observed?.state ?? ""];
    if (!status) return [409, "printer_not_ready"];
    if (e.observed_printer_job_uuid !== this.observed?.printer_job_uuid) return [409, "attempt_mismatch"];
    this.status = status;
    return [200, null];
  }
}

it.each(vectors.dispatches)("dispatch: $id", ({ attempt_id, starts_sent, steps }) => {
  const d = new Dispatch(attempt_id);
  for (const [i, e] of steps.entries()) {
    const [status, code] = d.apply(e);
    expect({ i, job_status: d.status, status, code }).toEqual({
      i,
      job_status: e.job_status,
      status: e.status,
      code: e.code,
    });
  }
  expect(d.startsSent).toBe(starts_sent);
  expect(d.startsSent).toBeLessThanOrEqual(1);
});

describe("control of a print", () => {
  const allowed: Record<string, string[]> = {
    pause: ["JOB_STATUS_PRINTING"],
    resume: ["JOB_STATUS_PAUSED"],
    cancel: [
      "JOB_STATUS_QUEUED",
      "JOB_STATUS_AWAITING_CONFIRMATION",
      "JOB_STATUS_PRINTING",
      "JOB_STATUS_PAUSED",
    ],
  };

  it.each(vectors.controls)("$call from $job_status", ({ call, job_status, status, code, printer_write }) => {
    const ok = allowed[call]?.includes(job_status) ?? false;
    const number = proto.JobStatusSchema.values.find((v) => v.name === job_status)?.number;
    const { may_run, fences } = statusProperties(number ?? JobStatus.UNSPECIFIED);
    expect(ok ? 200 : 409).toBe(status);
    expect(ok ? null : fences ? "dispatch_unknown" : "job_state").toBe(code);
    expect(ok && may_run).toBe(printer_write);
  });

  it.each(vectors.emergency_stops)("emergency stop: $id", (c) => {
    const sent = c.link === "LINK_PHASE_UP";
    let after = c.job_status;
    if (sent && after === "JOB_STATUS_DISPATCHING") after = "JOB_STATUS_DISPATCH_UNKNOWN";
    if (sent && after === "JOB_STATUS_AWAITING_CONFIRMATION") after = "JOB_STATUS_QUEUED";
    expect([sent ? 204 : 503, sent, after]).toEqual([c.status, c.sent, c.job_status_after]);
  });
});

// No request gets a field for who the caller is, and no way around the
// confirmation gets in unnoticed.
it("has only the known enums and fields in queue.proto", () => {
  const file = proto.file_workfort_replicator_v1_queue;
  expect(file.services).toEqual([]);
  expect(
    Object.fromEntries(
      file.enums.map((e) => [e.name, Object.fromEntries(e.values.map((v) => [v.name, v.number]))]),
    ),
  ).toEqual(vectors.enums);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
