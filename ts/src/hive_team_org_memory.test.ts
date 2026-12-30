import {
  create,
  equals,
  fromBinary,
  fromJson,
  toBinary,
  type DescMessage,
  type JsonValue,
  type MessageShape,
} from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Caller {
  kind: "agent" | "person";
  access_state: string;
  primary: string;
  secondary: string[];
  grants: { capability: string; team: string }[];
  key_scopes: string[];
}
interface Team {
  name: string;
  memory: string;
  org_memory: string;
}
interface Doc {
  id: string;
  level: "org" | "team" | "project" | "agent";
  load: "always" | "reference" | "scaffold";
  tokens: number;
}
interface Agent {
  name: string;
  team_id: string;
  model: string;
  runtime: string;
}
interface Move {
  id: string;
  policy: boolean;
  teams: Record<string, string>;
  authority: Record<string, string[]>;
  read_before?: { team_id: string; teams: Record<string, string> };
  before: Agent;
  body: JsonValue;
  status: number;
  after: Agent;
}
interface Loaded {
  document_id: string;
  number: number;
  kind?: string;
  title?: string;
  gone?: boolean;
  purged?: boolean;
  readable?: boolean;
}
interface Answer {
  status: number;
  body?: JsonValue;
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/hive_team_org_memory.json", import.meta.url), "utf8"),
) as {
  values: { id: string; value: JsonValue; valid: boolean }[];
  readbacks: { id: string; body: JsonValue; provision: boolean }[];
  creates: { id: string; route: string; authority: string; body: JsonValue; status: number; org_memory?: string }[];
  patches: { id: string; authority: string; before: Team; body: JsonValue; status: number; after: Team }[];
  moves: Move[];
  by_id: { id: string; caller: Caller; policy: boolean; answers: Record<string, number> }[];
  loaded: { id: string; caller: Caller; documents: Loaded[]; response: JsonValue }[];
  reads: { id: string; caller: Caller; allowed: boolean }[];
  sequences: { id: string; caller: Caller; steps: { change?: Partial<Caller>; allowed: boolean }[] }[];
  surfaces: { call: string; type?: string; allowed: Answer; refused: Answer }[];
  tools: { tool: string; refused: string }[];
  provisioning: { id: string; caller: Caller; memory: string; documents: Doc[]; response: JsonValue }[];
};

/** Reads a body strictly and checks what is written after a binary trip. */
function check<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

/** Reads strictly, unlike fromWireJson: an unknown field is refused. */
function read<T extends DescMessage>(schema: T, body: JsonValue): MessageShape<T> | undefined {
  try {
    return fromJson(schema, body);
  } catch {
    return undefined;
  }
}

const valid = (s: string) => s === "full" || s === "none";

/** A reference for creating a team. */
function createTeam(route: string, authority: string, body: JsonValue): { status: number; org_memory?: string } {
  const team =
    route === "/v1/provisioning/teams"
      ? read(proto.ProvisionTeamRequestSchema, body)?.team
      : read(proto.CreateTeamRequestSchema, body);
  if (!team) return { status: 422 };
  const org_memory = team.orgMemory ?? "full";
  if (!valid(org_memory)) return { status: 422 };
  if (authority !== "fort" && authority !== "no_policy") return { status: 403 };
  return { status: 201, org_memory };
}

/** A reference for PATCH /v1/teams/{id}. */
function patchTeam(authority: string, team: Team, body: JsonValue): { status: number; after: Team } {
  const req = read(proto.PatchTeamRequestSchema, body);
  if (!req || (req.orgMemory !== undefined && !valid(req.orgMemory))) return { status: 422, after: team };
  if (!["fort", "team", "no_policy"].includes(authority)) return { status: 403, after: team };
  const after = {
    name: req.name ?? team.name,
    memory: req.memory ?? team.memory,
    org_memory: req.orgMemory ?? team.org_memory,
  };
  const widens = after.org_memory === "full" && team.org_memory !== "full";
  return widens && authority !== "fort" ? { status: 403, after: team } : { status: 200, after };
}

