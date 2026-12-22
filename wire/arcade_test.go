package wire_test

import (
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	arcadev1 "github.com/Work-Fort/Proto/gen/go/workfort/arcade/v1"
	"github.com/Work-Fort/Proto/wire"
)

const saveNotFound = "no such save, or it isn't yours"

func arcadeBuild(n string) *arcadev1.SaveBuild {
	return &arcadev1.SaveBuild{ProjectId: "prj_moose", GameId: "game_antler_dash", BundleDigest: sha256Hex("build " + n)}
}

func arcadeFile(path, content string) *arcadev1.SaveFile {
	return &arcadev1.SaveFile{Path: path, Sha256: sha256Hex(content), Size: int64(len(content))}
}

// arcadeSamples are the workfort.arcade.v1 bodies. Kaz saves on two devices;
// Robin is a tester.
func arcadeSamples() map[string]proto.Message {
	at := func(d time.Duration) *timestamppb.Timestamp { return timestamppb.New(firedAt.Add(d)) }
	rev := func(n int64) *int64 { return &n }
	kaz := &arcadev1.SavePlayer{UserId: "usr_1", DisplayName: "Kaz"}
	robin := &arcadev1.SavePlayer{UserId: "usr_2", DisplayName: "Robin"}
	buildA, buildB := arcadeBuild("a"), arcadeBuild("b")
	grant := &arcadev1.SaveGrant{UserId: "usr_1", Build: buildA, SlotId: "slot_1", Host: "slot-1.games.example.com"}
	files := []*arcadev1.SaveFile{
		arcadeFile("empty.flag", ""),
		arcadeFile("world/größe.json", `{"level":3}`),
	}
	current := &arcadev1.SaveSnapshot{
		Id: "snap_2", SlotId: "slot_1", Revision: 2, BaseRevision: 1, Files: files, CreatedAt: at(time.Hour),
	}
	conflict := &arcadev1.SaveSnapshot{
		Id: "snap_3", SlotId: "slot_1", BaseRevision: 1, Conflict: true, CreatedAt: at(2 * time.Hour),
		Files: []*arcadev1.SaveFile{arcadeFile("world/größe.json", `{"level":4}`)},
	}
	own := &arcadev1.SaveSlot{
		Id: "slot_1", Build: buildA, Label: "Main run", CreatedAt: at(0), UpdatedAt: at(time.Hour),
		CurrentRevision: 2, ConflictCount: 1,
	}
	forked := &arcadev1.SaveSlot{
		Id: "slot_2", Build: buildB, Label: "Main run (new build)", CreatedAt: at(3 * time.Hour), UpdatedAt: at(3 * time.Hour),
		CurrentRevision: 1, ForkedFrom: &arcadev1.SaveOrigin{SlotId: "slot_1", Build: buildA},
	}
	// Accepted from Robin: the source build shows, Robin's slot ID doesn't.
	shared := &arcadev1.SaveSlot{
		Id: "slot_3", Build: buildB, Label: "Boss fight", CreatedAt: at(4 * time.Hour), UpdatedAt: at(4 * time.Hour),
		CurrentRevision: 1, ForkedFrom: &arcadev1.SaveOrigin{Build: buildA}, SharedBy: robin,
	}
	empty := &arcadev1.SaveSlot{Id: "slot_4", Build: buildB, Label: "New game", CreatedAt: at(0), UpdatedAt: at(0)}
	invitation := &arcadev1.SaveInvitation{
		Id: "inv_1", Sender: robin, Recipient: kaz, Label: "Boss fight", SourceBuild: buildA, DestinationBuild: buildB,
		Size: 11, State: "pending", CreatedAt: at(0), ExpiresAt: at(7 * 24 * time.Hour),
	}
	declined := proto.CloneOf(invitation)
	declined.Id, declined.State = "inv_2", "declined"

	return map[string]proto.Message{
		"arcade/v1/list_save_slots_request.json": &arcadev1.ListSaveSlotsRequest{
			ProjectId: "prj_moose", GameId: "game_antler_dash", BundleDigest: buildA.BundleDigest,
			LabelQuery: "main", ConflictsOnly: true, PageSize: 50, PageToken: "p2",
		},
		"arcade/v1/list_save_slots_response.json": &arcadev1.ListSaveSlotsResponse{
			Slots: []*arcadev1.SaveSlot{shared, forked, own, empty}, NextPageToken: "p2",
		},
		"arcade/v1/list_save_snapshots_response.json": &arcadev1.ListSaveSnapshotsResponse{
			Snapshots: []*arcadev1.SaveSnapshot{conflict, current}, NextPageToken: "p2",
		},
		"arcade/v1/fork_save_snapshot_request.json": &arcadev1.ForkSaveSnapshotRequest{
			SnapshotId: "snap_2", Destination: buildB, Label: "Main run (new build)",
		},
		"arcade/v1/fork_save_snapshot_response.json": &arcadev1.ForkSaveSnapshotResponse{Slot: forked},
		"arcade/v1/share_save_snapshot_request.json": &arcadev1.ShareSaveSnapshotRequest{
			SnapshotId: "snap_2", RecipientUserIds: []string{"usr_2", "usr_3"}, Destination: buildB, ExpiresAt: at(7 * 24 * time.Hour),
		},
		"arcade/v1/list_save_invitations_response.json": &arcadev1.ListSaveInvitationsResponse{
			Invitations: []*arcadev1.SaveInvitation{invitation, declined}, NextPageToken: "p2",
		},
		"arcade/v1/accept_save_invitation_request.json": &arcadev1.AcceptSaveInvitationRequest{
			InvitationId: "inv_1", Label: "Boss fight", IdempotencyKey: "accept-1",
		},
		"arcade/v1/accept_save_invitation_response.json":  &arcadev1.AcceptSaveInvitationResponse{Slot: shared},
		"arcade/v1/decline_save_invitation_response.json": &arcadev1.DeclineSaveInvitationResponse{Invitation: declined},
		"arcade/v1/load_save_request.json":                &arcadev1.LoadSaveRequest{Grant: grant},
		"arcade/v1/load_save_response.json":               &arcadev1.LoadSaveResponse{Snapshot: current},
		"arcade/v1/load_save_response_empty.json":         &arcadev1.LoadSaveResponse{},
		"arcade/v1/begin_save_request.json": &arcadev1.BeginSaveRequest{
			Grant: grant, ExpectedRevision: rev(1), Files: files, IdempotencyKey: "save-1",
		},
		"arcade/v1/begin_save_request_first.json": &arcadev1.BeginSaveRequest{
			Grant: grant, ExpectedRevision: rev(0), Files: files, IdempotencyKey: "save-0",
		},
		"arcade/v1/begin_save_response.json": &arcadev1.BeginSaveResponse{
			SaveId: "sav_1", MissingSha256: []string{files[1].Sha256}, ExpiresAt: at(time.Hour),
		},
		"arcade/v1/complete_save_response.json": &arcadev1.CompleteSaveResponse{Snapshot: current},
		"arcade/v1/save_error_not_found.json":   &arcadev1.SaveError{Code: "not_found", Message: saveNotFound},
		"arcade/v1/save_error_stale_revision.json": &arcadev1.SaveError{
			Code: "stale_revision", Message: "another device saved first; this save was kept separately",
			Conflict: &arcadev1.SaveConflict{SnapshotId: "snap_3", CurrentRevision: 2},
		},
		"arcade/v1/save_error_wrong_game.json": &arcadev1.SaveError{
			Code: "wrong_game", Message: "a save can only continue in a build of the same game",
		},
		"arcade/v1/save_error_too_large.json": &arcadev1.SaveError{Code: "too_large", Message: "a save can be at most 32 MiB"},
		"arcade/v1/save_error_too_many_requests.json": &arcadev1.SaveError{
			Code: "too_many_requests", Message: "too many saves, try again in 30 seconds", RetryAfterSeconds: 30,
		},
	}
}

