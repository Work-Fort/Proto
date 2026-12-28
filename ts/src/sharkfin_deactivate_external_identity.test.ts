import { fromBinary, fromJson, toBinary } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

const { requests } = JSON.parse(
  readFileSync(
    new URL("../../contract-tests/sharkfin_deactivate_external_identity.json", import.meta.url),
    "utf8",
  ),
) as {
  requests: { id: string; body: { issuer: string; subject: string }; binary_hex: string }[];
};

describe("deactivate external identity vectors", () => {
  it.each(requests)("$id", ({ body, binary_hex }) => {
    const schema = proto.DeactivateExternalIdentityRequestSchema;
    const binary = toBinary(schema, fromJson(schema, body));
    expect(Buffer.from(binary).toString("hex")).toBe(binary_hex);

    const msg = fromBinary(schema, binary);
    expect(msg.issuer).toBe(body.issuer);
    expect(msg.subject).toBe(body.subject);
    expect(proto.toWireJson(schema, msg)).toEqual(body);
  });
});
