import { fromJsonString, isFieldSet, type DescMessage } from "@bufbuild/protobuf";
import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AcceptSaveInvitationRequestSchema,
  AcceptSaveInvitationResponseSchema,
  BeginSaveRequestSchema,
  BeginSaveResponseSchema,
  CompleteSaveResponseSchema,
  DeclineSaveInvitationResponseSchema,
  ForkSaveSnapshotRequestSchema,
  ForkSaveSnapshotResponseSchema,
  ListSaveInvitationsResponseSchema,
  ListSaveSlotsRequestSchema,
  ListSaveSlotsResponseSchema,
  ListSaveSnapshotsResponseSchema,
  LoadSaveRequestSchema,
  LoadSaveResponseSchema,
  PlayerSaveService,
  RuntimeSaveService,
  SaveErrorSchema,
  ShareSaveSnapshotRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const dir = new URL("../../samples/arcade/v1/", import.meta.url);
const sample = (name: string) => readFileSync(new URL(`${name}.json`, dir), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

const samples: Record<string, DescMessage> = {
  accept_save_invitation_request: AcceptSaveInvitationRequestSchema,
  accept_save_invitation_response: AcceptSaveInvitationResponseSchema,
  begin_save_request: BeginSaveRequestSchema,
  begin_save_request_first: BeginSaveRequestSchema,
  begin_save_response: BeginSaveResponseSchema,
  complete_save_response: CompleteSaveResponseSchema,
  decline_save_invitation_response: DeclineSaveInvitationResponseSchema,
  fork_save_snapshot_request: ForkSaveSnapshotRequestSchema,
  fork_save_snapshot_response: ForkSaveSnapshotResponseSchema,
  list_save_invitations_response: ListSaveInvitationsResponseSchema,
  list_save_slots_request: ListSaveSlotsRequestSchema,
  list_save_slots_response: ListSaveSlotsResponseSchema,
  list_save_snapshots_response: ListSaveSnapshotsResponseSchema,
  load_save_request: LoadSaveRequestSchema,
  load_save_response: LoadSaveResponseSchema,
  load_save_response_empty: LoadSaveResponseSchema,
  save_error_not_found: SaveErrorSchema,
  save_error_stale_revision: SaveErrorSchema,
  save_error_too_large: SaveErrorSchema,
  save_error_too_many_requests: SaveErrorSchema,
  save_error_wrong_game: SaveErrorSchema,
  share_save_snapshot_request: ShareSaveSnapshotRequestSchema,
};

describe("arcade saves", () => {
  it("round-trips every JSON sample", () => {
    expect(readdirSync(dir).sort()).toEqual(Object.keys(samples).map((n) => `${n}.json`).sort());
    for (const [name, schema] of Object.entries(samples)) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("gives the game load and save only", () => {
    expect(RuntimeSaveService.methods.map((m) => m.name)).toEqual([
      "LoadSave",
      "LoadSaveFile",
      "BeginSave",
      "UploadSaveFile",
      "CompleteSave",
    ]);
    const player = new Set(PlayerSaveService.methods.map((m) => m.name));
    expect(RuntimeSaveService.methods.filter((m) => player.has(m.name))).toEqual([]);
  });

  it("keeps revision 0 distinct from a missing one", () => {
    expect(read(BeginSaveRequestSchema, "begin_save_request_first").expectedRevision).toBe(0n);
    const missing = fromWireJson(BeginSaveRequestSchema, { idempotency_key: "k" });
    expect(isFieldSet(missing, BeginSaveRequestSchema.field.expectedRevision)).toBe(false);
  });

  it("types a conflict with the kept snapshot and the unchanged revision", () => {
    const error = read(SaveErrorSchema, "save_error_stale_revision");
    expect(error.conflict?.snapshotId).toBe("snap_3");
    expect(error.conflict?.currentRevision).toBe(2n);
    const { snapshots } = read(ListSaveSnapshotsResponseSchema, "list_save_snapshots_response");
    expect(snapshots.map((s) => [s.id, s.conflict, s.revision])).toEqual([
      ["snap_3", true, 0n],
      ["snap_2", false, 2n],
    ]);
    expect(read(SaveErrorSchema, "save_error_not_found").conflict).toBeUndefined();
  });

  it("shows who shared a save, and never their slot", () => {
    const { slots } = read(ListSaveSlotsResponseSchema, "list_save_slots_response");
    expect(slots.map((s) => s.sharedBy?.displayName)).toEqual(["Robin", undefined, undefined, undefined]);
    expect(slots.map((s) => s.forkedFrom?.slotId)).toEqual(["", "slot_1", undefined, undefined]);
  });
});
