import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ListRuntimeImagesResponseSchema,
  ResolveRuntimeImageRequestSchema,
  RuntimeImageNotFoundSchema,
  RuntimeImageSchema,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/hive/v1/${name}`, import.meta.url), "utf8");

const cases: [DescMessage, string][] = [
  [RuntimeImageSchema, "runtime_image.json"],
  [ListRuntimeImagesResponseSchema, "list_runtime_images_response.json"],
  [ResolveRuntimeImageRequestSchema, "resolve_runtime_image_request_tool_set.json"],
  [ResolveRuntimeImageRequestSchema, "resolve_runtime_image_request_current_image.json"],
  [RuntimeImageNotFoundSchema, "runtime_image_not_found.json"],
];

describe("runtime image lookup", () => {
  it("round-trips the JSON samples", () => {
    for (const [schema, name] of cases) {
      expect(toWireJson(schema, fromJsonString(schema, sample(name))), name).toEqual(
        JSON.parse(sample(name)),
      );
    }
  });
});
