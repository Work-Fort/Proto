package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type accessVectors struct {
	Directories []struct {
		ID      string            `json:"id"`
		States  map[string]string `json:"states"`
		Allowed []string          `json:"allowed"`
		Body    json.RawMessage   `json:"body"`
	} `json:"directories"`
	UnknownDirectories []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"unknown_directories"`
	Records []struct {
		ID          string          `json:"id"`
		AccessState string          `json:"access_state"`
		Body        json.RawMessage `json:"body"`
	} `json:"records"`
	Requests []struct {
		ID          string          `json:"id"`
		Valid       bool            `json:"valid"`
		AccessState string          `json:"access_state"`
		Body        json.RawMessage `json:"body"`
	} `json:"requests"`
	Transitions []struct {
		ID           string          `json:"id"`
		Before       json.RawMessage `json:"before"`
		RecordBefore json.RawMessage `json:"record_before"`
		Request      json.RawMessage `json:"request"`
		Response     json.RawMessage `json:"response"`
		After        json.RawMessage `json:"after"`
		RecordAfter  json.RawMessage `json:"record_after"`
	} `json:"transitions"`
}

func loadAccessVectors(t *testing.T) accessVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_directory_access_state.json")
	if err != nil {
		t.Fatal(err)
	}
	var v accessVectors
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

// readAccess reads a body that must not change on the wire or in binary.
func readAccess[T proto.Message](t *testing.T, raw json.RawMessage) T {
	t.Helper()
	var zero T
	m := decodeStrict(t, string(zero.ProtoReflect().Descriptor().FullName()), raw).(T)
	checkBinary(t, m)
	return m
}

func directoryState(d *hivev1.PrincipalDirectory, principal string) hivev1.AgentAccessState {
	for _, p := range d.GetPrincipals() {
		if p.GetPrincipal() == principal {
			return p.GetAgentAccessState()
		}
	}
	return hivev1.AgentAccessState_AGENT_ACCESS_STATE_UNSPECIFIED
}

// agentAllowed is the access check of an agent as agent_api.proto documents it.
func agentAllowed(d *hivev1.PrincipalDirectory, principal string) bool {
	return slices.ContainsFunc(d.GetPrincipals(), func(p *hivev1.DirectoryPrincipal) bool {
		return p.GetKind() == "agent" && p.GetPrincipal() == principal &&
			p.GetAgentAccessState() == hivev1.AgentAccessState_AGENT_ACCESS_STATE_ACTIVE
	})
}

// validAccessWrite is the check Hive must make on a request.
func validAccessWrite(s hivev1.AgentAccessState) bool {
	return s == hivev1.AgentAccessState_AGENT_ACCESS_STATE_ACTIVE ||
		s == hivev1.AgentAccessState_AGENT_ACCESS_STATE_DISABLED
}

func TestAccessDirectories(t *testing.T) {
	vectors := loadAccessVectors(t)
	for _, v := range vectors.Directories {
		t.Run(v.ID, func(t *testing.T) {
			d := readAccess[*hivev1.PrincipalDirectory](t, v.Body)
			for principal, want := range v.States {
				if got := directoryState(d, principal); got.String() != want {
					t.Errorf("%s: got %s, want %s", principal, got, want)
				}
				if got := agentAllowed(d, principal); got != slices.Contains(v.Allowed, principal) {
					t.Errorf("%s: allowed is %v", principal, got)
				}
			}
			for _, p := range d.GetPrincipals() {
				if _, listed := v.States[p.GetPrincipal()]; !listed {
					t.Errorf("%s has no expected state", p.GetPrincipal())
				}
			}
		})
	}
	for _, v := range vectors.UnknownDirectories {
		t.Run(v.ID, func(t *testing.T) {
			var d hivev1.PrincipalDirectory
			if err := wire.Unmarshal(v.Body, &d); err != nil {
				t.Fatal(err)
			}
			if len(d.GetPrincipals()) != 1 || agentAllowed(&d, d.GetPrincipals()[0].GetPrincipal()) {
				t.Errorf("got %v", &d)
			}
		})
	}
}

// A state added later reaches an older binary reader as a number.
func TestAccessUnknownStateInBinary(t *testing.T) {
	d := readAccess[*hivev1.PrincipalDirectory](t, loadAccessVectors(t).Directories[0].Body)
	p := d.GetPrincipals()[0]
	if !agentAllowed(d, p.GetPrincipal()) {
		t.Fatalf("%s is not allowed before the change", p.GetPrincipal())
	}
	p.AgentAccessState = 99
	if agentAllowed(binaryTrip(t, d), p.GetPrincipal()) {
		t.Error("an unknown state is allowed")
	}
}

func TestAccessRecords(t *testing.T) {
	for _, v := range loadAccessVectors(t).Records {
		t.Run(v.ID, func(t *testing.T) {
			if got := readAccess[*hivev1.AgentRecord](t, v.Body).GetAccessState(); got.String() != v.AccessState {
				t.Errorf("got %s, want %s", got, v.AccessState)
			}
		})
	}
}

func TestAccessRequests(t *testing.T) {
	for _, v := range loadAccessVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			var req hivev1.SetAgentAccessRequest
			if err := wire.Unmarshal(v.Body, &req); err != nil {
				t.Fatal(err)
			}
			if got := validAccessWrite(req.GetAccessState()); got != v.Valid {
				t.Fatalf("%s: valid is %v", req.GetAccessState(), got)
			}
			if v.Valid {
				if got := readAccess[*hivev1.SetAgentAccessRequest](t, v.Body).GetAccessState(); got.String() != v.AccessState {
					t.Errorf("got %s, want %s", got, v.AccessState)
				}
			}
		})
	}
}

func TestAccessTransitions(t *testing.T) {
	for _, v := range loadAccessVectors(t).Transitions {
		t.Run(v.ID, func(t *testing.T) {
			before := readAccess[*hivev1.PrincipalDirectory](t, v.Before)
			after := readAccess[*hivev1.PrincipalDirectory](t, v.After)
			recordBefore := readAccess[*hivev1.AgentRecord](t, v.RecordBefore)
			recordAfter := readAccess[*hivev1.AgentRecord](t, v.RecordAfter)
			req := readAccess[*hivev1.SetAgentAccessRequest](t, v.Request)
			resp := readAccess[*hivev1.SetAgentAccessResponse](t, v.Response)

			id, state := resp.GetAgentId(), req.GetAccessState()
			if !validAccessWrite(state) || resp.GetAccessState() != state || resp.GetReason() != req.GetReason() {
				t.Errorf("request %v got %v", req, resp)
			}
			if resp.GetChangedBy() == "" || resp.GetChangedAt() == nil {
				t.Errorf("no actor or time in %v", resp)
			}
			if before.GetEtag() == after.GetEtag() {
				t.Error("the etag did not change")
			}
			if directoryState(before, id) != recordBefore.GetAccessState() || recordBefore.GetAccessState() == state {
				t.Errorf("before: %v and %v", before, recordBefore)
			}
			if directoryState(after, id) != state || recordAfter.GetAccessState() != state {
				t.Errorf("after: %v and %v", after, recordAfter)
			}
			if !proto.Equal(recordBefore.GetSwitch(), recordAfter.GetSwitch()) {
				t.Error("the switch changed")
			}
		})
	}
}