func arcadeMethods(t *testing.T, file protoreflect.FileDescriptor, service string) []string {
	t.Helper()
	svc := file.Services().ByName(protoreflect.Name(service))
	if svc == nil {
		t.Fatalf("no service %s", service)
	}
	var names []string
	for i := range svc.Methods().Len() {
		names = append(names, string(svc.Methods().Get(i).Name()))
	}
	return names
}

// A game must never be able to list, fork, share or delete.
func TestArcadeRuntimeLoadsAndSavesOnly(t *testing.T) {
	file := arcadev1.File_workfort_arcade_v1_runtime_proto
	want := []string{"LoadSave", "LoadSaveFile", "BeginSave", "UploadSaveFile", "CompleteSave"}
	if got := arcadeMethods(t, file, "RuntimeSaveService"); !slices.Equal(got, want) {
		t.Errorf("runtime methods = %v, want %v", got, want)
	}
	// Every call is bound to one player, build and slot.
	methods := file.Services().Get(0).Methods()
	for i := range methods.Len() {
		grant := methods.Get(i).Input().Fields().ByName("grant")
		if grant == nil || grant.Message().Name() != "SaveGrant" {
			t.Errorf("%s has no SaveGrant", methods.Get(i).Name())
		}
	}
}

// The player comes from the sign-in, so no player request can name one. Only
// sharing names other people.
func TestArcadePlayerRequestsNameNoPlayer(t *testing.T) {
	file := arcadev1.File_workfort_arcade_v1_player_proto
	arcadeMethods(t, file, "PlayerSaveService")
	methods := file.Services().Get(0).Methods()
	for i := range methods.Len() {
		fields := methods.Get(i).Input().Fields()
		for j := range fields.Len() {
			f := fields.Get(j)
			if f.FullName() == "workfort.arcade.v1.ShareSaveSnapshotRequest.recipient_user_ids" {
				continue
			}
			if name := string(f.Name()); strings.Contains(name, "user") || strings.Contains(name, "player") || name == "grant" {
				t.Errorf("%s names a player", f.FullName())
			}
		}
	}
}

