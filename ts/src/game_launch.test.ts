import { fromJsonString, type DescMessage } from "@bufbuild/protobuf";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  CreateGameLaunchRequestSchema,
  CreateGameLaunchResponseSchema,
  DirectoryTeamSchema,
  GameLaunchErrorSchema,
  RedeemGameTicketRequestSchema,
  RedeemGameTicketResponseSchema,
  TeamDirectorySchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const sample = (name: string) =>
  readFileSync(new URL(`../../samples/${name}`, import.meta.url), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

describe("game launch", () => {
  it("round-trips the JSON samples", () => {
    const samples: [DescMessage, string][] = [
      [CreateGameLaunchRequestSchema, "pylon/v1/create_game_launch_request.json"],
      [CreateGameLaunchResponseSchema, "pylon/v1/create_game_launch_response.json"],
      [RedeemGameTicketRequestSchema, "pylon/v1/redeem_game_ticket_request.json"],
      [RedeemGameTicketResponseSchema, "pylon/v1/redeem_game_ticket_response.json"],
      [GameLaunchErrorSchema, "pylon/v1/game_launch_error_ticket_invalid.json"],
      [TeamDirectorySchema, "hive/v1/team_directory.json"],
    ];
    for (const [schema, name] of samples) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("drops a player named in the launch request", () => {
    const req = fromWireJson(CreateGameLaunchRequestSchema, { game_id: "g", player_id: "sub-2" });
    expect(toWireJson(CreateGameLaunchRequestSchema, req)).toEqual({ game_id: "g" });
  });

  it("carries the ticket in the fragment of an address under the game domain", () => {
    const resp = read(CreateGameLaunchResponseSchema, "pylon/v1/create_game_launch_response.json");
    const { ticket } = read(
      RedeemGameTicketRequestSchema,
      "pylon/v1/redeem_game_ticket_request.json",
    );
    const url = new URL(resp.launchUrl);
    expect(url.protocol).toBe("https:");
    expect(url.hostname.split(".").slice(1).join(".")).toBe(resp.gameDomain);
    expect(url.hash).toBe(`#${ticket}`);
    expect(url.pathname + url.search).toBe("/");
    expect(resp.ticketExpiresAt).toBeDefined();
  });

  it("reads the projects a team owns, and a team without any", () => {
    const { teams } = read(TeamDirectorySchema, "hive/v1/team_directory.json");
    expect(teams.map((t) => t.projects.map((p) => p.id))).toEqual([["prj_moose", "prj_demo"], []]);
    expect(DirectoryTeamSchema.field.projects.number).toBe(6);
  });
});
