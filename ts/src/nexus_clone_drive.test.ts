import { fromBinary, fromJson, toBinary, type JsonValue } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Request {
  id: string;
  allow_full_copy: boolean;
  body: JsonValue;
  written?: JsonValue;
}
interface Behavior {
  id: string;
  request: string;
  source_grouped: boolean;
  result: string;
  status?: number;
  result_if_not_admitted?: string;
}

const { requests, behaviors } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_clone_drive.json", import.meta.url), "utf8"),
) as { requests: Request[]; behaviors: Behavior[] };

const schema = proto.CloneDriveRequestSchema;

/** What Nexus does with a valid request; a status only where the contract fixes one. */
function outcome(req: proto.CloneDriveRequest, sourceGrouped: boolean, admitted: boolean) {
  if (!sourceGrouped) return { result: "copy_on_write" };
  if (!req.allowFullCopy) return { result: "refused", status: 409 };
  return { result: admitted ? "full_copy" : "refused" };
}

describe("clone drive vectors", () => {
  it.each(requests)("request $id", ({ body, written, allow_full_copy }) => {
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(msg.allowFullCopy).toBe(allow_full_copy);
    expect(proto.toWireJson(schema, msg)).toEqual(written ?? body);
  });

  it.each(behaviors)("behavior $id", ({ request, source_grouped, result, status, result_if_not_admitted }) => {
    const vector = requests.find(({ id }) => id === request);
    if (!vector) throw new Error(`no request ${request}`);
    const req = fromJson(schema, vector.body);
    expect(outcome(req, source_grouped, true)).toEqual({ result, status });
    expect(outcome(req, source_grouped, false)).toEqual({ result: result_if_not_admitted ?? result, status });
  });

  it("covers every permission with grouped and ungrouped sources", () => {
    const covered = behaviors.map((b) => `${b.request} ${b.source_grouped}`).sort();
    const want = ["omitted", "explicit-false", "allowed"].flatMap((r) => [`${r} false`, `${r} true`]).sort();
    expect(covered).toEqual(want);
  });
});