func TestArcadeImportsNoOtherWorkFortPackage(t *testing.T) {
	for _, file := range []protoreflect.FileDescriptor{
		arcadev1.File_workfort_arcade_v1_save_proto,
		arcadev1.File_workfort_arcade_v1_player_proto,
		arcadev1.File_workfort_arcade_v1_runtime_proto,
	} {
		for i := range file.Imports().Len() {
			path := file.Imports().Get(i).Path()
			if !strings.HasPrefix(path, "workfort/arcade/v1/") && !strings.HasPrefix(path, "google/protobuf/") {
				t.Errorf("%s imports %s", file.Path(), path)
			}
		}
	}
}

func TestArcadePresence(t *testing.T) {
	raw, err := wire.Marshal(arcadeSamples()["arcade/v1/begin_save_request_first.json"])
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(raw), `"expected_revision":"0"`) {
		t.Errorf("revision 0 is lost: %s", raw)
	}
	var begin arcadev1.BeginSaveRequest
	if err := wire.Unmarshal([]byte(`{"idempotency_key":"k"}`), &begin); err != nil {
		t.Fatal(err)
	}
	if begin.ExpectedRevision != nil {
		t.Error("a missing expected_revision must stay unset")
	}
	var slot arcadev1.SaveSlot
	if err := wire.Unmarshal([]byte(`{"id":"slot_1"}`), &slot); err != nil {
		t.Fatal(err)
	}
	if slot.SharedBy != nil || slot.ForkedFrom != nil {
		t.Error("an own slot must have no origin and nobody who shared it")
	}
}

// arcadeModel is a small model of the ownership and conflict rules in
// save.proto. It shows that the messages can express them; the real checks
// belong to the service's own tests.
type arcadeModel struct {
	slotOwner map[string]string // slot ID -> user ID
	invitedTo map[string]string // invitation ID -> user ID
	revision  int64
}

