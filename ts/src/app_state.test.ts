import { fromJsonString, isFieldSet, type DescMessage } from "@bufbuild/protobuf";
import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  AcceptAppStateInvitationRequestSchema,
  AcceptAppStateInvitationResponseSchema,
  BeginAppStateWriteRequestSchema,
  BeginAppStateWriteResponseSchema,
  CompleteAppStateWriteResponseSchema,
  DeclineAppStateInvitationResponseSchema,
  ForkAppStateSnapshotRequestSchema,
  ForkAppStateSnapshotResponseSchema,
  ListAppStateInvitationsResponseSchema,
  ListAppStateSlotsRequestSchema,
  ListAppStateSlotsResponseSchema,
  ListAppStateSnapshotsResponseSchema,
  LoadAppStateRequestSchema,
  LoadAppStateResponseSchema,
  UserAppStateService,
  RuntimeAppStateService,
  AppStateErrorSchema,
  ShareAppStateSnapshotRequestSchema,
  fromWireJson,
  toWireJson,
} from "./index.js";

const dir = new URL("../../samples/combine/v1/app_state/", import.meta.url);
const sample = (name: string) => readFileSync(new URL(`${name}.json`, dir), "utf8");
const read = <D extends DescMessage>(schema: D, name: string) =>
  fromJsonString(schema, sample(name));

const samples: Record<string, DescMessage> = {
  accept_app_state_invitation_request: AcceptAppStateInvitationRequestSchema,
  accept_app_state_invitation_response: AcceptAppStateInvitationResponseSchema,
  begin_app_state_write_request: BeginAppStateWriteRequestSchema,
  begin_app_state_write_request_first: BeginAppStateWriteRequestSchema,
  begin_app_state_write_response: BeginAppStateWriteResponseSchema,
  complete_app_state_write_response: CompleteAppStateWriteResponseSchema,
  decline_app_state_invitation_response: DeclineAppStateInvitationResponseSchema,
  fork_app_state_snapshot_request: ForkAppStateSnapshotRequestSchema,
  fork_app_state_snapshot_response: ForkAppStateSnapshotResponseSchema,
  list_app_state_invitations_response: ListAppStateInvitationsResponseSchema,
  list_app_state_slots_request: ListAppStateSlotsRequestSchema,
  list_app_state_slots_response: ListAppStateSlotsResponseSchema,
  list_app_state_snapshots_response: ListAppStateSnapshotsResponseSchema,
  load_app_state_request: LoadAppStateRequestSchema,
  load_app_state_response: LoadAppStateResponseSchema,
  load_app_state_response_empty: LoadAppStateResponseSchema,
  app_state_error_not_found: AppStateErrorSchema,
  app_state_error_stale_revision: AppStateErrorSchema,
  app_state_error_too_large: AppStateErrorSchema,
  app_state_error_too_many_requests: AppStateErrorSchema,
  app_state_error_wrong_app: AppStateErrorSchema,
  share_app_state_snapshot_request: ShareAppStateSnapshotRequestSchema,
};

describe("combine app state", () => {
  it("round-trips every JSON sample", () => {
    expect(readdirSync(dir).sort()).toEqual(Object.keys(samples).map((n) => `${n}.json`).sort());
    for (const [name, schema] of Object.entries(samples)) {
      expect(toWireJson(schema, read(schema, name)), name).toEqual(JSON.parse(sample(name)));
    }
  });

  it("gives the app runtime load and write only", () => {
    expect(RuntimeAppStateService.methods.map((m) => m.name)).toEqual([
      "LoadAppState",
      "LoadAppStateFile",
      "BeginAppStateWrite",
      "UploadAppStateFile",
      "CompleteAppStateWrite",
    ]);
    const user = new Set(UserAppStateService.methods.map((m) => m.name));
    expect(RuntimeAppStateService.methods.filter((m) => user.has(m.name))).toEqual([]);
  });

  it("keeps revision 0 distinct from a missing one", () => {
    expect(read(BeginAppStateWriteRequestSchema, "begin_app_state_write_request_first").expectedRevision).toBe(0n);
    const missing = fromWireJson(BeginAppStateWriteRequestSchema, { idempotency_key: "k" });
    expect(isFieldSet(missing, BeginAppStateWriteRequestSchema.field.expectedRevision)).toBe(false);
  });

  it("types a conflict with the kept snapshot and the unchanged revision", () => {
    const error = read(AppStateErrorSchema, "app_state_error_stale_revision");
    expect(error.conflict?.snapshotId).toBe("snap_3");
    expect(error.conflict?.currentRevision).toBe(2n);
    const { snapshots } = read(ListAppStateSnapshotsResponseSchema, "list_app_state_snapshots_response");
    expect(snapshots.map((s) => [s.id, s.conflict, s.revision])).toEqual([
      ["snap_3", true, 0n],
      ["snap_2", false, 2n],
    ]);
    expect(read(AppStateErrorSchema, "app_state_error_not_found").conflict).toBeUndefined();
  });

  it("shows who shared a snapshot, and never their slot", () => {
    const { slots } = read(ListAppStateSlotsResponseSchema, "list_app_state_slots_response");
    expect(slots.map((s) => s.sharedBy?.displayName)).toEqual(["Robin", undefined, undefined, undefined]);
    expect(slots.map((s) => s.forkedFrom?.slotId)).toEqual(["", "slot_1", undefined, undefined]);
  });
});
