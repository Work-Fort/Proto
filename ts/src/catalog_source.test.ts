import type { DescMessage } from "@bufbuild/protobuf";
import { describe, expect, it } from "vitest";

import {
  CatalogSourceSchema,
  CreateCatalogSourceRequestSchema,
  ListCatalogSourcesResponseSchema,
  PatchCatalogSourceRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const at = "2026-12-17T08:30:00Z";
const source = {
  id: "cat_1",
  name: "Armory",
  url: "https://apps.example.com/catalog.json",
  created_at: at,
  updated_at: at,
};
const lab = {
  id: "cat_2",
  name: "Lab",
  url: "http://10.0.0.5:8080/catalog.json",
  created_at: at,
  updated_at: at,
};

// The same cases as TestCatalogSourceRoundTrip in wire/catalog_source_test.go.
const cases: [string, DescMessage, Record<string, unknown>][] = [
  ["source", CatalogSourceSchema, source],
  ["list", ListCatalogSourcesResponseSchema, { catalog_sources: [source, lab] }],
  ["empty list", ListCatalogSourcesResponseSchema, {}],
  ["create", CreateCatalogSourceRequestSchema, { name: "Lab", url: "http://127.0.0.1:8080/catalog.json" }],
  ["patch both", PatchCatalogSourceRequestSchema, { name: "Lab", url: "https://lab.example.com/catalog.json" }],
  ["patch name", PatchCatalogSourceRequestSchema, { name: "Lab" }],
  ["patch url", PatchCatalogSourceRequestSchema, { url: "https://lab.example.com/catalog.json" }],
  ["patch nothing", PatchCatalogSourceRequestSchema, {}],
  ["patch present but empty", PatchCatalogSourceRequestSchema, { name: "" }],
];

describe("Pylon's catalog sources (public entry)", () => {
  it.each(cases)("round-trips %s", (_name, schema, body) => {
    expect(toWireJson(schema, fromWireJson(schema, JSON.parse(JSON.stringify(body))))).toEqual(body);
  });

  it("reads every field of a source", () => {
    const { catalogSources } = fromWireJson(ListCatalogSourcesResponseSchema, { catalog_sources: [source, lab] });
    expect(catalogSources.map(({ id, name, url }) => ({ id, name, url }))).toEqual([
      { id: source.id, name: source.name, url: source.url },
      { id: lab.id, name: lab.name, url: lab.url },
    ]);
    expect(catalogSources[0]?.createdAt).toBeDefined();
    expect(catalogSources[0]?.updatedAt).toBeDefined();
  });

  it("reads an empty list as no approved catalog", () => {
    expect(fromWireJson(ListCatalogSourcesResponseSchema, { catalog_sources: [] }).catalogSources).toEqual([]);
  });

  it("keeps an absent field of a patch apart from an empty one", () => {
    const patch = fromWireJson(PatchCatalogSourceRequestSchema, { name: "" });
    expect(patch.name).toBe("");
    expect(patch.url).toBeUndefined();
  });
});
