import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { A2UICardActionSchema, CardUpdatedSchema, fromWireJsonString, toWireJsonString } from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}`, import.meta.url), "utf8").trimEnd();

describe("sharkfin cards", () => {
  it.each([
    ["card_updated.json", 2, false],
    ["card_updated_closed.json", 3, true],
  ])("%s keeps its bytes", (name, revision, closed) => {
    const raw = sample(name);
    const msg = fromWireJsonString(CardUpdatedSchema, raw);
    expect(msg).toMatchObject({ messageId: 4821, seq: 12, revision, closed });
    expect(msg.card).toMatchObject({ surfaceId: "main", revision });
    expect(toWireJsonString(CardUpdatedSchema, msg)).toBe(raw);
  });

  it("a2ui_card_action.json keeps its bytes", () => {
    const raw = sample("a2ui_card_action.json");
    const msg = fromWireJsonString(A2UICardActionSchema, raw);
    expect(msg).toMatchObject({ actionId: 17, messageId: 4821, name: "approve", text: "fixed" });
    expect(toWireJsonString(A2UICardActionSchema, msg)).toBe(raw);
  });
});