func (m *arcadeModel) deleteSlot(caller string, req *arcadev1.DeleteSaveSlotRequest) *arcadev1.SaveError {
	if owner, ok := m.slotOwner[req.SlotId]; !ok || owner != caller {
		return &arcadev1.SaveError{Code: "not_found", Message: saveNotFound}
	}
	return nil
}

func (m *arcadeModel) accept(caller string, req *arcadev1.AcceptSaveInvitationRequest) *arcadev1.SaveError {
	if to, ok := m.invitedTo[req.InvitationId]; !ok || to != caller {
		return &arcadev1.SaveError{Code: "not_found", Message: saveNotFound}
	}
	return nil
}

func (m *arcadeModel) save(req *arcadev1.BeginSaveRequest) *arcadev1.SaveError {
	if owner, ok := m.slotOwner[req.Grant.SlotId]; !ok || owner != req.Grant.UserId {
		return &arcadev1.SaveError{Code: "not_found", Message: saveNotFound}
	}
	if req.GetExpectedRevision() != m.revision {
		return &arcadev1.SaveError{Code: "stale_revision", Conflict: &arcadev1.SaveConflict{
			SnapshotId: "snap_kept", CurrentRevision: m.revision,
		}}
	}
	m.revision++
	return nil
}

func TestArcadeSecondPlayerIsRefused(t *testing.T) {
	m := &arcadeModel{
		slotOwner: map[string]string{"slot_1": "usr_1"},
		invitedTo: map[string]string{"inv_1": "usr_2"},
	}
	body := func(e *arcadev1.SaveError) string {
		if e == nil {
			return ""
		}
		raw, err := wire.Marshal(e)
		if err != nil {
			t.Fatal(err)
		}
		return string(raw)
	}
	deleteSlot := func(caller, id string) string {
		return body(m.deleteSlot(caller, &arcadev1.DeleteSaveSlotRequest{SlotId: id}))
	}
	accept := func(caller, id string) string {
		return body(m.accept(caller, &arcadev1.AcceptSaveInvitationRequest{InvitationId: id, IdempotencyKey: "k"}))
	}
	save := func(user, slot string) string {
		return body(m.save(&arcadev1.BeginSaveRequest{
			Grant: &arcadev1.SaveGrant{UserId: user, SlotId: slot}, ExpectedRevision: proto.Int64(0), IdempotencyKey: "k",
		}))
	}
	want := body(arcadeSamples()["arcade/v1/save_error_not_found.json"].(*arcadev1.SaveError))
	// "Not yours" and "doesn't exist" must be the same bytes.
	for name, got := range map[string]string{
		"delete another player's slot":      deleteSlot("usr_2", "slot_1"),
		"delete a missing slot":             deleteSlot("usr_2", "slot_x"),
		"accept another player's invite":    accept("usr_3", "inv_1"),
		"accept a missing invite":           accept("usr_3", "inv_x"),
		"save to another player's slot":     save("usr_2", "slot_1"),
		"save to a slot that doesn't exist": save("usr_2", "slot_x"),
	} {
		if got != want {
			t.Errorf("%s: got %s, want %s", name, got, want)
		}
	}
	// The rightful callers pass.
	if e := deleteSlot("usr_1", "slot_1") + accept("usr_2", "inv_1") + save("usr_1", "slot_1"); e != "" {
		t.Errorf("rightful caller refused: %s", e)
	}
	// Two devices from the same revision: the second gets the typed conflict,
	// and the current revision stays.
	stale := save("usr_1", "slot_1")
	if stale != `{"code":"stale_revision","conflict":{"snapshot_id":"snap_kept","current_revision":"1"}}` {
		t.Errorf("stale save: %s", stale)
	}
	if m.revision != 1 {
		t.Errorf("a stale save moved the revision to %d", m.revision)
	}
}
