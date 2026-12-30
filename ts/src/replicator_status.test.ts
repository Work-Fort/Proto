import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { timestampMs } from "@bufbuild/protobuf/wkt";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/replicator_status_v1.json", import.meta.url), "utf8"),
) as {
  statuses: { id: string; body: JsonValue; current: boolean; binary_hex: string }[];
  invalid_statuses: { id: string; body: JsonValue }[];
  disconnects: { id: string; before: JsonValue; link: JsonValue; after: JsonValue }[];
  unknown_values: { id: string; body: JsonValue; current: boolean; field?: string; number?: number }[];
  lists: { id: string; body: JsonValue; binary_hex: string }[];
  access: {
    printers: string[];
    grants: Record<string, Record<string, string[]>>;
    lists: { caller: string; page_size: number; pages: string[][] }[];
    reads: { caller: string; printer_id: string; status: number }[];
  };
  page_sizes: { page_size: number; limit: number | null }[];
  fields: Record<string, string[]>;
};

const { LinkPhase, ObservationFreshness, PrinterState } = proto;
const statusSchema = proto.PrinterStatusSchema;
const responseSchema = proto.PrinterStatusResponseSchema;
const listSchema = proto.ListPrintersResponseSchema;

/** Whether a reader may take a status as current. Values it doesn't know never are. */
function isCurrent({ link, freshness, observedAt }: proto.PrinterStatus): boolean {
  return (
    link?.phase === LinkPhase.UP &&
    freshness === ObservationFreshness.FRESH &&
    link.since !== undefined &&
    observedAt !== undefined &&
    timestampMs(observedAt) >= timestampMs(link.since)
  );
}

/** The rule of status.proto that a status breaks, if any. */
function problem(s: proto.PrinterStatus): string | undefined {
  const { link, progress } = s;
  const up = link?.phase === LinkPhase.UP;
  if (s.printerId === "") return "no printer_id";
  if (!link?.phase || !link.since) return "incomplete link";
  if (!/^([a-z][a-z0-9_]{0,63})?$/.test(link.reason) || (up && link.reason !== "")) return "link reason";
  if (up === (s.state === PrinterState.OFFLINE)) return "offline exactly when the link isn't up";
  const temps = [s.bedTemp, s.nozzleTemp, s.chamberTemp];
  switch (s.freshness) {
    case ObservationFreshness.FRESH:
      if (!isCurrent(s)) return "fresh, but not observed on this connection";
      break;
    case ObservationFreshness.STALE:
      if (!s.observedAt) return "stale without an observation";
      break;
    case ObservationFreshness.UNAVAILABLE:
      if (
        [s.observedAt, s.subStatus, progress, ...temps].some((x) => x !== undefined) ||
        s.exceptionCodes.length > 0 ||
        (up && s.state !== PrinterState.UNSPECIFIED)
      ) {
        return "unavailable with an observation";
      }
      break;
    default:
      return "no freshness";
  }
  if (temps.some((r) => [r?.currentC ?? 0, r?.targetC ?? 0].some((c) => !Number.isFinite(c)))) {
    return "temperature isn't finite";
  }
  const numbers = [
    progress?.percent,
    progress?.currentLayer,
    progress?.totalLayers,
    progress?.elapsedSeconds,
    progress?.remainingSeconds,
  ];
  if ((progress?.percent ?? 0) > 100 || numbers.some((n) => n !== undefined && n < 0)) {
    return "progress out of range";
  }
  return undefined;
}

function statusOf(id: string): proto.PrinterStatus {
  const found = vectors.statuses.find((s) => s.id === id);
  if (!found) throw new Error(`no status ${id}`);
  const { status } = fromJson(responseSchema, found.body);
  if (!status) throw new Error(`${id} has no status`);
  return status;
}

