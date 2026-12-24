import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AppAccessErrorSchema,
  CreateAppLaunchRequestSchema,
  CreateAppLaunchResponseSchema,
  RedeemAppTicketRequestSchema,
  RedeemAppTicketResponseSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("app access", () => {
  it("round-trips the JSON samples", () => {
    const samples: [DescMessage, string][] = [
      [CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_route.json"],
      [CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_app.json"],
      [CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_test_build.json"],
      [CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_slot.json"],
      [CreateAppLaunchResponseSchema, "pylon/v1/create_app_launch_response.json"],
      [RedeemAppTicketRequestSchema, "pylon/v1/redeem_app_ticket_request.json"],
      [RedeemAppTicketRequestSchema, "pylon/v1/redeem_app_ticket_request_reload.json"],
      [RedeemAppTicketResponseSchema, "pylon/v1/redeem_app_ticket_response.json"],
      [RedeemAppTicketResponseSchema, "pylon/v1/redeem_app_ticket_response_slot.json"],
      [RedeemAppTicketResponseSchema, "pylon/v1/redeem_app_ticket_response_service.json"],
      [AppAccessErrorSchema, "pylon/v1/app_access_error_ticket_invalid.json"],
      [AppAccessErrorSchema, "pylon/v1/app_access_error_people_only.json"],
    ];
    for (const [schema, name] of samples) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("drops a user named in the launch request", () => {
    const req = fromWireJson(CreateAppLaunchRequestSchema, { route_id: "r", user_id: "sub-2" });
    expect(toWireJson(CreateAppLaunchRequestSchema, req)).toEqual({ route_id: "r" });
  });

  it("names a build that isn't live by its digest", () => {
    const live = read(CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_app.json");
    const test = read(CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_test_build.json");
    expect(test.appId).toBe(live.appId);
    expect(test.digest).toMatch(/^[0-9a-f]{64}$/);
    expect(test.digest).not.toBe(live.digest);
  });

  it("tells the launch page which app state slot the launch named", () => {
    const launch = read(CreateAppLaunchRequestSchema, "pylon/v1/create_app_launch_request_slot.json");
    const redeemed = read(RedeemAppTicketResponseSchema, "pylon/v1/redeem_app_ticket_response_slot.json");
    expect(launch.slotId).toBe("slot_1");
    expect(redeemed.slotId).toBe(launch.slotId);
    // Empty means no app state and is left out.
    const none = fromWireJson(CreateAppLaunchRequestSchema, { route_id: "r", slot_id: "" });
    expect(toWireJson(CreateAppLaunchRequestSchema, none)).toEqual({ route_id: "r" });
  });

  it("carries the ticket in the fragment of an address under the app domain", () => {
    const resp = read(CreateAppLaunchResponseSchema, "pylon/v1/create_app_launch_response.json");
    const { ticket } = read(RedeemAppTicketRequestSchema, "pylon/v1/redeem_app_ticket_request.json");
    const url = new URL(resp.launchUrl);
    expect(url.protocol).toBe("https:");
    expect(url.hostname.split(".").slice(1).join(".")).toBe(resp.appDomain);
    expect(url.hash).toBe(`#${ticket}`);
    expect(url.pathname + url.search).toBe("/.well-known/workfort/app-launch/");
    expect(resp.ticketExpiresAt).toBeDefined();
  });

  it("sends an empty ticket when the launch page is reloaded", () => {
    const reload = read(RedeemAppTicketRequestSchema, "pylon/v1/redeem_app_ticket_request_reload.json");
    expect(reload.ticket).toBe("");
  });
});
