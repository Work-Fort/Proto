import { clone, create, equals, fromBinary, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Read {
  directory?: string;
  seq?: string;
  checkpoint?: string;
  not_found?: boolean;
  unavailable?: boolean;
}

interface Step {
  do: string;
  request: JsonValue;
  hive?: Read[];
  before_commit?: Step[];
  commit_fails?: boolean;
  policy_admin?: boolean;
  caller: string;
  service_principal: string;
  operation: string;
  team_id: string;
  project_id?: string;
  actor_allowed?: boolean;
  answer: { status: number; code?: string; body?: JsonValue; rules: JsonValue[]; revision: string };
}

interface Scenario {
  id: string;
  title: string;
  receiver: string;
  cache: string;
  manual?: { service_principal: string; operation: string; team_id: string }[];
  steps: Step[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/delegation_opt_in_v1.json", import.meta.url), "utf8"),
) as {
  operations: Record<string, string[]>;
  never_operations: string[];
  histories: { id: string; directory_epoch: string; team_ids?: string[]; digests: string[] }[];
  messages: { id: string; type: string; body: JsonValue }[];
  directories: Record<string, JsonValue>;
  checkpoints: Record<string, JsonValue>;
  scenarios: Scenario[];
};

const { ENABLED, DISABLED, SUSPENDED } = proto.SetupGrantRuleState;
const { ACTIVE, REVOKED } = proto.SetupGrantState;
const Reason = proto.SetupGrantSuspensionReason;
const Code = proto.ProvisioningErrorCode;

/** Reads a body that must not change on the wire, also after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, proto.fromWireJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

const directory = (name: string) => {
  expect(vectors.directories).toHaveProperty([name]);
  return check(proto.TeamDirectorySchema, vectors.directories[name]);
};

interface Answer {
  status: number;
  code?: proto.ProvisioningErrorCode;
  body?: JsonValue;
}

const statuses: Partial<Record<proto.ProvisioningErrorCode, number>> = {
  [Code.INVALID_CONTEXT]: 400,
  [Code.DELEGATION_DENIED]: 403,
  [Code.UNAVAILABLE]: 503,
  [Code.IDEMPOTENCY_CONFLICT]: 409,
  [Code.POLICY_REVISION_STALE]: 409,
};
const refuse = (code: proto.ProvisioningErrorCode): Answer => ({ status: statuses[code]!, code });

/** Whether a directory has all three history fields. */
const hasHistory = (d: proto.TeamDirectory) =>
  Boolean(d.directoryEpoch) && d.teamCreationWatermark !== undefined && Boolean(d.teamCreationDigest);

/** Whether the numbers and digests of a directory can't all be true. */
function contradictory(d: proto.TeamDirectory): boolean {
  const numbered = d.teams.filter((t) => t.createdSeq > 0n);
  return (
    new Set(numbered.map((t) => t.createdSeq)).size !== numbered.length ||
    numbered.some(
      (t) =>
        t.createdSeq > d.teamCreationWatermark! ||
        (t.createdSeq === d.teamCreationWatermark &&
          t.creationHistoryDigest !== "" &&
          t.creationHistoryDigest !== d.teamCreationDigest),
    )
  );
}

type HistoryPoint = Pick<proto.TeamDirectory, "directoryEpoch" | "teamCreationWatermark" | "teamCreationDigest">;

/** How a later read shows that the history was changed since an earlier one. New teams are no change. */
function rewritten(before: HistoryPoint, after: HistoryPoint): proto.SetupGrantSuspensionReason | undefined {
  if (after.directoryEpoch !== before.directoryEpoch) return Reason.EPOCH_CHANGED;
  if (after.teamCreationWatermark! < before.teamCreationWatermark!) return Reason.HISTORY_REGRESSED;
  if (after.teamCreationWatermark === before.teamCreationWatermark && after.teamCreationDigest !== before.teamCreationDigest) {
    return Reason.HISTORY_MISMATCH;
  }
  return undefined;
}

/** `again`: the tip of the checkpoint, if teams were created between the two reads. */
type Proof =
  | { suspend: proto.SetupGrantSuspensionReason }
  | { refused: proto.ProvisioningErrorCode }
  | { again: HistoryPoint }
  | "ok";

/** A model of a receiver that follows delegation_opt_in.proto, to check the vectors. */
class Receiver {
  private cache: proto.TeamDirectory;
  private reads: Read[] = [];
  private manual = new Set<string>();
  private rules: proto.SetupGrantRule[] = [];
  private grants: proto.SetupGrant[] = [];
  private replays = new Map<string, { request: string; answer: JsonValue }>();
  private revision = 0n;

  constructor(private scenario: Scenario) {
    this.cache = directory(scenario.cache);
    for (const m of scenario.manual ?? []) this.addManual(m);
  }

  private addManual(m: { service_principal: string; operation: string; team_id: string }) {
    this.manual.add(JSON.stringify([m.service_principal, m.operation, m.team_id]));
  }

  private nextRead(what: string): Read {
    const next = this.reads.shift();
    if (!next) throw new Error(`unexpected read of ${what}`);
    return next;
  }

  /** A fresh GET /v1/directory/teams; undefined when it fails. */
  private readDirectory(): proto.TeamDirectory | undefined {
    const next = this.nextRead("the directory");
    expect(next.seq).toBeUndefined();
    if (next.unavailable) return undefined;
    return (this.cache = directory(next.directory!));
  }

  /** GET .../history-checkpoint?seq=; undefined when it can't be read. */
  private readCheckpoint(seq: bigint): proto.TeamCreationCheckpoint | undefined {
    const next = this.nextRead("a checkpoint");
    expect(next.seq).toBe(String(seq));
    if (next.unavailable || next.not_found) return undefined;
    expect(vectors.checkpoints).toHaveProperty([next.checkpoint!]);
    return check(proto.TeamCreationCheckpointSchema, vectors.checkpoints[next.checkpoint!]);
  }

  private rule(principal: string, operation: string) {
    return this.rules.find((r) => r.servicePrincipal === principal && r.operation === operation);
  }

  private grant(principal: string, operation: string, teamId: string) {
    return this.grants.find((g) => g.servicePrincipal === principal && g.operation === operation && g.teamId === teamId);
  }

  /** A rule as an answer has it. */
  private shown(rule: proto.SetupGrantRule): proto.SetupGrantRule {
    const out = clone(proto.SetupGrantRuleSchema, rule);
    out.activeGrantCount = this.grants.filter(
      (g) => g.state === ACTIVE && g.servicePrincipal === rule.servicePrincipal && g.operation === rule.operation,
    ).length;
    return out;
  }

  exactNames(principal: string, operations: string[]): boolean {
    const own = vectors.operations[this.scenario.receiver];
    return principal !== "" && !principal.includes("*") && operations.length > 0 && operations.every((op) => own.includes(op));
  }

  private enable(s: Step): Answer {
    const req = check(proto.EnableSetupGrantsRequestSchema, s.request);
    if (s.policy_admin === false) return { status: 403 };
    if (!req.idempotencyKey || req.baseRevision === undefined || !this.exactNames(req.servicePrincipal, req.operations)) {
      return { status: 400 };
    }
    const request = JSON.stringify(s.request);
    const old = this.replays.get(req.idempotencyKey);
    if (old) return old.request === request ? { status: 200, body: old.answer } : refuse(Code.IDEMPOTENCY_CONFLICT);
    if (req.baseRevision !== this.revision) return refuse(Code.POLICY_REVISION_STALE);
    let cutoff: proto.SetupGrantCutoff | undefined;
    if (req.operations.some((op) => this.rule(req.servicePrincipal, op)?.state !== ENABLED)) {
      const dir = this.readDirectory();
      if (!dir || !hasHistory(dir)) return refuse(Code.UNAVAILABLE);
      cutoff = create(proto.SetupGrantCutoffSchema, {
        directoryEpoch: dir.directoryEpoch,
        optInAfterSeq: dir.teamCreationWatermark,
        cutoffDigest: dir.teamCreationDigest,
      });
    }
    this.run(s.before_commit ?? []);
    if (s.commit_fails) return { status: 500 };
    if (req.baseRevision !== this.revision) return refuse(Code.POLICY_REVISION_STALE);
    if (cutoff) this.revision++;
    const rules = req.operations.map((operation) => {
      let rule = this.rule(req.servicePrincipal, operation);
      if (!rule) {
        rule = create(proto.SetupGrantRuleSchema, { servicePrincipal: req.servicePrincipal, operation });
        this.rules.push(rule);
      }
      if (rule.state !== ENABLED) {
        rule.state = ENABLED;
        rule.suspensionReason = Reason.UNSPECIFIED;
        rule.revision = this.revision;
        rule.cutoff = clone(proto.SetupGrantCutoffSchema, cutoff!);
      }
      return this.shown(rule);
    });
    const answer = proto.toWireJson(
      proto.EnableSetupGrantsResponseSchema,
      create(proto.EnableSetupGrantsResponseSchema, { rules, revision: this.revision }),
    );
    this.replays.set(req.idempotencyKey, { request, answer });
    return { status: 200, body: answer };
  }

  private disable(s: Step): Answer {
    const req = check(proto.DisableSetupGrantsRequestSchema, s.request);
    if (!req.idempotencyKey || !this.exactNames(req.servicePrincipal, req.operations)) return { status: 400 };
    const request = JSON.stringify(s.request);
    const old = this.replays.get(req.idempotencyKey);
    if (old) return old.request === request ? { status: 200, body: old.answer } : refuse(Code.IDEMPOTENCY_CONFLICT);
    if (req.baseRevision !== undefined && req.baseRevision !== this.revision) return refuse(Code.POLICY_REVISION_STALE);
    const rules = req.operations.flatMap((op) => this.rule(req.servicePrincipal, op) ?? []);
    const on = rules.filter((r) => r.state === ENABLED || r.state === SUSPENDED);
    if (on.length > 0) this.revision++;
    for (const rule of on) {
      rule.state = DISABLED;
      rule.suspensionReason = Reason.UNSPECIFIED;
      rule.revision = this.revision;
    }
    const answer = proto.toWireJson(
      proto.DisableSetupGrantsResponseSchema,
      create(proto.DisableSetupGrantsResponseSchema, { rules: rules.map((r) => this.shown(r)), revision: this.revision }),
    );
    this.replays.set(req.idempotencyKey, { request, answer });
    return { status: 200, body: answer };
  }

  private revoke(s: Step): Answer {
    const req = check(proto.RevokeSetupGrantRequestSchema, s.request);
    const grant = this.grant(req.servicePrincipal, req.operation, req.teamId);
    if (!grant) return { status: 404 };
    grant.state = REVOKED;
    const schema = proto.RevokeSetupGrantResponseSchema;
    return { status: 200, body: proto.toWireJson(schema, create(schema, { grant })) };
  }

  private bulkRevoke(s: Step): Answer {
    const req = check(proto.BulkRevokeSetupGrantsRequestSchema, s.request);
    if (!this.exactNames(req.servicePrincipal, req.operations) || req.allTeams === req.teamIds.length > 0) {
      return { status: 400 };
    }
    const hit = this.grants.filter(
      (g) =>
        g.state === ACTIVE &&
        g.servicePrincipal === req.servicePrincipal &&
        req.operations.includes(g.operation) &&
        (req.allTeams || req.teamIds.includes(g.teamId)),
    );
    for (const g of hit) g.state = REVOKED;
    const schema = proto.BulkRevokeSetupGrantsResponseSchema;
    return { status: 200, body: proto.toWireJson(schema, create(schema, { revokedCount: hit.length })) };
  }

  private listGrants(s: Step): Answer {
    const req = check(proto.ListSetupGrantsRequestSchema, s.request);
    const order = (g: proto.SetupGrant) => [g.servicePrincipal, g.operation, g.teamId].join("\n");
    const grants = this.grants
      .filter(
        (g) =>
          (g.state === ACTIVE || req.includeRevoked) &&
          (!req.servicePrincipal || req.servicePrincipal === g.servicePrincipal) &&
          (!req.operation || req.operation === g.operation) &&
          (!req.teamId || req.teamId === g.teamId),
      )
      .sort((a, b) => (order(a) < order(b) ? -1 : 1));
    const schema = proto.ListSetupGrantsResponseSchema;
    return { status: 200, body: proto.toWireJson(schema, create(schema, { grants })) };
  }

  /** Steps 2 to 6 of "Issuing a grant" against one directory. */
  private prove(dir: proto.TeamDirectory, cutoff: proto.SetupGrantCutoff, teamId: string): Proof {
    const seq = cutoff.optInAfterSeq!;
    if (!hasHistory(dir) || contradictory(dir)) return { refused: Code.DELEGATION_DENIED };
    if (dir.directoryEpoch !== cutoff.directoryEpoch) return { suspend: Reason.EPOCH_CHANGED };
    if (dir.teamCreationWatermark! < seq) return { suspend: Reason.HISTORY_REGRESSED };
    const boundary = dir.teams.find((t) => seq > 0n && t.createdSeq === seq);
    let digest: string;
    if (dir.teamCreationWatermark === seq) {
      digest = dir.teamCreationDigest!;
    } else if (boundary) {
      digest = boundary.creationHistoryDigest;
    } else {
      const point = this.readCheckpoint(seq);
      if (!point) return { refused: Code.UNAVAILABLE };
      if (!point.directoryEpoch || !point.historyDigest || !point.teamCreationDigest || point.seq !== seq) {
        return { refused: Code.DELEGATION_DENIED };
      }
      const why = rewritten(dir, point);
      if (why) return { suspend: why };
      if (point.historyDigest === cutoff.cutoffDigest && point.teamCreationWatermark > dir.teamCreationWatermark!) {
        return { again: point };
      }
      digest = point.historyDigest;
    }
    if (!digest) return { refused: Code.DELEGATION_DENIED };
    if (digest !== cutoff.cutoffDigest) return { suspend: Reason.HISTORY_MISMATCH };
    const team = dir.teams.find((t) => t.id === teamId);
    if (!team?.createdSeq || !team.creationHistoryDigest || team.createdSeq <= seq) {
      return { refused: Code.DELEGATION_DENIED };
    }
    return "ok";
  }

  private call(s: Step): Answer {
    if (!s.team_id) return refuse(Code.INVALID_CONTEXT);
    const denied = refuse(Code.DELEGATION_DENIED);
    const own = (principal: string, operation: string) => principal === s.caller && operation === s.operation;
    const path =
      this.rule(s.caller, s.operation)?.state === ENABLED ||
      this.grants.some((g) => g.state === ACTIVE && own(g.servicePrincipal, g.operation)) ||
      [...this.manual].some((k) => own(...(JSON.parse(k) as [string, string])));
    if (!path) return denied;

    const has = (t: proto.DirectoryTeam) => t.projects.some((p) => p.id === s.project_id);
    const known = (d: proto.TeamDirectory) =>
      d.teams.some((t) => t.id === s.team_id) && (!s.project_id || d.teams.some(has));
    const permitted = (d: proto.TeamDirectory) =>
      !d.teams.some((t) => t.id !== s.team_id && has(t)) && s.actor_allowed !== false;

    // A directory that was read for this call.
    let fresh: proto.TeamDirectory | undefined;
    const hive = this.scenario.receiver === "hive";
    const missing = hive ? denied : refuse(Code.UNAVAILABLE);
    if (hive || !known(this.cache)) {
      fresh = this.readDirectory();
      if (!fresh) return missing;
    }
    if (!known(this.cache)) return missing;
    if (!permitted(this.cache)) return denied;
    const grant = () => this.grant(s.caller, s.operation, s.team_id);
    if (this.manual.has(JSON.stringify([s.caller, s.operation, s.team_id])) || grant()?.state === ACTIVE) {
      return { status: 200 };
    }
    let rule = this.rule(s.caller, s.operation);
    if (grant() || rule?.state !== ENABLED) return denied;
    const cutoff = clone(proto.SetupGrantCutoffSchema, rule.cutoff!);

    let proof: Proof = "ok";
    // Every tip that this call has read, of directories and checkpoints, oldest first.
    const seen: HistoryPoint[] = [];
    for (let attempt = 0; attempt < 2; attempt++) {
      if (attempt > 0 || !fresh) {
        fresh = this.readDirectory();
        if (!fresh || !known(fresh)) return missing;
        if (!permitted(fresh)) return denied;
        const now = fresh;
        const why = hasHistory(now) ? seen.map((before) => rewritten(before, now)).find(Boolean) : undefined;
        if (why) {
          proof = { suspend: why };
          break;
        }
      }
      proof = this.prove(fresh, cutoff, s.team_id);
      if (typeof proof !== "object" || !("again" in proof)) break;
      seen.push(fresh, proof.again);
    }
    if (typeof proof === "object" && "again" in proof) return missing;
    if (typeof proof === "object" && "refused" in proof) return refuse(proof.refused);

    // The transaction: the rule must still be the one that was checked.
    this.run(s.before_commit ?? []);
    rule = this.rule(s.caller, s.operation);
    if (rule?.state !== ENABLED || !equals(proto.SetupGrantCutoffSchema, rule.cutoff!, cutoff)) return denied;
    if (typeof proof === "object") {
      rule.state = SUSPENDED;
      rule.suspensionReason = proof.suspend;
      rule.revision = ++this.revision;
      return denied;
    }
    const now = grant();
    if (now) return now.state === ACTIVE ? { status: 200 } : denied;
    this.grants.push(
      create(proto.SetupGrantSchema, {
        servicePrincipal: s.caller,
        operation: s.operation,
        teamId: s.team_id,
        state: ACTIVE,
        ruleRevision: rule.revision,
      }),
    );
    return { status: 200 };
  }

  /** Keeps only what the messages can hold. */
  private restart() {
    const trip = <T extends DescMessage>(schema: T, m: MessageShape<T>) => fromBinary(schema, toBinary(schema, m));
    this.rules = this.rules.map((r) => trip(proto.SetupGrantRuleSchema, r));
    this.grants = this.grants.map((g) => trip(proto.SetupGrantSchema, g));
  }

  private answer(s: Step): Answer {
    switch (s.do) {
      case "enable":
        return this.enable(s);
      case "disable":
        return this.disable(s);
      case "revoke":
        return this.revoke(s);
      case "bulk_revoke":
        return this.bulkRevoke(s);
      case "list_grants":
        return this.listGrants(s);
      case "call":
        return this.call(s);
    }
    throw new Error(`unknown step ${s.do}`);
  }

  run(steps: Step[] = this.scenario.steps) {
    const outer = this.reads;
    steps.forEach((s, i) => {
      const where = `step ${i + 1} (${s.do} ${s.team_id ?? ""})`;
      if (s.do === "grant_by_hand") return this.addManual(s);
      if (s.do === "restart") return this.restart();
      if (s.do === "list_rules") {
        const schema = proto.ListSetupGrantRulesResponseSchema;
        const rules = this.rules.map((r) => this.shown(r));
        const { rules: want, revision } = s.answer;
        expect(proto.toWireJson(schema, create(schema, { rules, revision: this.revision })), where).toEqual(
          want.length > 0 ? { rules: want, revision } : { revision },
        );
        return;
      }
      this.reads = [...(s.hive ?? [])];
      const { status, code, body } = this.answer(s);
      expect({ status, code: code && `PROVISIONING_ERROR_CODE_${Code[code]}`, body }, where).toEqual(s.answer);
      expect(this.reads, `${where}: reads of Hive that are missing`).toEqual([]);
    });
    this.reads = outer;
  }
}

describe("delegation opt-in vectors", () => {
  it.each(vectors.scenarios)("$id: $title", (scenario) => {
    new Receiver(scenario).run();
  });

  // Disabling automatic setup grants stops new grants only. Issued grants stay
  // visible and work, also after a restart, until they are revoked, one at a time
  // or in bulk. A retry can't bring them back, and permissions given by hand
  // never change.
  it.each([
    ["disable-keeps-issued-grants", "revoke"],
    ["disable-keeps-issued-grants-until-bulk-revoke", "bulk_revoke"],
  ])("TestDisableAutoSetupKeepsIssuedGrants: %s", (id, revocation) => {
    const scenario = vectors.scenarios.find((s) => s.id === id)!;
    const seen = scenario.steps.map((s) => (s.do === "call" ? String(s.answer.status) : s.do));
    // What the scenario must show, in order.
    let at = -1;
    for (const part of ["200", "disable", "restart", "200", revocation, "403", "restart", "403", "200"]) {
      at = seen.indexOf(part, at + 1);
      expect(at, part).toBeGreaterThanOrEqual(0);
    }
    expect(scenario.manual).not.toHaveLength(0);
    new Receiver(scenario).run();
  });

  it("gives each operation to one receiver", () => {
    const all = Object.values(vectors.operations).flat();
    expect(all).toHaveLength(2 + 9 + 3 + 7);
    expect(new Set(all).size).toBe(all.length);
    for (const [name, own] of Object.entries(vectors.operations)) {
      const receiver = new Receiver({ id: "", title: "", receiver: name, cache: "empty", steps: [] });
      for (const op of [...all, ...vectors.never_operations]) {
        expect(receiver.exactNames("service-flow", [op]), `${name} ${op}`).toBe(own.includes(op));
      }
    }
  });

  it.each(vectors.histories)("history $id", ({ directory_epoch, team_ids = [], digests }) => {
    const hash = (s: string) => createHash("sha256").update(s).digest("hex");
    const got = [hash(`workfort-hive-team-history-v1:${directory_epoch}:0`)];
    team_ids.forEach((id, i) => got.push(hash(`${got[i]}:${i + 1}:${id}`)));
    expect(got).toEqual(digests);
  });

  it.each(vectors.messages)("message $id", ({ type, body }) => {
    const schema = (proto as unknown as Record<string, DescMessage>)[`${type.split(".").pop()}Schema`];
    expect(schema.typeName).toBe(type);
    check(schema, body);
  });

  it.each(Object.keys(vectors.directories))("directory %s", (name) => {
    directory(name);
  });

  it.each(Object.entries(vectors.checkpoints))("checkpoint %s", (_, body) => {
    check(proto.TeamCreationCheckpointSchema, body);
  });

  it("keeps a watermark and a cutoff of 0 apart from missing ones", () => {
    expect(directory("empty").teamCreationWatermark).toBe(0n);
    expect(directory("older-hive-empty").teamCreationWatermark).toBeUndefined();
    const schema = proto.SetupGrantCutoffSchema;
    expect(proto.toWireJson(schema, create(schema, { optInAfterSeq: 0n }))).toEqual({ opt_in_after_seq: "0" });
  });
});