describe("printer statuses", () => {
  it.each(vectors.statuses)("$id", ({ body, current, binary_hex }) => {
    const binary = toBinary(responseSchema, fromJson(responseSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    const msg = fromBinary(responseSchema, binary);
    expect(proto.toWireJson(responseSchema, msg)).toEqual(body);
    expect(msg.status && problem(msg.status)).toBeUndefined();
    expect(msg.status && isCurrent(msg.status)).toBe(current);
  });

  it.each(vectors.invalid_statuses)("never $id", ({ body }) => {
    expect(problem(fromJson(statusSchema, body))).toBeDefined();
  });

  it("keeps zero and absent apart", () => {
    const zero = statusOf("fresh, zeros are values");
    expect(zero.subStatus).toBe(0);
    expect(zero.bedTemp).toMatchObject({ currentC: 0, targetC: 0 });
    expect(zero.progress).toMatchObject({ percent: 0, currentLayer: 0, elapsedSeconds: 0n });
    expect(zero.progress?.totalLayers).toBeUndefined();
    expect(zero.progress?.remainingSeconds).toBeUndefined();

    const bare = statusOf("fresh, without temperatures and progress");
    for (const x of [bare.subStatus, bare.bedTemp, bare.nozzleTemp, bare.chamberTemp, bare.progress]) {
      expect(x).toBeUndefined();
    }

    const empty = statusOf("fresh, empty temperature and progress");
    expect(empty.nozzleTemp).toBeDefined();
    expect(empty.nozzleTemp?.currentC).toBeUndefined();
    expect(empty.progress).toBeDefined();
    expect(empty.progress?.percent).toBeUndefined();
  });
});

describe("printer disconnects", () => {
  it.each(vectors.disconnects)("$id", ({ before, link, after }) => {
    const got = fromJson(statusSchema, before);
    got.link = fromJson(proto.LinkStateSchema, link);
    got.state = PrinterState.OFFLINE;
    got.freshness = got.observedAt ? ObservationFreshness.STALE : ObservationFreshness.UNAVAILABLE;
    expect(proto.toWireJson(statusSchema, got)).toEqual(after);
    expect(problem(got)).toBeUndefined();
    expect(got.link.phase).toBe(LinkPhase.DOWN);
    expect(isCurrent(got)).toBe(false);
  });
});

describe("unknown values in a printer status", () => {
  it.each(vectors.unknown_values)("$id", ({ body, current, field, number }) => {
    const msg = proto.fromWireJson(statusSchema, body);
    if (field !== undefined) {
      const values: Record<string, number | undefined> = {
        state: msg.state,
        driver: msg.driver,
        freshness: msg.freshness,
        "link.phase": msg.link?.phase,
      };
      expect(values[field]).toBe(number);
    }
    expect(isCurrent(msg)).toBe(current);
    expect(msg.progress?.percent).toBe(42);
  });
});

function pageLimit(size: number): number | null {
  if (size < 0 || size > 200) return null;
  return size === 0 ? 50 : size;
}

describe("printer list", () => {
  it.each(vectors.lists)("$id", ({ body, binary_hex }) => {
    const binary = toBinary(listSchema, fromJson(listSchema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);
    expect(proto.toWireJson(listSchema, fromBinary(listSchema, binary))).toEqual(body);
  });

  it.each(vectors.page_sizes)("page_size $page_size", ({ page_size, limit }) => {
    expect(pageLimit(page_size)).toBe(limit);
  });
});

describe("printer access", () => {
  const { printers, grants, lists, reads } = vectors.access;
  const readable = (caller: string) =>
    printers.filter((id) => (grants[caller]?.status ?? []).includes(id)).sort();

  it.each(lists)("list of $caller by $page_size", ({ caller, page_size, pages }) => {
    const ids = readable(caller);
    const limit = pageLimit(page_size) ?? 0;
    const got: string[][] = [];
    do got.push(ids.splice(0, limit));
    while (ids.length > 0);
    expect(got).toEqual(pages);
  });

  it.each(reads)("$caller reads $printer_id", ({ caller, printer_id, status }) => {
    expect(readable(caller).includes(printer_id) ? 200 : 404).toBe(status);
  });
});

// No control, camera, artifact, address, serial number or claim about the bed
// gets in unnoticed.
it("has only the known fields in status.proto", () => {
  const file = proto.file_workfort_replicator_v1_status;
  expect(file.services).toEqual([]);
  expect(
    Object.fromEntries(file.messages.map((m) => [m.name, m.fields.map((f) => f.name)])),
  ).toEqual(vectors.fields);
});
