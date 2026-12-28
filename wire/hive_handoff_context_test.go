package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"strings"
	"testing"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type handoffVectors struct {
	Provisioning []struct {
		ID          string          `json:"id"`
		ContextRef  string          `json:"context_ref"`
		NoteVersion string          `json:"note_version"`
		Body        json.RawMessage `json:"body"`
	} `json:"provisioning"`
	Puts []struct {
		ID         string          `json:"id"`
		ContextRef string          `json:"context_ref"`
		Body       json.RawMessage `json:"body"`
	} `json:"puts"`
	Notes []struct {
		ID          string          `json:"id"`
		NoteVersion string          `json:"note_version"`
		Body        json.RawMessage `json:"body"`
	} `json:"notes"`
	SameSession []struct {
		ID     string `json:"id"`
		Writes []struct {
			Request json.RawMessage `json:"request"`
			Answer  json.RawMessage `json:"answer"`
		} `json:"writes"`
	} `json:"same_session"`
	Rewrites []struct {
		ID      string          `json:"id"`
		Type    string          `json:"type"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
	} `json:"rewrites"`
	PutRules []struct {
		ID               string `json:"id"`
		Proof            string `json:"proof"`
		Stored           string `json:"stored"`
		ReplacesVerified bool   `json:"replaces_verified"`
		VerifiedAfter    bool   `json:"verified_after"`
	} `json:"put_rules"`
	DeleteRules []struct {
		ID      string  `json:"id"`
		Stored  string  `json:"stored"`
		IfMatch *string `json:"if_match"`
		Deleted bool    `json:"deleted"`
	} `json:"delete_rules"`
}

func loadHandoffVectors(t *testing.T) handoffVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_handoff_context.json")
	if err != nil {
		t.Fatal(err)
	}
	var v handoffVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	lists := reflect.ValueOf(v)
	for i := range lists.NumField() {
		if lists.Field(i).Len() == 0 {
			t.Fatalf("no vectors in %s", lists.Type().Field(i).Name)
		}
	}
	return v
}

// readNote reads a note and checks that nothing in it is a writer proof.
func readNote(t *testing.T, raw json.RawMessage) *hivev1.AgentHandoff {
	t.Helper()
	note := decodeStrict(t, "workfort.hive.v1.AgentHandoff", raw).(*hivev1.AgentHandoff)
	checkBinary(t, note)
	checkNoProof(t, note)
	return note
}

func checkNoProof(t *testing.T, note *hivev1.AgentHandoff) {
	t.Helper()
	out, err := wire.Marshal(note)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(out), "context_ref") {
		t.Errorf("note holds a writer proof: %s", out)
	}
}

func TestHandoffProvisioning(t *testing.T) {
	for _, v := range loadHandoffVectors(t).Provisioning {
		t.Run(v.ID, func(t *testing.T) {
			p := decodeStrict(t, "workfort.hive.v1.ProvisioningResponse", v.Body).(*hivev1.ProvisioningResponse)
			checkBinary(t, p)
			checkNoProof(t, p.GetHandoff())
			if p.GetHandoffContextRef() != v.ContextRef || p.GetHandoff().GetNoteVersion() != v.NoteVersion {
				t.Errorf("got proof %q and version %q", p.GetHandoffContextRef(), p.GetHandoff().GetNoteVersion())
			}
		})
	}
}

func TestHandoffPutAndNotes(t *testing.T) {
	vectors := loadHandoffVectors(t)
	for _, v := range vectors.Puts {
		t.Run("put/"+v.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.hive.v1.PutHandoffRequest", v.Body).(*hivev1.PutHandoffRequest)
			checkBinary(t, req)
			if req.GetContextRef() != v.ContextRef {
				t.Errorf("got proof %q", req.GetContextRef())
			}
		})
	}
	for _, v := range vectors.Notes {
		t.Run("note/"+v.ID, func(t *testing.T) {
			if got := readNote(t, v.Body).GetNoteVersion(); got != v.NoteVersion {
				t.Errorf("got version %q", got)
			}
		})
	}
}

// TestHandoffSameSession checks that writes with one proof have their own
// versions.
func TestHandoffSameSession(t *testing.T) {
	for _, v := range loadHandoffVectors(t).SameSession {
		t.Run(v.ID, func(t *testing.T) {
			proofs, versions := map[string]bool{}, map[string]bool{}
			for _, w := range v.Writes {
				req := decodeStrict(t, "workfort.hive.v1.PutHandoffRequest", w.Request).(*hivev1.PutHandoffRequest)
				proofs[req.GetContextRef()] = true
				versions[readNote(t, w.Answer).GetNoteVersion()] = true
			}
			if len(v.Writes) < 2 || len(proofs) != 1 || len(versions) != len(v.Writes) || versions[""] {
				t.Errorf("got proofs %v and versions %v", proofs, versions)
			}
		})
	}
}

func TestHandoffRewrites(t *testing.T) {
	for _, v := range loadHandoffVectors(t).Rewrites {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Written).ProtoReflect().New().Interface()
			if err := wire.Unmarshal(v.Body, m); err != nil {
				t.Fatal(err)
			}
			out, err := wire.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			var got, want any
			if json.Unmarshal(out, &got) != nil || json.Unmarshal(v.Written, &want) != nil || !reflect.DeepEqual(got, want) {
				t.Errorf("got %s\nwant %s", out, v.Written)
			}
		})
	}
}

// TestHandoffRules checks the outcomes against the rules in agent_api.proto.
func TestHandoffRules(t *testing.T) {
	vectors := loadHandoffVectors(t)
	for _, v := range vectors.PutRules {
		current, verified := v.Proof == "current", v.Stored == "verified"
		if v.ReplacesVerified != (current && verified) || v.VerifiedAfter != (current || verified) {
			t.Errorf("put %s breaks the rules", v.ID)
		}
	}
	for _, v := range vectors.DeleteRules {
		if exact := v.IfMatch != nil && *v.IfMatch == `"`+v.Stored+`"`; v.Deleted != exact {
			t.Errorf("delete %s breaks the rules", v.ID)
		}
	}
}
