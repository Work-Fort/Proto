import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { ItemGateSchema, toWireJson } from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("item gate", () => {
  const names = [
    "flow/v1/item_gate_web_bundle.json",
    "flow/v1/item_gate_container_image.json",
    "flow/v1/item_gate_no_subject.json",
  ];

  it("round-trips the JSON samples", () => {
    for (const name of names) {
      expect(toWireJson(ItemGateSchema, read(ItemGateSchema, name)), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });

  it("carries subjects of different kinds", () => {
    const web = read(ItemGateSchema, names[0]!);
    const image = read(ItemGateSchema, names[1]!);
    expect(web.subject?.kind).toBe("web-bundle-release");
    expect(image.subject?.kind).toBe("container-image-deploy");
    for (const gate of [web, image]) {
      expect(gate.subject?.digest).toMatch(/^[0-9a-f]{64}$/);
      expect(gate.subject?.details.length).toBeGreaterThan(0);
    }
    expect(read(ItemGateSchema, names[2]!).subject).toBeUndefined();
  });
});
