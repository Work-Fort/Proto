package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

type profileStatusVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Frames []json.RawMessage   `json:"frames"`
	Fields map[string][]string `json:"fields"`
}

func loadProfileStatusVectors(t *testing.T) profileStatusVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_profile_status.json")
	if err != nil {
		t.Fatal(err)
	}
	var v profileStatusVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Frames) == 0 || len(v.Fields) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

func TestProfileStatusMessages(t *testing.T) {
	v := loadProfileStatusVectors(t)
	covered := map[string]bool{}
	for _, c := range v.Messages {
		covered[c.Type] = true
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, sharkfinPackage+c.Type, c.Body)
			bin, err := proto.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			back := m.ProtoReflect().New().Interface()
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(m, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	for name, fields := range v.Fields {
		if !covered[name] {
			t.Errorf("%s has no case", name)
		}
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(sharkfinPackage + name))
		if err != nil {
			t.Fatal(err)
		}
		checkFieldNames(t, mt.New().Interface(), fields...)
	}
}

// TestAppearOfflineIsOnlyForTheCaller checks that nothing about another user can
// carry appear_offline.
func TestAppearOfflineIsOnlyForTheCaller(t *testing.T) {
	for _, m := range []proto.Message{
		&sharkfinv1.UserStatus{}, &sharkfinv1.UserProfileUpdated{}, &sharkfinv1.ChatUser{}, &sharkfinv1.UserPresence{},
	} {
		d := m.ProtoReflect().Descriptor()
		if d.Fields().ByName("appear_offline") != nil {
			t.Errorf("%s has appear_offline", d.Name())
		}
		if err := protojson.Unmarshal([]byte(`{"appear_offline":true}`), m); err == nil {
			t.Errorf("%s accepts appear_offline", d.Name())
		}
	}
}

// TestChatUserDisplayName checks that a display name is kept, and that an empty
// one is omitted.
func TestChatUserDisplayName(t *testing.T) {
	for raw, want := range map[string]string{
		`{"username":"sam"}`:                             "",
		`{"username":"sam","display_name":"Sam Rivera"}`: "Sam Rivera",
	} {
		user := &sharkfinv1.ChatUser{}
		if err := wire.Unmarshal([]byte(raw), user); err != nil {
			t.Fatal(err)
		}
		if got := user.GetDisplayName(); got != want {
			t.Errorf("%s is read as %q", raw, got)
		}
		checkWire(t, &sharkfinv1.ChatUser{Username: "sam", DisplayName: want}, json.RawMessage(raw))
	}
}

func TestSetMyStatusAppearOfflinePresence(t *testing.T) {
	for raw, want := range map[string]*bool{
		`{"text":"Lunch"}`:                        nil,
		`{"text":"Lunch","appear_offline":false}`: proto.Bool(false),
		`{"text":"Lunch","appear_offline":true}`:  proto.Bool(true),
	} {
		req := &sharkfinv1.SetMyStatusRequest{}
		if err := wire.Unmarshal([]byte(raw), req); err != nil {
			t.Fatal(err)
		}
		if got := req.AppearOffline; (got == nil) != (want == nil) || req.GetAppearOffline() != (want != nil && *want) {
			t.Errorf("%s is read as %v", raw, got)
		}
		checkWire(t, &sharkfinv1.SetMyStatusRequest{Text: "Lunch", AppearOffline: want}, json.RawMessage(raw))
	}
}

// TestAutoAwayTimeoutPresence checks that an absent timeout (the default) differs
// from 0 (never).
func TestAutoAwayTimeoutPresence(t *testing.T) {
	for raw, want := range map[string]*uint32{
		`{}`:                      nil,
		`{"timeout_seconds":0}`:   proto.Uint32(0),
		`{"timeout_seconds":900}`: proto.Uint32(900),
	} {
		pref, req := &sharkfinv1.AutoAwayPreference{}, &sharkfinv1.SetMyAutoAwayRequest{}
		for _, m := range []proto.Message{pref, req} {
			if err := wire.Unmarshal([]byte(raw), m); err != nil {
				t.Fatal(err)
			}
		}
		for _, got := range []*uint32{pref.TimeoutSeconds, req.TimeoutSeconds} {
			if (got == nil) != (want == nil) || (got != nil && *got != *want) {
				t.Errorf("%s is read as %v", raw, got)
			}
		}
		checkWire(t, &sharkfinv1.AutoAwayPreference{TimeoutSeconds: want}, json.RawMessage(raw))
		checkWire(t, &sharkfinv1.SetMyAutoAwayRequest{TimeoutSeconds: want}, json.RawMessage(raw))
	}
}

func TestProfileStatusFrames(t *testing.T) {
	types := map[string]string{
		"user_profile.updated": "UserProfileUpdated",
		"ui_activity":          "UiActivityEvent",
	}
	seen := map[string]bool{}
	for _, raw := range loadProfileStatusVectors(t).Frames {
		frame := decodeStrict(t, sharkfinPackage+"SocketFrame", raw).(*sharkfinv1.SocketFrame)
		if frame.GetRef() != "" || frame.Ok != nil {
			t.Errorf("%s: an event has no ref and no ok", frame.GetType())
		}
		var data struct {
			D json.RawMessage `json:"d"`
		}
		if err := json.Unmarshal(raw, &data); err != nil {
			t.Fatal(err)
		}
		name, ok := types[frame.GetType()]
		if !ok {
			t.Fatalf("unknown event %q", frame.GetType())
		}
		decodeStrict(t, sharkfinPackage+name, data.D)
		seen[name] = true
	}
	if len(seen) != len(types) {
		t.Errorf("only %v have a frame", seen)
	}
}
