import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ChannelUpdatedSchema,
  CreateChannelRequestSchema,
  CreateChannelResponseSchema,
  fromWireJsonString,
  toWireJsonString,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}`, import.meta.url), "utf8").trimEnd();

describe("sharkfin channel display names", () => {
  it("create_channel_request.json keeps its bytes", () => {
    const raw = sample("create_channel_request.json");
    const msg = fromWireJsonString(CreateChannelRequestSchema, raw);
    expect(msg).toMatchObject({ name: "design-team", displayName: "Design Team³" });
    expect(toWireJsonString(CreateChannelRequestSchema, msg)).toBe(raw);
  });

  it("create_channel_response.json keeps its bytes", () => {
    const raw = sample("create_channel_response.json");
    const msg = fromWireJsonString(CreateChannelResponseSchema, raw);
    expect(msg).toMatchObject({ id: 42n, displayName: "Design Team³" });
    expect(toWireJsonString(CreateChannelResponseSchema, msg)).toBe(raw);
  });

  it.each([
    ["channel_updated.json", "Design Team³"],
    ["channel_updated_no_display_name.json", ""],
  ])("%s keeps its bytes", (name, displayName) => {
    const raw = sample(name);
    const msg = fromWireJsonString(ChannelUpdatedSchema, raw);
    expect(msg).toMatchObject({ name: "design-team", public: true, default: false, displayName });
    expect(toWireJsonString(ChannelUpdatedSchema, msg)).toBe(raw);
  });
});
