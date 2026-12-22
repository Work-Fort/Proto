package wire_test

import (
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	"github.com/Work-Fort/Proto/wire"
)

const appStateNotFound = "no such app state, or it isn't yours"

func appStateBuild(n string) *combinev1.AppStateBuild {
	return &combinev1.AppStateBuild{ProjectId: "prj_moose", AppId: "app_antler_dash", BundleDigest: sha256Hex("build " + n)}
}

func appStateFile(path, content string) *combinev1.AppStateFile {
	return &combinev1.AppStateFile{Path: path, Sha256: sha256Hex(content), Size: int64(len(content))}
}

// appStateSamples are the workfort.combine.v1 app state bodies. Kaz writes on two devices;
// Robin is a tester.
func appStateSamples() map[string]proto.Message {
	at := func(d time.Duration) *timestamppb.Timestamp { return timestamppb.New(firedAt.Add(d)) }
	rev := func(n int64) *int64 { return &n }
	kaz := &combinev1.AppStateUser{UserId: "usr_1", DisplayName: "Kaz"}
	robin := &combinev1.AppStateUser{UserId: "usr_2", DisplayName: "Robin"}
	buildA, buildB := appStateBuild("a"), appStateBuild("b")
	grant := &combinev1.AppStateGrant{UserId: "usr_1", Build: buildA, SlotId: "slot_1", Host: "slot-1.apps.example.com"}
	files := []*combinev1.AppStateFile{
		appStateFile("empty.flag", ""),
		appStateFile("world/größe.json", `{"level":3}`),
	}
	current := &combinev1.AppStateSnapshot{
		Id: "snap_2", SlotId: "slot_1", Revision: 2, BaseRevision: 1, Files: files, CreatedAt: at(time.Hour),
	}
	conflict := &combinev1.AppStateSnapshot{
		Id: "snap_3", SlotId: "slot_1", BaseRevision: 1, Conflict: true, CreatedAt: at(2 * time.Hour),
		Files: []*combinev1.AppStateFile{appStateFile("world/größe.json", `{"level":4}`)},
	}
	own := &combinev1.AppStateSlot{
		Id: "slot_1", Build: buildA, Label: "Main run", CreatedAt: at(0), UpdatedAt: at(time.Hour),
		CurrentRevision: 2, ConflictCount: 1,
	}
	forked := &combinev1.AppStateSlot{
		Id: "slot_2", Build: buildB, Label: "Main run (new build)", CreatedAt: at(3 * time.Hour), UpdatedAt: at(3 * time.Hour),
		CurrentRevision: 1, ForkedFrom: &combinev1.AppStateOrigin{SlotId: "slot_1", Build: buildA},
	}
	// Accepted from Robin: the source build shows, Robin's slot ID doesn't.
	shared := &combinev1.AppStateSlot{
		Id: "slot_3", Build: buildB, Label: "Shared draft", CreatedAt: at(4 * time.Hour), UpdatedAt: at(4 * time.Hour),
		CurrentRevision: 1, ForkedFrom: &combinev1.AppStateOrigin{Build: buildA}, SharedBy: robin,
	}
	empty := &combinev1.AppStateSlot{Id: "slot_4", Build: buildB, Label: "Fresh start", CreatedAt: at(0), UpdatedAt: at(0)}
	invitation := &combinev1.AppStateInvitation{
		Id: "inv_1", Sender: robin, Recipient: kaz, Label: "Shared draft", SourceBuild: buildA, DestinationBuild: buildB,
		Size: 11, State: "pending", CreatedAt: at(0), ExpiresAt: at(7 * 24 * time.Hour),
	}
	declined := proto.CloneOf(invitation)
	declined.Id, declined.State = "inv_2", "declined"

	return map[string]proto.Message{
		"combine/v1/app_state/list_app_state_slots_request.json": &combinev1.ListAppStateSlotsRequest{
			ProjectId: "prj_moose", AppId: "app_antler_dash", BundleDigest: buildA.BundleDigest,
			LabelQuery: "main", ConflictsOnly: true, PageSize: 50, PageToken: "p2",
		},
		"combine/v1/app_state/list_app_state_slots_response.json": &combinev1.ListAppStateSlotsResponse{
			Slots: []*combinev1.AppStateSlot{shared, forked, own, empty}, NextPageToken: "p2",
		},
		"combine/v1/app_state/list_app_state_snapshots_response.json": &combinev1.ListAppStateSnapshotsResponse{
			Snapshots: []*combinev1.AppStateSnapshot{conflict, current}, NextPageToken: "p2",
		},
		"combine/v1/app_state/fork_app_state_snapshot_request.json": &combinev1.ForkAppStateSnapshotRequest{
			SnapshotId: "snap_2", Destination: buildB, Label: "Main run (new build)",
		},
		"combine/v1/app_state/fork_app_state_snapshot_response.json": &combinev1.ForkAppStateSnapshotResponse{Slot: forked},
		"combine/v1/app_state/share_app_state_snapshot_request.json": &combinev1.ShareAppStateSnapshotRequest{
			SnapshotId: "snap_2", RecipientUserIds: []string{"usr_2", "usr_3"}, Destination: buildB, ExpiresAt: at(7 * 24 * time.Hour),
		},
		"combine/v1/app_state/list_app_state_invitations_response.json": &combinev1.ListAppStateInvitationsResponse{
			Invitations: []*combinev1.AppStateInvitation{invitation, declined}, NextPageToken: "p2",
		},
		"combine/v1/app_state/accept_app_state_invitation_request.json": &combinev1.AcceptAppStateInvitationRequest{
			InvitationId: "inv_1", Label: "Shared draft", IdempotencyKey: "accept-1",
		},
		"combine/v1/app_state/accept_app_state_invitation_response.json":  &combinev1.AcceptAppStateInvitationResponse{Slot: shared},
		"combine/v1/app_state/decline_app_state_invitation_response.json": &combinev1.DeclineAppStateInvitationResponse{Invitation: declined},
		"combine/v1/app_state/load_app_state_request.json":                &combinev1.LoadAppStateRequest{Grant: grant},
		"combine/v1/app_state/load_app_state_response.json":               &combinev1.LoadAppStateResponse{Snapshot: current},
		"combine/v1/app_state/load_app_state_response_empty.json":         &combinev1.LoadAppStateResponse{},
		"combine/v1/app_state/begin_app_state_write_request.json": &combinev1.BeginAppStateWriteRequest{
			Grant: grant, ExpectedRevision: rev(1), Files: files, IdempotencyKey: "write-1",
		},
		"combine/v1/app_state/begin_app_state_write_request_first.json": &combinev1.BeginAppStateWriteRequest{
			Grant: grant, ExpectedRevision: rev(0), Files: files, IdempotencyKey: "write-0",
		},
		"combine/v1/app_state/begin_app_state_write_response.json": &combinev1.BeginAppStateWriteResponse{
			WriteId: "wrt_1", MissingSha256: []string{files[1].Sha256}, ExpiresAt: at(time.Hour),
		},
		"combine/v1/app_state/complete_app_state_write_response.json": &combinev1.CompleteAppStateWriteResponse{Snapshot: current},
		"combine/v1/app_state/app_state_error_not_found.json":         &combinev1.AppStateError{Code: "not_found", Message: appStateNotFound},
		"combine/v1/app_state/app_state_error_stale_revision.json": &combinev1.AppStateError{
			Code: "stale_revision", Message: "another device wrote first; this write was kept separately",
			Conflict: &combinev1.AppStateConflict{SnapshotId: "snap_3", CurrentRevision: 2},
		},
		"combine/v1/app_state/app_state_error_wrong_app.json": &combinev1.AppStateError{
			Code: "wrong_app", Message: "a snapshot can only continue in a build of the same app",
		},
		"combine/v1/app_state/app_state_error_too_large.json": &combinev1.AppStateError{Code: "too_large", Message: "a snapshot can be at most 32 MiB"},
		"combine/v1/app_state/app_state_error_too_many_requests.json": &combinev1.AppStateError{
			Code: "too_many_requests", Message: "too many writes, try again in 30 seconds", RetryAfterSeconds: 30,
		},
	}
}

