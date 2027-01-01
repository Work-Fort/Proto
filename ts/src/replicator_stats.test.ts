import {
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

interface Case {
  id: string;
  body: JsonValue;
  binary_hex: string;
}
type Invalid = Omit<Case, "binary_hex">;

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_stats_v1.json", import.meta.url), "utf8"),
) as {
  summaries: (Case & { print_time_total_s: string | null })[];
  stats_requests: Case[];
  stats: (Case & {
    top_users: number | null;
    /** Share from 0 to 1. Absent: not known. */
    efficiency?: number;
    /** Per spool, null when not known. */
    remaining_g?: (number | null)[];
  })[];
  invalid_stats: Invalid[];
  done_requests: Case[];
  invalid_done_requests: Invalid[];
  done_responses: Case[];
  statuses: (Case & { may_control: boolean })[];
  link_updates: (Case & { may_control: boolean })[];
  unknown_availability: (Invalid & { number: number })[];
  fields: Record<string, string[]>;
};

const { LinkPhase, PrinterControlAvailability, PrinterDriver } = proto;
const statsSchema = proto.PrinterStatsResponseSchema;
const doneSchema = proto.MarkMaintenanceDoneRequestSchema;

/** Strict JSON -> binary -> message, checking the bytes and the JSON it gives again. */
function roundTrip<Desc extends DescMessage>(schema: Desc, { body, binary_hex }: Case): MessageShape<Desc> {
  const binary = toBinary(schema, fromJson(schema, body));
  expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
  const msg = fromBinary(schema, binary);
  expect(proto.toWireJson(schema, msg)).toEqual(body);
  return msg;
}

function isDate(s: string): boolean {
  const d = new Date(`${s}T00:00:00Z`);
  return !Number.isNaN(d.getTime()) && d.toISOString().slice(0, 10) === s;
}

/** The rule of stats.proto that an answer breaks, if any. */
function problem(s: proto.PrinterStatsResponse): string | undefined {
  if (s.printerId === "") return "no printer_id";
  const numbers = [s.printTimeTotalS, s.printTime30dS, s.printsTotal, s.printsFinished, s.printsStoppedOrFailed];
  if (numbers.some((n) => n !== undefined && n < 0n)) return "negative number";
  const ended = (s.printsFinished ?? 0n) + (s.printsStoppedOrFailed ?? 0n);
  if (s.printsTotal !== undefined && ended > s.printsTotal) return "more ended prints than prints";
  const e = s.filamentEfficiency;
  const grams = [s.filamentTotalG, e?.partG, e?.supportsG, e?.failedG, e?.purgeG];
  for (const [i, p] of s.spools.entries()) {
    grams.push(p.capacityG, p.usedG);
    if (p.unitId < 0 || p.slotNumber < 1) return "slot";
    const last = s.spools[i - 1];
    if (last && (last.unitId - p.unitId || last.slotNumber - p.slotNumber) >= 0) return "order of slots";
  }
  if (grams.some((g) => g !== undefined && (!Number.isFinite(g) || g < 0))) return "filament out of range";
  const days = s.dailyPrintTime;
  if (days.length > 30) return "more than 30 days";
  if (days.some((d, i) => !isDate(d.date) || d.durationS < 0n || d.date <= (days[i - 1]?.date ?? ""))) return "day";
  const users = s.topUsers?.entries ?? [];
  if (users.length > 5) return "more than 5 people";
  for (const [i, u] of users.entries()) {
    if (u.displayName === "" || u.displayName.includes("@") || u.durationS < 0n || u.printCount < 0n) return "person";
    if (u.durationS > (users[i - 1]?.durationS ?? u.durationS)) return "order of people";
  }
  if (s.maintenance.some((m) => m.taskId === "" || m.label === "" || (m.dueInHours ?? 0n) < 0n)) return "maintenance";
  return undefined;
}

/** Share of the filament that became parts, if it is known. */
function efficiency(e: proto.FilamentEfficiency | undefined): number | undefined {
  const sum = e ? e.partG + e.supportsG + e.failedG + e.purgeG : 0;
  return e && sum > 0 ? e.partG / sum : undefined;
}

/** What is left on a spool, or null when it is not known. */
function remaining(p: proto.PrinterSpool): number | null {
  return p.capacityG === 0 ? null : Math.max(0, p.capacityG - p.usedG);
}