/** A reference for PUT /v1/agents/{id}. teams has the org_memory of each team. */
function moveAgent(v: Move, agent: Agent, teams: Record<string, string>): { status: number; after: Agent } {
  const refused = { status: 403, after: agent };
  const req = read(proto.UpdateAgentRequestSchema, v.body);
  if (!req) return { status: 422, after: agent };
  const fortWide = (capability: string) => v.authority[capability]!.includes("*");
  const may = (capability: string, team: string) =>
    !v.policy || fortWide(capability) || v.authority[capability]!.includes(team);
  const moved = req.teamId !== agent.team_id;
  if (!may("agent:manage", agent.team_id)) return refused;
  if ((moved || req.name !== agent.name) && !may("team:manage", agent.team_id)) return refused;
  if (moved && !(may("agent:manage", req.teamId) && may("team:manage", req.teamId))) return refused;
  const widens = moved && teams[agent.team_id] !== "full" && teams[req.teamId] !== "none";
  if (widens && !(v.policy && fortWide("team:manage"))) return refused;
  return { status: 200, after: { name: req.name, team_id: req.teamId, model: req.model, runtime: req.runtime } };
}

const restricted = (c: Caller) => c.kind === "agent" && c.primary !== "full";

const inScope = (c: Caller, capability: string) => c.key_scopes.length === 0 || c.key_scopes.includes(capability);

/** Whether the caller has one of the capabilities for all teams. */
const holds = (c: Caller, ...capabilities: string[]) =>
  c.grants.some((g) => g.team === "*" && capabilities.includes(g.capability) && inScope(c, g.capability));

/** A reference for reading organization memory. */
function mayRead(c: Caller): boolean {
  if (c.kind === "agent" && c.access_state !== "AGENT_ACCESS_STATE_ACTIVE") return false;
  if (holds(c, "memory:read", "agent:read", "agent:manage")) return true;
  // Every registered agent may, unless its primary team is restricted.
  return c.kind === "agent" && !restricted(c) && inScope(c, "memory:read");
}

/** What Hive answers for a document ID that doesn't exist, and so for a closed document. */
function unknownDocumentStatus(c: Caller, policy: boolean, call: string): number {
  if (!policy || call.includes("/revisions")) return 404;
  const action = call.startsWith("GET ") ? "read" : "write";
  return holds(c, `role:${action}`, `memory:${action}`) ? 404 : 403;
}

/** A reference for the documents in an AgentLoadedDocuments. */
function loadedDocuments(c: Caller, stored: Loaded[]) {
  const isOrg = (d: Loaded) => d.gone === true || d.kind === "org_memory";
  const known = stored.filter((d) => !isOrg(d) || mayRead(c));
  const shown = known.filter((d) => isOrg(d) || d.readable);
  return {
    hidden: known.length - shown.length,
    documents: shown.map((d) =>
      create(proto.LoadedDocumentSchema, {
        documentId: d.document_id,
        number: d.number,
        kind: d.kind ?? "",
        title: d.title ?? "",
        hasContent: !d.gone && !d.purged,
      }),
    ),
  };
}

