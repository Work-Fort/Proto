import { fromJsonString } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  ActOnCardRequestSchema,
  CardRevisionSchema,
  ChannelMessageSchema,
  ListChannelsResponseSchema,
  ListMessagesResponseSchema,
  NewMessageSchema,
  SetChannelNotifyRequestSchema,
  SocketFrameSchema,
  StaleCardErrorSchema,
  UpdateChannelRequestSchema,
  UpdateWebhookRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/sharkfin/v1/${name}.json`, import.meta.url), "utf8");

describe("Sharkfin's channel, message and card endpoints and its WebSocket", () => {
  it.each([
    ["list_channels_response", ListChannelsResponseSchema],
    ["update_channel_request", UpdateChannelRequestSchema],
    ["update_channel_request_clear", UpdateChannelRequestSchema],
    ["set_channel_notify_request", SetChannelNotifyRequestSchema],
    ["update_webhook_request", UpdateWebhookRequestSchema],
    ["list_messages_response", ListMessagesResponseSchema],
    ["act_on_card_request", ActOnCardRequestSchema],
    ["stale_card_error", StaleCardErrorSchema],
    ["card_revision", CardRevisionSchema],
    ["new_message", NewMessageSchema],
    ["socket_frame_request", SocketFrameSchema],
    ["socket_frame_error", SocketFrameSchema],
  ] as const)("round-trips %s", (name, schema) => {
    const raw = sample(name);
    expect(toWireJson(schema, fromJsonString(schema, raw))).toEqual(JSON.parse(raw));
  });

  it("reads today's number IDs", () => {
    expect(fromWireJson(ChannelMessageSchema, { id: 4821, seq: 12 }).id).toBe(4821n);
  });

  it("tells missing fields of a change from cleared ones", () => {
    expect(fromWireJson(UpdateChannelRequestSchema, {}).parent).toBeUndefined();
    expect(fromWireJson(UpdateChannelRequestSchema, { parent: "" }).parent).toBe("");
  });

  it("tells a refusal from an event", () => {
    expect(fromWireJson(SocketFrameSchema, { type: "error", ok: false }).ok).toBe(false);
    expect(fromWireJson(SocketFrameSchema, { type: "message.new" }).ok).toBeUndefined();
  });
});
