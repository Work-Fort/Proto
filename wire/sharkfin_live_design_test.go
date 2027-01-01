package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

const sharkfinPackage = "workfort.sharkfin.v1."

type liveDesignVectors struct {
	CacheControl string `json:"cache_control"`
	Messages     []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Frames                []json.RawMessage   `json:"frames"`
	NotAllowed            []json.RawMessage   `json:"not_allowed"`
	NotWritable           []json.RawMessage   `json:"not_writable"`
	SessionWithTwoSources json.RawMessage     `json:"session_with_two_sources"`
	Fields                map[string][]string `json:"fields"`
}

func loadLiveDesignVectors(t *testing.T) liveDesignVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_live_design.json")
	if err != nil {
		t.Fatal(err)
	}
	var v liveDesignVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Frames) == 0 || len(v.NotAllowed) == 0 || len(v.NotWritable) == 0 || len(v.Fields) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

// checkLiveDesignSession checks what holds for every session.
func checkLiveDesignSession(t *testing.T, s *sharkfinv1.LiveDesignSession) {
	t.Helper()
	if s.GetRevision() < 1 {
		t.Errorf("revision %d", s.GetRevision())
	}
	var ok bool
	switch s.GetKind() {
	case "artifact":
		_, ok = s.GetSource().(*sharkfinv1.LiveDesignSession_AttachmentId)
	case "web_preview", "cad_live":
		_, ok = s.GetSource().(*sharkfinv1.LiveDesignSession_PreviewRef)
	}
	if !ok {
		t.Errorf("kind %q has the source %T", s.GetKind(), s.GetSource())
	}
	if s.GetStatus() == "live" && (s.GetEndedAt() != "" || s.GetEndedSnapshotAttachmentId() != "") {
		t.Error("a live session has an end")
	}
	if s.GetStatus() == "ended" && s.GetEndedAt() == "" {
		t.Error("an ended session has no end")
	}
	if s.GetCanWrite() && s.GetStatus() != "live" {
		t.Error("can_write is set on a session that isn't live")
	}
}

// checkSharedLiveDesignSession checks a session that isn't the answer to one
// caller's GET by ID, so it can't say what that caller may do.
func checkSharedLiveDesignSession(t *testing.T, s *sharkfinv1.LiveDesignSession) {
	t.Helper()
	checkLiveDesignSession(t, s)
	if s.GetCanWrite() {
		t.Error("can_write is set on a shared session")
	}
}