/** A reference for the memory in a ProvisioningResponse. */
function provision(c: Caller, memory: string, tier: string, budget: number, all: Doc[]): proto.ProvisioningResponse {
  // Organization memory goes before anything is counted or selected.
  const docs = memory === "disabled" ? [] : all.filter((d) => d.level !== "org" || !restricted(c));
  const keep = new Set(docs.filter((d) => d.load === "always"));
  let tokens = [...keep].reduce((sum, d) => sum + d.tokens, 0);
  const dropped: string[] = [];
  if (tier !== "frontier") {
    // From the most specific level, newest first, until one doesn't fit.
    for (const level of ["agent", "project", "team", "org"]) {
      for (const d of docs.filter((d) => d.level === level && d.load === "scaffold")) {
        if (dropped.length > 0 || (budget > 0 && tokens + d.tokens > budget)) {
          dropped.push(d.id);
        } else {
          keep.add(d);
          tokens += d.tokens;
        }
      }
    }
  }
  const list = (level: Doc["level"]) =>
    docs
      .filter((d) => d.level === level && keep.has(d))
      .map((d) => ({ id: d.id, kind: level === "agent" ? "memory" : `${level}_memory`, load: d.load }));
  const count = (level: Doc["level"]) => docs.filter((d) => d.level === level && !keep.has(d)).length;
  return create(proto.ProvisioningResponseSchema, {
    agent: { id: "agt_1", teamId: "tm_testers" },
    orgMemory: list("org"),
    teamMemory: list("team"),
    projectMemory: list("project"),
    memory: list("agent"),
    referenceCounts: { org: count("org"), team: count("team"), project: count("project"), memory: count("agent") },
    tier,
    memoryBudgetTokens: BigInt(budget),
    memoryTokens: BigInt(tokens),
    scaffoldDropped: dropped.sort(),
  });
}