func appStateMethods(t *testing.T, file protoreflect.FileDescriptor, service string) []string {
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

// A hosted app must never be able to list, fork, share or delete.
func TestAppStateRuntimeLoadsAndWritesOnly(t *testing.T) {
	file := combinev1.File_workfort_combine_v1_app_state_runtime_proto
	want := []string{"LoadAppState", "LoadAppStateFile", "BeginAppStateWrite", "UploadAppStateFile", "CompleteAppStateWrite"}
	if got := appStateMethods(t, file, "RuntimeAppStateService"); !slices.Equal(got, want) {
		t.Errorf("runtime methods = %v, want %v", got, want)
	}
	// Every call is bound to one user, build and slot.
	methods := file.Services().Get(0).Methods()
	for i := range methods.Len() {
		grant := methods.Get(i).Input().Fields().ByName("grant")
		if grant == nil || grant.Message().Name() != "AppStateGrant" {
			t.Errorf("%s has no AppStateGrant", methods.Get(i).Name())
		}
	}
}

// The user comes from the sign-in, so no user request can name one. Only
// sharing names other people.
func TestAppStateUserRequestsNameNoUser(t *testing.T) {
	file := combinev1.File_workfort_combine_v1_app_state_user_proto
	appStateMethods(t, file, "UserAppStateService")
	methods := file.Services().Get(0).Methods()
	for i := range methods.Len() {
		fields := methods.Get(i).Input().Fields()
		for j := range fields.Len() {
			f := fields.Get(j)
			if f.FullName() == "workfort.combine.v1.ShareAppStateSnapshotRequest.recipient_user_ids" {
				continue
			}
			if name := string(f.Name()); strings.Contains(name, "user") || name == "grant" {
				t.Errorf("%s names a user", f.FullName())
			}
		}
	}
}

// The app state contract is generic: it imports no other WorkFort package and
// names nothing after one kind of app (#nexus#1201).
func TestAppStateIsGeneric(t *testing.T) {
	product := []string{"game", "arcade", "player", "save"}
	check := func(where, name string) {
		lower := strings.ToLower(name)
		for _, word := range product {
			if strings.Contains(lower, word) {
				t.Errorf("%s: %s has product wording %q", where, name, word)
			}
		}
	}
	for _, file := range []protoreflect.FileDescriptor{
		combinev1.File_workfort_combine_v1_app_state_proto,
		combinev1.File_workfort_combine_v1_app_state_user_proto,
		combinev1.File_workfort_combine_v1_app_state_runtime_proto,
	} {
		for i := range file.Imports().Len() {
			path := file.Imports().Get(i).Path()
			if path != "workfort/combine/v1/app_state.proto" && !strings.HasPrefix(path, "google/protobuf/") {
				t.Errorf("%s imports %s", file.Path(), path)
			}
		}
		for i := range file.Messages().Len() {
			msg := file.Messages().Get(i)
			check(file.Path(), string(msg.Name()))
			for j := range msg.Fields().Len() {
				check(string(msg.FullName()), string(msg.Fields().Get(j).Name()))
			}
		}
		for i := range file.Services().Len() {
			svc := file.Services().Get(i)
			check(file.Path(), string(svc.Name()))
			for j := range svc.Methods().Len() {
				check(string(svc.FullName()), string(svc.Methods().Get(j).Name()))
			}
		}
	}
}

func TestAppStatePresence(t *testing.T) {
	raw, err := wire.Marshal(appStateSamples()["combine/v1/app_state/begin_app_state_write_request_first.json"])
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(raw), `"expected_revision":"0"`) {
		t.Errorf("revision 0 is lost: %s", raw)
	}
	var begin combinev1.BeginAppStateWriteRequest
	if err := wire.Unmarshal([]byte(`{"idempotency_key":"k"}`), &begin); err != nil {
		t.Fatal(err)
	}
	if begin.ExpectedRevision != nil {
		t.Error("a missing expected_revision must stay unset")
	}
	var slot combinev1.AppStateSlot
	if err := wire.Unmarshal([]byte(`{"id":"slot_1"}`), &slot); err != nil {
		t.Fatal(err)
	}
	if slot.SharedBy != nil || slot.ForkedFrom != nil {
		t.Error("an own slot must have no origin and nobody who shared it")
	}
}

