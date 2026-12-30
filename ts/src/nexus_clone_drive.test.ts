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

const { requests } = JSON.parse(
  readFileSync(new URL("../../contract-tests/nexus_clone_drive.json", import.meta.url), "utf8"),
) as { requests: Request[] };

const schema = proto.CloneDriveRequestSchema;

describe("clone drive vectors", () => {
  it.each(requests)("request $id", ({ body, written, allow_full_copy }) => {
    const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
    expect(msg.allowFullCopy).toBe(allow_full_copy);
    expect(proto.toWireJson(schema, msg)).toEqual(written ?? body);
  });
});