describe("printer stats", () => {
  it.each(vectors.stats_requests)("request, $id", (c) => {
    roundTrip(proto.GetPrinterStatsRequestSchema, c);
  });

  it.each(vectors.stats)("$id", (c) => {
    const msg = roundTrip(statsSchema, c);
    expect(problem(msg)).toBeUndefined();
    // Absent and present without entries stay apart.
    expect(msg.topUsers?.entries.length ?? null).toBe(c.top_users);
    expect(efficiency(msg.filamentEfficiency)).toBe(c.efficiency);
    expect(msg.spools.map(remaining)).toEqual(c.remaining_g ?? []);
  });

  it.each(vectors.invalid_stats)("never $id", ({ body }) => {
    expect(problem(fromJson(statsSchema, body))).toBeDefined();
  });

  it.each(vectors.summaries)("summary, $id", (c) => {
    const msg = roundTrip(proto.PrinterSummarySchema, c);
    expect(msg.driver).toBe(PrinterDriver.BAMBU_LAN);
    expect(msg.printTimeTotalS?.toString() ?? null).toBe(c.print_time_total_s);
  });

  it("keeps zero and absent apart", () => {
    const read = (id: string) => fromJson(statsSchema, vectors.stats.find((c) => c.id === id)?.body ?? null);
    const numbers = (s: proto.PrinterStatsResponse) => [
      s.printTimeTotalS,
      s.printTime30dS,
      s.printsTotal,
      s.printsFinished,
      s.printsStoppedOrFailed,
      s.filamentTotalG,
    ];
    const zero = read("zeros are values");
    expect(numbers(zero)).toEqual([0n, 0n, 0n, 0n, 0n, 0]);
    expect(zero.maintenance[0]?.dueInHours).toBe(0n);
    const none = read("nothing known");
    expect(numbers(none).every((n) => n === undefined)).toBe(true);
    // Data without grams isn't the same as no data.
    expect(zero.filamentEfficiency).toBeDefined();
    expect(none.filamentEfficiency).toBeUndefined();
  });
});

describe("maintenance done", () => {
  const noteLength = (msg: proto.MarkMaintenanceDoneRequest) => [...(msg.note ?? "")].length;

  it.each(vectors.done_requests)("request, $id", (c) => {
    expect(noteLength(roundTrip(doneSchema, c))).toBeLessThanOrEqual(500);
  });

  it.each(vectors.invalid_done_requests)("never $id", ({ body }) => {
    const read = () => {
      if (noteLength(fromJson(doneSchema, body)) > 500) throw new Error("note too long");
    };
    expect(read).toThrow();
  });

  it.each(vectors.done_responses)("response, $id", (c) => {
    const { item } = roundTrip(proto.MarkMaintenanceDoneResponseSchema, c);
    expect(item?.taskId).toBeTruthy();
    expect(item?.lastDoneAt).toBeDefined();
  });
});

describe("printer control availability", () => {
  /** Whether a client may offer control. Only AVAILABLE allows it. */
  const mayControl = (a: proto.PrinterControlAvailability | undefined) => a === PrinterControlAvailability.AVAILABLE;

  it.each(vectors.statuses)("status, $id", (c) => {
    const msg = roundTrip(proto.PrinterStatusSchema, c);
    expect(msg.link).toMatchObject({ phase: LinkPhase.UP, reason: "" });
    expect(mayControl(msg.controlAvailability)).toBe(c.may_control);
  });

  it.each(vectors.link_updates)("link update, $id", (c) => {
    const { payload } = roundTrip(proto.BridgeClientFrameSchema, c);
    if (payload.case !== "linkUpdate") throw new Error("no link_update");
    const { link, allowControl, controlAvailability } = payload.value;
    expect(link?.reason).toBe("");
    expect(allowControl && mayControl(controlAvailability)).toBe(c.may_control);
  });

  it.each(vectors.unknown_availability)("unknown $id is never available", ({ body, number }) => {
    const msg = proto.fromWireJson(proto.PrinterStatusSchema, body);
    expect(msg.controlAvailability).toBe(number);
    expect(mayControl(msg.controlAvailability)).toBe(false);
  });
});

// No user ID, email address, key ID or hash gets in unnoticed.
it("has only the known fields in stats.proto", () => {
  const file = proto.file_workfort_replicator_v1_stats;
  expect(file.services).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