func TestLiveDesignMessages(t *testing.T) {
	v := loadLiveDesignVectors(t)
	if v.CacheControl != "private, no-store" {
		t.Errorf("Cache-Control %q", v.CacheControl)
	}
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
			switch m := m.(type) {
			case *sharkfinv1.LiveDesignSession:
				checkLiveDesignSession(t, m)
			case *sharkfinv1.ListLiveDesignsResponse:
				for _, s := range m.GetSessions() {
					checkSharedLiveDesignSession(t, s)
				}
			case *sharkfinv1.LiveDesignChanged:
				checkSharedLiveDesignSession(t, m.GetSession())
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

// TestLiveDesignPublishPresence checks that an absent field differs from an empty
// one, so that a publish changes only what it names.
func TestLiveDesignPublishPresence(t *testing.T) {
	zero, empty := int64(0), ""
	checkWire(t, &sharkfinv1.PublishLiveDesignRevisionRequest{}, json.RawMessage(`{}`))
	checkWire(t, &sharkfinv1.PublishLiveDesignRevisionRequest{Revision: &zero, Title: &empty},
		json.RawMessage(`{"revision":"0","title":""}`))
	checkWire(t, &sharkfinv1.EndLiveDesignRequest{EndedSnapshotAttachmentId: &empty},
		json.RawMessage(`{"ended_snapshot_attachment_id":""}`))
}

func TestLiveDesignSessionHasOneSource(t *testing.T) {
	raw := loadLiveDesignVectors(t).SessionWithTwoSources
	if err := wire.Unmarshal(raw, &sharkfinv1.LiveDesignSession{}); err == nil {
		t.Error("a session with two sources was accepted")
	}
}

// TestLiveDesignAccessFailsClosed checks that a no is always `{}`.
func TestLiveDesignAccessFailsClosed(t *testing.T) {
	for _, raw := range loadLiveDesignVectors(t).NotAllowed {
		res := &sharkfinv1.CheckLiveDesignAccessResponse{}
		if err := wire.Unmarshal(raw, res); err != nil {
			t.Fatal(err)
		}
		if res.GetAllowed() {
			t.Errorf("%s is a yes", raw)
		}
		checkWire(t, res, json.RawMessage(`{}`))
	}
}

// TestLiveDesignCanWriteFailsClosed checks that no write access is always left out.
func TestLiveDesignCanWriteFailsClosed(t *testing.T) {
	for _, raw := range loadLiveDesignVectors(t).NotWritable {
		s := &sharkfinv1.LiveDesignSession{}
		if err := wire.Unmarshal(raw, s); err != nil {
			t.Fatal(err)
		}
		if s.GetCanWrite() {
			t.Errorf("%s may write", raw)
		}
		checkWire(t, s, json.RawMessage(`{}`))

		res := &sharkfinv1.CheckLiveDesignOwnerSessionResponse{}
		if err := wire.Unmarshal(raw, res); err != nil {
			t.Fatal(err)
		}
		if res.GetCanWrite() {
			t.Errorf("%s: the owner may write", raw)
		}
		checkWire(t, res, json.RawMessage(`{}`))
	}
}

// TestLiveDesignOwnerSessionOutcomes checks that each outcome has a case, and that
// only "live" names a session or lets its owner write.
func TestLiveDesignOwnerSessionOutcomes(t *testing.T) {
	seen, liveCanWrite := map[string]bool{}, map[bool]bool{}
	for _, c := range loadLiveDesignVectors(t).Messages {
		if c.Type != "CheckLiveDesignOwnerSessionResponse" {
			continue
		}
		res := decodeStrict(t, sharkfinPackage+c.Type, c.Body).(*sharkfinv1.CheckLiveDesignOwnerSessionResponse)
		seen[res.GetOutcome()] = true
		switch res.GetOutcome() {
		case "live":
			liveCanWrite[res.GetCanWrite()] = true
			if res.GetStatus() != "live" || res.GetSessionId() == "" {
				t.Errorf("%s: status %q, session_id %q", c.ID, res.GetStatus(), res.GetSessionId())
			}
		case "inactive", "indeterminate":
			if res.GetStatus() != "" || res.GetSessionId() != "" {
				t.Errorf("%s: names a session", c.ID)
			}
			if res.GetCanWrite() {
				t.Errorf("%s: can_write is set", c.ID)
			}
		default:
			t.Errorf("%s: unknown outcome %q", c.ID, res.GetOutcome())
		}
	}
	if len(seen) != 3 {
		t.Errorf("only %v have a case", seen)
	}
	if len(liveCanWrite) != 2 {
		t.Errorf("live has cases only for can_write %v", liveCanWrite)
	}
}

func TestLiveDesignFrames(t *testing.T) {
	types := map[string]string{
		"live_design.changed": "LiveDesignChanged",
		"live_design.error":   "LiveDesignError",
	}
	seen := map[string]bool{}
	for _, raw := range loadLiveDesignVectors(t).Frames {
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
		if m, ok := decodeStrict(t, sharkfinPackage+name, data.D).(*sharkfinv1.LiveDesignChanged); ok {
			checkSharedLiveDesignSession(t, m.GetSession())
		}
		seen[name] = true
	}
	if len(seen) != len(types) {
		t.Errorf("only %v have a frame", seen)
	}
}