describe("hive team organization memory", () => {
  it("has vectors of every kind", () => {
    for (const list of Object.values(vectors)) {
      if (Array.isArray(list)) expect(list.length).toBeGreaterThan(0);
    }
  });

  it.each(vectors.values)("value $id", ({ value, valid }) => {
    const body = { org_memory: value };
    expect(createTeam("/v1/teams", "fort", body).status).toBe(valid ? 201 : 422);
    const before = { name: "testers", memory: "enabled", org_memory: "none" };
    expect(patchTeam("fort", before, body).status).toBe(valid ? 200 : 422);
  });

  it.each(vectors.readbacks)("readback $id", ({ body, provision }) => {
    const team = proto.fromWireJson(proto.TeamRecordSchema, body);
    expect(team.id === "tm_testers" && team.orgMemory === "none").toBe(provision);
    const written = proto.toWireJson(proto.TeamRecordSchema, team) as { org_memory?: string };
    expect(written.org_memory ?? "").toBe(team.orgMemory);
  });

  it.each(vectors.creates)("create $id", ({ route, authority, body, status, org_memory }) => {
    if (route === "/v1/teams") check(proto.CreateTeamRequestSchema, body);
    else check(proto.ProvisionTeamRequestSchema, body);
    expect(createTeam(route, authority, body)).toEqual(org_memory === undefined ? { status } : { status, org_memory });
  });

  it.each(vectors.patches)("patch $id", ({ authority, before, body, status, after }) => {
    check(proto.PatchTeamRequestSchema, body);
    expect(patchTeam(authority, before, body)).toEqual({ status, after });
    if (status !== 200) expect(after).toEqual(before);
  });

  it.each(vectors.moves)("move $id", (v) => {
    check(proto.UpdateAgentRequestSchema, v.body);
    expect(moveAgent(v, v.before, v.teams)).toEqual({ status: v.status, after: v.after });
    if (v.status !== 200) expect(v.after).toEqual(v.before);
    if (!v.read_before) return;
    // Deciding on what was read before the transaction goes wrong.
    const stale = { ...v.before, team_id: v.read_before.team_id };
    expect(moveAgent(v, stale, v.read_before.teams).status).not.toBe(v.status);
  });

  it.each(vectors.by_id)("by ID $id", ({ caller, policy, answers }) => {
    expect(restricted(caller) && !mayRead(caller)).toBe(true);
    expect(Object.keys(answers).length).toBe(12);
    for (const [call, status] of Object.entries(answers)) {
      expect(unknownDocumentStatus(caller, policy, call), call).toBe(status);
    }
  });

  it.each(vectors.loaded)("loaded documents $id", ({ caller, documents, response }) => {
    const want = check(proto.AgentLoadedDocumentsSchema, response);
    expect({ hidden: want.hidden, documents: want.documents }).toEqual(loadedDocuments(caller, documents));
    if (!mayRead(caller)) expect(JSON.stringify(response)).not.toMatch(/doc_org|doc_gone|Fort rule/);
  });

  it.each(vectors.reads)("read $id", ({ caller, allowed }) => {
    expect(mayRead(caller)).toBe(allowed);
  });

  it.each(vectors.sequences)("sequence $id", ({ caller, steps }) => {
    let now = caller;
    for (const { change, allowed } of steps) {
      now = { ...now, ...change };
      expect(mayRead(now)).toBe(allowed);
    }
  });

  const schemas: Record<string, DescMessage> = Object.fromEntries(
    [
      proto.DocumentRecordSchema,
      proto.ListDocumentAttachmentsResponseSchema,
      proto.ListDocumentRevisionsResponseSchema,
      proto.DocumentRevisionSchema,
      proto.SearchDocumentsResponseSchema,
      proto.ListDeletedDocumentsResponseSchema,
      proto.MemorySearchResultSchema,
      proto.MemoryCountsSchema,
      proto.MemoryReviewSchema,
      proto.AgentLoadedDocumentsSchema,
    ].map((s) => [s.typeName, s]),
  );

  it.each(vectors.surfaces)("surface $call", ({ type, allowed, refused }) => {
    expect(allowed.status).toBe(200);
    for (const { status, body } of [allowed, refused]) {
      expect(body !== undefined).toBe(status === 200 && type !== undefined);
      if (body === undefined) continue;
      expect(schemas[type!]).toBeDefined();
      for (const b of Array.isArray(body) ? body : [body]) check(schemas[type!]!, b);
    }
    expect(JSON.stringify(refused.body) ?? "").not.toMatch(/doc_org|Fort rule|org_memory|Organization|"hidden"/);
    if (type === proto.MemoryCountsSchema.typeName) {
      expect(fromJson(proto.MemoryCountsSchema, refused.body!).levels[0]).toEqual(
        create(proto.MemoryLevelCountSchema, { level: "org", access: "none" }),
      );
    }
  });

  it("covers every call and tool", () => {
    expect(new Set(vectors.surfaces.map((s) => s.call)).size).toBe(13);
    expect(Object.fromEntries(vectors.tools.map((t) => [t.tool, t.refused]))).toEqual({
      list_memory: "error",
      review_memory: "error",
      search_memory: "left_out",
      get_memory: "not_found",
      list_document_attachments: "not_found",
      get_document_attachment: "not_found",
      list_memory_revisions: "not_found",
      get_memory_revision: "not_found",
    });
  });

  it.each(vectors.provisioning)("provisioning $id", ({ caller, memory, documents, response }) => {
    const schema = proto.ProvisioningResponseSchema;
    const want = check(schema, response);
    const answer = (docs: Doc[]) => provision(caller, memory, want.tier, Number(want.memoryBudgetTokens), docs);
    expect(proto.toWireJson(schema, answer(documents))).toEqual(response);
    if (!restricted(caller)) return;
    expect(want.orgMemory).toEqual([]);
    expect(want.referenceCounts!.org).toBe(0);
    expect(JSON.stringify(response)).not.toContain("doc_o");
    // What the organization has makes no difference.
    const other = documents.map((d) => (d.level === "org" ? { ...d, tokens: d.tokens * 100 } : d));
    expect(equals(schema, answer(other), want)).toBe(true);
  });

  it("leaves out what is omitted and writes an empty value", () => {
    const write = (init: { orgMemory?: string }) =>
      proto.toWireJsonString(proto.PatchTeamRequestSchema, create(proto.PatchTeamRequestSchema, init));
    expect(write({})).toBe("{}");
    expect(write({ orgMemory: "none" })).toBe('{"org_memory":"none"}');
    // So that Hive refuses it instead of taking it for omitted.
    expect(write({ orgMemory: "" })).toBe('{"org_memory":""}');
    const team = create(proto.CreateTeamRequestSchema, { name: "qa", orgMemory: "none" });
    expect(proto.toWireJsonString(proto.CreateTeamRequestSchema, team)).toBe('{"name":"qa","org_memory":"none"}');
  });
});
