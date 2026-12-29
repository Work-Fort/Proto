import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vectors {
  reports: { id: string; valid: boolean; body: JsonValue }[];
  views: { cases: { id: string; body: JsonValue }[] };
  rollups: {
    id: string;
    answers: { service: string; body: JsonValue }[];
    live_bytes: string | null;
    incomplete_services: string[];
  }[];
}

const vectors = JSON.parse(
  readFileSync(new URL("../../contract-tests/storage_usage.json", import.meta.url), "utf8"),
) as Vectors;

const schema = proto.StorageUsageSchema;

/** No count is negative, and reclaimable is at most live where both are known. */
function validCounts(live?: bigint, reclaimable?: bigint, ...others: (bigint | undefined)[]): boolean {
  return (
    [live, reclaimable, ...others].every((n) => n === undefined || n >= 0n) &&
    (live === undefined || reclaimable === undefined || reclaimable <= live)
  );
}

/** The rules on the fields of storage_usage.proto. */
function validUsage(u: proto.StorageUsage): boolean {
  const totals = u.fortTotals;
  return (
    u.service !== "" &&
    u.asOf !== undefined &&
    !(totals && u.fortTotalsWithheld) &&
    (u.incomplete || u.incompleteReason === proto.StorageIncompleteReason.UNSPECIFIED) &&
    (u.incomplete || u.fortTotalsWithheld || totals?.liveBytes !== undefined) &&
    validCounts(u.visibleLiveBytes) &&
    validCounts(
      totals?.liveBytes,
      totals?.estimatedReclaimableBytes,
      totals?.pendingGcBytes,
      totals?.lockedBackupBytes,
    ) &&
    new Set(u.buckets.map((b) => JSON.stringify([b.kind, b.id]))).size === u.buckets.length &&
    u.buckets.every(
      (b) =>
        b.kind !== "" &&
        b.id !== "" &&
        (u.incomplete || b.liveBytes !== undefined) &&
        validCounts(b.liveBytes, b.estimatedReclaimableBytes),
    )
  );
}

describe("storage usage vectors", () => {
  const bodies = [...vectors.reports, ...vectors.views.cases.map((c) => ({ ...c, valid: true }))];
  it.each(bodies)("body $id", ({ body, valid }) => {
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(proto.toWireJson(schema, msg)).toEqual(body);
    expect(validUsage(msg)).toBe(valid);
  });

  it.each(vectors.rollups)("rollup $id", ({ answers, live_bytes, incomplete_services }) => {
    let sum: bigint | undefined;
    const incomplete: string[] = [];
    for (const { service, body } of answers) {
      const u = body === null ? undefined : fromJson(schema, body);
      const ok = u !== undefined && validUsage(u) && u.service === service;
      const live = ok ? u.fortTotals?.liveBytes : undefined;
      if (live !== undefined) sum = (sum ?? 0n) + live;
      if (!ok || u.incomplete || u.fortTotalsWithheld) incomplete.push(service);
    }
    expect(sum?.toString() ?? null).toBe(live_bytes);
    expect(incomplete).toEqual(incomplete_services);
  });

  it("exports the request schema", () => {
    expect(proto.GetStorageUsageRequestSchema.typeName).toBe("workfort.common.v1.GetStorageUsageRequest");
  });
});