// appStateModel is a small model of the ownership and conflict rules in
// app_state.proto. It shows that the messages can express them; the real checks
// belong to the service's own tests.
type appStateModel struct {
	slotOwner map[string]string // slot ID -> user ID
	invitedTo map[string]string // invitation ID -> user ID
	revision  int64
}

func (m *appStateModel) deleteSlot(caller string, req *combinev1.DeleteAppStateSlotRequest) *combinev1.AppStateError {
	if owner, ok := m.slotOwner[req.SlotId]; !ok || owner != caller {
		return &combinev1.AppStateError{Code: "not_found", Message: appStateNotFound}
	}
	return nil
}

func (m *appStateModel) accept(caller string, req *combinev1.AcceptAppStateInvitationRequest) *combinev1.AppStateError {
	if to, ok := m.invitedTo[req.InvitationId]; !ok || to != caller {
		return &combinev1.AppStateError{Code: "not_found", Message: appStateNotFound}
	}
	return nil
}

func (m *appStateModel) write(req *combinev1.BeginAppStateWriteRequest) *combinev1.AppStateError {
	if owner, ok := m.slotOwner[req.Grant.SlotId]; !ok || owner != req.Grant.UserId {
		return &combinev1.AppStateError{Code: "not_found", Message: appStateNotFound}
	}
	if req.GetExpectedRevision() != m.revision {
		return &combinev1.AppStateError{Code: "stale_revision", Conflict: &combinev1.AppStateConflict{
			SnapshotId: "snap_kept", CurrentRevision: m.revision,
		}}
	}
	m.revision++
	return nil
}

