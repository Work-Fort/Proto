# workfort.arcade.v1 audit

Audited 2026-12-22 at `79ee17c` (after `v0.30.0`), for wi_417f6f32.

**Result: retire all of `workfort.arcade.v1`.** Nothing in it is specific to
games. It describes one user's app state (slots, snapshots, conflicts, sharing
and the runtime load/write calls), and `workfort.combine.v1` has had a generic
version of every type since `v0.28.0` ([#33](https://github.com/Work-Fort/Proto/pull/33)):
[`app_state.proto`](../proto/workfort/combine/v1/app_state.proto),
[`app_state_user.proto`](../proto/workfort/combine/v1/app_state_user.proto) and
[`app_state_runtime.proto`](../proto/workfort/combine/v1/app_state_runtime.proto).

| Decision | Count |
|---|---|
| Generic, still to be moved | 0 |
| Catalog (product-specific) | 0 |
| Retire, generic version exists | 46 messages (115 fields), 2 services (18 rpcs) |

There are no enums. New code uses the `combine.v1` types. The `arcade.v1`
declarations stay, deprecated, until wi_313de8cb removes them: that is a
breaking change and needs Kaz's authorization.

## What differs from the generic version

Field numbers, types and order are the same in all 46 messages. These things
differ, so a client changes more than its imports:

| | `arcade.v1` | `combine.v1` |
|---|---|---|
| App ID field (2 messages) | `game_id` | `app_id` |
| Upload ID field (3 messages) | `save_id` | `write_id` |
| Error code | `wrong_game` | `wrong_app` |
| Error code | `invalid_save` | `invalid_state` |
| Signed-in user's routes | `/arcade/v1/player/…` | `/combine/v1/app-state/user/…` |
| Gateway's routes | `/arcade/v1/runtime/…` | `/combine/v1/app-state/runtime/…` |
| Delete everything | `…/delete-all-saves` | `…/delete-all` |
| Gateway's upload path | `…/saves/{save_id}/…` | `…/writes/{write_id}/…` |
| Grant header | `Arcade-Save-Grant` | `Combine-App-State-Grant` |

## Who uses it

Searched on 2026-12-22 for the package and every type name, on the default
branch and all unmerged branches of the 12 other WorkFort repositories in
Combine:

- **Default branches:** no use.
- **Unmerged branches:** only Combine's `feat/arcade-slots` (wi_5921ffe6, on
  hold), in `internal/arcade`. It has to move to the `combine.v1` types and
  routes before it merges.

Not covered: users outside WorkFort. `@workfort/proto` is on the public npm
registry and exports these types.

## What wi_313de8cb removes for this package

- `proto/workfort/arcade/` and its generated Go, TypeScript and Rust code.
- `samples/arcade/` and its rows in `samples/README.md`. `samples/combine/v1/app_state/`
  has the generic versions.
- `wire/arcade_test.go`, `ts/src/arcade.test.ts` and `rust/tests/arcade.rs`,
  and the use of `arcadeSamples` in `wire/samples_test.go`.
- The three `arcade` exports in `ts/src/index.ts`, and the mentions in
  `README.md` and `ts/README.md`.
- The 76 `arcade` entries in `domain-neutrality.conf` (71 `decl`, 2 `file`,
  3 `package`).

## Where a product-specific type would live

Asked in #workfort#2973, not answered yet. Nothing needs a home today, so this
only sets the rule for later and blocks neither wi_5921ffe6 nor wi_313de8cb.
Recommended: a separate root in this repository, created when the first such
type appears. Its packages may import service packages; service packages never
import them. The domain guard keeps no exemption for it under `proto/`.

## Every type

A field with an arrow is renamed. All other fields keep their name.

### `save.proto`

| `arcade.v1` type | Fields | Decision | Use instead, in `combine.v1` |
|---|---|---|---|
| `SaveBuild` | `project_id`, `game_id` → `app_id`, `bundle_digest` | Retire | `AppStateBuild` |
| `SavePlayer` | `user_id`, `display_name` | Retire | `AppStateUser` |
| `SaveFile` | `path`, `sha256`, `size` | Retire | `AppStateFile` |
| `SaveSnapshot` | `id`, `slot_id`, `revision`, `files`, `created_at`, `conflict`, `base_revision` | Retire | `AppStateSnapshot` |
| `SaveOrigin` | `slot_id`, `build` | Retire | `AppStateOrigin` |
| `SaveSlot` | `id`, `build`, `label`, `created_at`, `updated_at`, `current_revision`, `forked_from`, `shared_by`, `conflict_count` | Retire | `AppStateSlot` |
| `SaveConflict` | `snapshot_id`, `current_revision` | Retire | `AppStateConflict` |
| `SaveError` | `code`, `message`, `conflict`, `retry_after_seconds` | Retire | `AppStateError` |

### `player.proto`

| `arcade.v1` type | Fields | Decision | Use instead, in `combine.v1` |
|---|---|---|---|
| service `PlayerSaveService` | 13 rpcs, below | Retire | `UserAppStateService` |
| `ListSaveSlotsRequest` | `project_id`, `game_id` → `app_id`, `bundle_digest`, `label_query`, `conflicts_only`, `page_size`, `page_token` | Retire | `ListAppStateSlotsRequest` |
| `ListSaveSlotsResponse` | `slots`, `next_page_token` | Retire | `ListAppStateSlotsResponse` |
| `CreateSaveSlotRequest` | `build`, `label` | Retire | `CreateAppStateSlotRequest` |
| `CreateSaveSlotResponse` | `slot` | Retire | `CreateAppStateSlotResponse` |
| `RenameSaveSlotRequest` | `slot_id`, `label` | Retire | `RenameAppStateSlotRequest` |
| `RenameSaveSlotResponse` | `slot` | Retire | `RenameAppStateSlotResponse` |
| `DeleteSaveSlotRequest` | `slot_id` | Retire | `DeleteAppStateSlotRequest` |
| `DeleteSaveSlotResponse` | none | Retire | `DeleteAppStateSlotResponse` |
| `DeleteAllSavesRequest` | none | Retire | `DeleteAllAppStateRequest` |
| `DeleteAllSavesResponse` | none | Retire | `DeleteAllAppStateResponse` |
| `ListSaveSnapshotsRequest` | `slot_id`, `conflicts_only`, `page_size`, `page_token` | Retire | `ListAppStateSnapshotsRequest` |
| `ListSaveSnapshotsResponse` | `snapshots`, `next_page_token` | Retire | `ListAppStateSnapshotsResponse` |
| `ForkSaveSnapshotRequest` | `snapshot_id`, `destination`, `label` | Retire | `ForkAppStateSnapshotRequest` |
| `ForkSaveSnapshotResponse` | `slot` | Retire | `ForkAppStateSnapshotResponse` |
| `DiscardSaveConflictRequest` | `snapshot_id` | Retire | `DiscardAppStateConflictRequest` |
| `DiscardSaveConflictResponse` | none | Retire | `DiscardAppStateConflictResponse` |
| `SaveInvitation` | `id`, `sender`, `recipient`, `snapshot_id`, `label`, `source_build`, `destination_build`, `size`, `state`, `created_at`, `expires_at` | Retire | `AppStateInvitation` |
| `ShareSaveSnapshotRequest` | `snapshot_id`, `recipient_user_ids`, `destination`, `expires_at` | Retire | `ShareAppStateSnapshotRequest` |
| `ShareSaveSnapshotResponse` | `invitations` | Retire | `ShareAppStateSnapshotResponse` |
| `ListSaveInvitationsRequest` | `direction`, `state`, `snapshot_id`, `page_size`, `page_token` | Retire | `ListAppStateInvitationsRequest` |
| `ListSaveInvitationsResponse` | `invitations`, `next_page_token` | Retire | `ListAppStateInvitationsResponse` |
| `WithdrawSaveInvitationRequest` | `invitation_id` | Retire | `WithdrawAppStateInvitationRequest` |
| `WithdrawSaveInvitationResponse` | `invitation` | Retire | `WithdrawAppStateInvitationResponse` |
| `AcceptSaveInvitationRequest` | `invitation_id`, `label`, `idempotency_key` | Retire | `AcceptAppStateInvitationRequest` |
| `AcceptSaveInvitationResponse` | `slot` | Retire | `AcceptAppStateInvitationResponse` |
| `DeclineSaveInvitationRequest` | `invitation_id` | Retire | `DeclineAppStateInvitationRequest` |
| `DeclineSaveInvitationResponse` | `invitation` | Retire | `DeclineAppStateInvitationResponse` |

| `PlayerSaveService` rpc | Decision | `UserAppStateService` rpc |
|---|---|---|
| `ListSaveSlots` | Retire | `ListAppStateSlots` |
| `CreateSaveSlot` | Retire | `CreateAppStateSlot` |
| `RenameSaveSlot` | Retire | `RenameAppStateSlot` |
| `DeleteSaveSlot` | Retire | `DeleteAppStateSlot` |
| `DeleteAllSaves` | Retire | `DeleteAllAppState` |
| `ListSaveSnapshots` | Retire | `ListAppStateSnapshots` |
| `ForkSaveSnapshot` | Retire | `ForkAppStateSnapshot` |
| `DiscardSaveConflict` | Retire | `DiscardAppStateConflict` |
| `ShareSaveSnapshot` | Retire | `ShareAppStateSnapshot` |
| `ListSaveInvitations` | Retire | `ListAppStateInvitations` |
| `WithdrawSaveInvitation` | Retire | `WithdrawAppStateInvitation` |
| `AcceptSaveInvitation` | Retire | `AcceptAppStateInvitation` |
| `DeclineSaveInvitation` | Retire | `DeclineAppStateInvitation` |

### `runtime.proto`

| `arcade.v1` type | Fields | Decision | Use instead, in `combine.v1` |
|---|---|---|---|
| service `RuntimeSaveService` | 5 rpcs, below | Retire | `RuntimeAppStateService` |
| `SaveGrant` | `user_id`, `build`, `slot_id`, `host` | Retire | `AppStateGrant` |
| `LoadSaveRequest` | `grant` | Retire | `LoadAppStateRequest` |
| `LoadSaveResponse` | `snapshot` | Retire | `LoadAppStateResponse` |
| `LoadSaveFileRequest` | `grant`, `snapshot_id`, `sha256` | Retire | `LoadAppStateFileRequest` |
| `LoadSaveFileResponse` | none | Retire | `LoadAppStateFileResponse` |
| `BeginSaveRequest` | `grant`, `expected_revision`, `files`, `idempotency_key` | Retire | `BeginAppStateWriteRequest` |
| `BeginSaveResponse` | `save_id` → `write_id`, `missing_sha256`, `expires_at`, `snapshot` | Retire | `BeginAppStateWriteResponse` |
| `UploadSaveFileRequest` | `grant`, `save_id` → `write_id`, `sha256` | Retire | `UploadAppStateFileRequest` |
| `UploadSaveFileResponse` | `sha256`, `size` | Retire | `UploadAppStateFileResponse` |
| `CompleteSaveRequest` | `grant`, `save_id` → `write_id` | Retire | `CompleteAppStateWriteRequest` |
| `CompleteSaveResponse` | `snapshot` | Retire | `CompleteAppStateWriteResponse` |

| `RuntimeSaveService` rpc | Decision | `RuntimeAppStateService` rpc |
|---|---|---|
| `LoadSave` | Retire | `LoadAppState` |
| `LoadSaveFile` | Retire | `LoadAppStateFile` |
| `BeginSave` | Retire | `BeginAppStateWrite` |
| `UploadSaveFile` | Retire | `UploadAppStateFile` |
| `CompleteSave` | Retire | `CompleteAppStateWrite` |
