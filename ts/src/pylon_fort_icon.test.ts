import { fromBinary, fromJson, toBinary, type DescMessage, type JsonValue, type MessageShape } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import * as proto from "./index.js";

interface Vector {
  id: string;
  body: JsonValue;
  written?: JsonValue;
  has_icon: boolean;
  can_edit: boolean;
}

const { sizes, service_lists, icon_infos, events } = JSON.parse(
  readFileSync(new URL("../../contract-tests/pylon_fort_icon_v1.json", import.meta.url), "utf8"),
) as {
  sizes: number[];
  service_lists: Vector[];
  icon_infos: Vector[];
  events: { id: string; body: { type: string; data: JsonValue }; cleared: boolean }[];
};

const digest = /^[0-9a-f]{64}$/;

/** Reads the body through JSON and binary, and checks how it is written again. */
function read<T extends DescMessage>(schema: T, body: JsonValue, written = body): MessageShape<T> {
  const msg = fromBinary(schema, toBinary(schema, fromJson(schema, body)));
  expect(proto.toWireJson(schema, msg)).toEqual(written);
  return msg;
}

/** An icon has all of its fields, and no icon none. */
function check(info: proto.FortIconInfo | undefined, { has_icon, can_edit }: Vector) {
  expect(info).toBeDefined();
  expect(info?.canEdit).toBe(can_edit);
  expect(digest.test(info?.sha256 ?? "")).toBe(has_icon);
  expect(info?.sha256 !== undefined).toBe(has_icon);
  expect(info?.sizes).toEqual(has_icon ? sizes : []);
  expect(info?.updatedAt !== undefined).toBe(has_icon);
}

describe("fort icon vectors", () => {
  it.each(service_lists)("service list $id", (vector) => {
    check(read(proto.ServiceListSchema, vector.body, vector.written).fortIcon, vector);
  });

  it("covers set and unset, each with can_edit true and false", () => {
    expect(new Set(service_lists.map((v) => `${v.has_icon} ${v.can_edit}`)).size).toBe(4);
  });

  it.each(icon_infos)("icon info $id", (vector) => {
    check(read(proto.FortIconInfoSchema, vector.body, vector.written), vector);
  });

  it.each(events)("event $id", ({ body, cleared }) => {
    expect(body.type).toBe("fort_icon.updated");
    const event = read(proto.FortIconUpdatedSchema, body.data);
    expect(event.cleared).toBe(cleared);
    expect(event.sha256 !== undefined).toBe(!cleared);
    expect(event.sizes).toEqual(cleared ? [] : sizes);
  });
});