func TestAppStateSecondUserIsRefused(t *testing.T) {
	m := &appStateModel{
		slotOwner: map[string]string{"slot_1": "usr_1"},
		invitedTo: map[string]string{"inv_1": "usr_2"},
	}
	body := func(e *combinev1.AppStateError) string {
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
		return body(m.deleteSlot(caller, &combinev1.DeleteAppStateSlotRequest{SlotId: id}))
	}
	accept := func(caller, id string) string {
		return body(m.accept(caller, &combinev1.AcceptAppStateInvitationRequest{InvitationId: id, IdempotencyKey: "k"}))
	}
	write := func(user, slot string) string {
		return body(m.write(&combinev1.BeginAppStateWriteRequest{
			Grant: &combinev1.AppStateGrant{UserId: user, SlotId: slot}, ExpectedRevision: proto.Int64(0), IdempotencyKey: "k",
		}))
	}
	want := body(appStateSamples()["combine/v1/app_state/app_state_error_not_found.json"].(*combinev1.AppStateError))
	// "Not yours" and "doesn't exist" must be the same bytes.
	for name, got := range map[string]string{
		"delete another user's slot":         deleteSlot("usr_2", "slot_1"),
		"delete a missing slot":              deleteSlot("usr_2", "slot_x"),
		"accept another user's invite":       accept("usr_3", "inv_1"),
		"accept a missing invite":            accept("usr_3", "inv_x"),
		"write to another user's slot":       write("usr_2", "slot_1"),
		"write to a slot that doesn't exist": write("usr_2", "slot_x"),
	} {
		if got != want {
			t.Errorf("%s: got %s, want %s", name, got, want)
		}
	}
	// The rightful callers pass.
	if e := deleteSlot("usr_1", "slot_1") + accept("usr_2", "inv_1") + write("usr_1", "slot_1"); e != "" {
		t.Errorf("rightful caller refused: %s", e)
	}
	// Two devices from the same revision: the second gets the typed conflict,
	// and the current revision stays.
	stale := write("usr_1", "slot_1")
	if stale != `{"code":"stale_revision","conflict":{"snapshot_id":"snap_kept","current_revision":"1"}}` {
		t.Errorf("stale write: %s", stale)
	}
	if m.revision != 1 {
		t.Errorf("a stale write moved the revision to %d", m.revision)
	}
}
