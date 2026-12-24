import { create, equals } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { A2UICardActionSchema, CardUpdatedSchema, fromWireJsonString, toWireJsonString } from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}`, import.meta.url), "utf8");

// Above 2^53, where a JavaScript number would lose digits.
const big = 2n ** 53n + 1n;

describe("sharkfin cards", () => {
  it.each([
    ["card_updated.json", 2, false],
    ["card_updated_closed.json", 3, true],
  ])("%s decodes and round-trips", (name, revision, closed) => {
    const msg = fromWireJsonString(CardUpdatedSchema, sample(name));
    expect(msg).toMatchObject({
      channel: "design",
      channelType: "channel",
      channelUuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10",
      messageId: 4821n,
      seq: 12n,
      revision,
      closed,
      updatedAt: "2026-12-20T15:21:58Z",
    });
    expect(msg.card).toMatchObject({ surfaceId: "main", revision });
    expect(msg.card?.messages?.values).toHaveLength(1);
    const back = fromWireJsonString(CardUpdatedSchema, toWireJsonString(CardUpdatedSchema, msg));
    expect(equals(CardUpdatedSchema, back, msg)).toBe(true);
  });

  it("a2ui_card_action.json decodes and round-trips", () => {
    const msg = fromWireJsonString(A2UICardActionSchema, sample("a2ui_card_action.json"));
    expect(msg).toMatchObject({
      actionId: 17n,
      messageId: 4821n,
      name: "approve",
      revision: 2,
      seq: 12n,
      text: "fixed",
    });
    const back = fromWireJsonString(A2UICardActionSchema, toWireJsonString(A2UICardActionSchema, msg));
    expect(equals(A2UICardActionSchema, back, msg)).toBe(true);
  });

  it("keeps all 64 bits of the IDs", () => {
    const updated = create(CardUpdatedSchema, { messageId: big, seq: big + 1n });
    expect(fromWireJsonString(CardUpdatedSchema, toWireJsonString(CardUpdatedSchema, updated))).toEqual(updated);
    const action = create(A2UICardActionSchema, { actionId: big, messageId: big + 1n, seq: big + 2n });
    expect(fromWireJsonString(A2UICardActionSchema, toWireJsonString(A2UICardActionSchema, action))).toEqual(action);
  });
});
