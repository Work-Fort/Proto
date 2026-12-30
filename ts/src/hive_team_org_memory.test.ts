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
  if (authority !== "fort") return { status: 403 };
  return { status: 201, org_memory };
}

/** A reference for PATCH /v1/teams/{id}. */
function patchTeam(authority: string, team: Team, body: JsonValue): { status: number; after: Team } {
  const req = read(proto.PatchTeamRequestSchema, body);
  if (!req || (req.orgMemory !== undefined && !valid(req.orgMemory))) return { status: 422, after: team };
  if (authority !== "fort" && authority !== "team") return { status: 403, after: team };
  const after = {
    name: req.name ?? team.name,
    memory: req.memory ?? team.memory,
    org_memory: req.orgMemory ?? team.org_memory,
  };
  const widens = after.org_memory === "full" && team.org_memory !== "full";
  return widens && authority !== "fort" ? { status: 403, after: team } : { status: 200, after };
}

const restricted = (c: Caller) => c.kind === "agent" && c.primary !== "" && c.primary !== "full";

/** A reference for reading organization memory. */
function mayRead(c: Caller): boolean {
  if (c.kind === "agent" && c.access_state !== "AGENT_ACCESS_STATE_ACTIVE") return false;
  const inScope = (capability: string) => c.key_scopes.length === 0 || c.key_scopes.includes(capability);
  const granted = c.grants.some(
    (g) =>
      g.team === "*" && ["memory:read", "agent:read", "agent:manage"].includes(g.capability) && inScope(g.capability),
  );
  // Every registered agent may, unless its primary team is restricted.
  return granted || (c.kind === "agent" && !restricted(c) && inScope("memory:read"));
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
    expect(JSON.stringify(refused.body) ?? "").not.toMatch(/doc_org|Fort rule|org_memory|Organization/);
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
