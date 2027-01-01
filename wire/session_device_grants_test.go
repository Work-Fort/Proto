package wire_test

import (
	"encoding/json"
	"fmt"
	"net/http"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type sessionGrantVectors struct {
	Principals []struct {
		ID     string   `json:"id"`
		Kind   string   `json:"kind"`
		Access string   `json:"access"`
		Teams  []string `json:"teams"`
	} `json:"principals"`
	Grants []struct {
		Owner  string `json:"owner"`
		Kind   string `json:"kind"`
		Serial string `json:"serial"`
		Agent  string `json:"agent"`
		Team   string `json:"team"`
	} `json:"grants"`
	Checks []struct {
		ID     string          `json:"id"`
		Caller *authzCaller    `json:"caller"`
		Body   json.RawMessage `json:"body"`
		Status int             `json:"status"`
		Answer json.RawMessage `json:"answer"`
	} `json:"checks"`
	Reads []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
		Use  bool            `json:"use"`
	} `json:"reads"`
}

func loadSessionGrantVectors(t *testing.T) sessionGrantVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_session_device_grants.json")
	if err != nil {
		t.Fatal(err)
	}
	var v sessionGrantVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Checks) == 0 || len(v.Reads) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// check is a reference for the session-grant check of agent_api.proto, and for the
// standing check of a device where the two differ.
func (v *sessionGrantVectors) check(caller *authzCaller, req *hivev1.CheckAuthzRequest) (int, *hivev1.CheckAuthzResponse) {
	res, session := req.GetResource(), req.GetSessionGrants()
	if caller == nil {
		return http.StatusUnauthorized, nil
	}
	if caller.Type != "service" || !slices.Contains(caller.Capabilities, "authz:check") {
		return http.StatusForbidden, nil
	}
	if session != nil && (req.Capability != "device:use" || req.Principal == "" || req.Principal == caller.Principal ||
		res.GetType() != "device" || res.GetSerial() == "" || req.OwnerLend) {
		return http.StatusUnprocessableEntity, nil
	}
	answer := func(allowed bool, reason string) (int, *hivev1.CheckAuthzResponse) {
		return http.StatusOK, &hivev1.CheckAuthzResponse{Allowed: allowed, Reason: reason}
	}
	for _, p := range v.Principals {
		if p.ID != req.Principal {
			continue
		}
		// Being listed is enough: the policy (device_use) is not checked.
		if p.Kind == "agent" && p.Access != "AGENT_ACCESS_STATE_ACTIVE" {
			return answer(false, "missing_capability")
		}
		if session != nil {
			if slices.Contains(session.AgentIds, p.ID) {
				return answer(true, "session_agent")
			}
			for _, team := range p.Teams {
				if slices.Contains(session.TeamIds, team) {
					return answer(true, "session_team")
				}
			}
			return answer(false, "not_granted")
		}
		for _, g := range v.Grants {
			if g.Owner != res.GetOwner() || g.Kind != res.GetKind() || g.Serial != res.GetSerial() {
				continue
			}
			if g.Agent == p.ID {
				return answer(true, "granted_agent")
			}
			if slices.Contains(p.Teams, g.Team) {
				return answer(true, "granted_team")
			}
		}
		return answer(false, "not_granted")
	}
	return answer(false, "unknown_principal")
}

func TestSessionGrantChecks(t *testing.T) {
	v := loadSessionGrantVectors(t)
	for _, c := range v.Checks {
		t.Run(c.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.hive.v1.CheckAuthzRequest", c.Body).(*hivev1.CheckAuthzRequest)
			checkBinary(t, req)
			status, res := v.check(c.Caller, req)
			if status != c.Status {
				t.Fatalf("status %d, want %d", status, c.Status)
			}
			if (res == nil) != (c.Answer == nil) {
				t.Fatalf("answer %v, want %s", res, c.Answer)
			}
			if res != nil {
				checkWire(t, res, c.Answer)
			}
		})
	}
}

func mayUseSession(res *hivev1.CheckAuthzResponse) bool {
	return res.GetAllowed() && (res.GetReason() == "session_agent" || res.GetReason() == "session_team")
}

func TestSessionGrantReads(t *testing.T) {
	for _, c := range loadSessionGrantVectors(t).Reads {
		res := decodeStrict(t, "workfort.hive.v1.CheckAuthzResponse", c.Body).(*hivev1.CheckAuthzResponse)
		if got := mayUseSession(res); got != c.Use {
			t.Errorf("%s: use %v, want %v", c.ID, got, c.Use)
		}
	}
}

// An older Hive drops session_grants and answers from stored grants. Nexus must take
// none of those answers.
func TestSessionGrantsWithOlderHive(t *testing.T) {
	v := loadSessionGrantVectors(t)
	allowed := 0
	for _, c := range v.Checks {
		req := decodeStrict(t, "workfort.hive.v1.CheckAuthzRequest", c.Body).(*hivev1.CheckAuthzRequest)
		if req.SessionGrants == nil {
			continue
		}
		req.SessionGrants = nil
		_, res := v.check(c.Caller, req)
		if res.GetAllowed() {
			allowed++
		}
		if mayUseSession(res) {
			t.Errorf("%s: the answer %v of an older Hive is used", c.ID, res)
		}
	}
	if allowed == 0 {
		t.Error("no vector shows a stored grant that an older Hive would allow")
	}
}

// Present and empty denies everyone and absent asks for stored grants, so the two stay
// apart in JSON and in binary.
func TestSessionGrantsPresence(t *testing.T) {
	for _, c := range []struct {
		name    string
		req     *hivev1.CheckAuthzRequest
		json    string
		binary  []byte
		present bool
	}{
		{"absent", &hivev1.CheckAuthzRequest{}, `{}`, []byte{}, false},
		{"empty", &hivev1.CheckAuthzRequest{SessionGrants: &hivev1.SessionDeviceGrants{}}, `{"session_grants":{}}`, []byte{5<<3 | 2, 0}, true},
	} {
		t.Run(c.name, func(t *testing.T) {
			raw, err := wire.Marshal(c.req)
			if err != nil {
				t.Fatal(err)
			}
			if string(raw) != c.json {
				t.Errorf("JSON %s, want %s", raw, c.json)
			}
			bin, err := proto.Marshal(c.req)
			if err != nil {
				t.Fatal(err)
			}
			if !slices.Equal(bin, c.binary) {
				t.Errorf("binary %x, want %x", bin, c.binary)
			}
			var fromJSON, fromBinary hivev1.CheckAuthzRequest
			if err := wire.Unmarshal(raw, &fromJSON); err != nil {
				t.Fatal(err)
			}
			if err := proto.Unmarshal(bin, &fromBinary); err != nil {
				t.Fatal(err)
			}
			if (fromJSON.SessionGrants != nil) != c.present || (fromBinary.SessionGrants != nil) != c.present {
				t.Errorf("present in JSON %v and in binary %v, want %v",
					fromJSON.SessionGrants != nil, fromBinary.SessionGrants != nil, c.present)
			}
		})
	}
}

// A forwarded PUT that clears the list has a request without grants, which is not the
// same as no request.
func TestPeerPutSessionGrantsPresence(t *testing.T) {
	for raw, present := range map[string]bool{`{"request":{}}`: true, `{}`: false} {
		msg := decodeStrict(t, "workfort.nexus.v1.PeerPutRemoteDeviceSessionGrantsRequest", json.RawMessage(raw)).(*nexusv1.PeerPutRemoteDeviceSessionGrantsRequest)
		checkBinary(t, msg)
		if (msg.Request != nil) != present {
			t.Errorf("%s: request %v", raw, msg.Request)
		}
	}
}

// A session-only device with an empty list has session grants in the local query, and a
// device with standing grants has none.
func TestLocalRecordSessionGrantsPresence(t *testing.T) {
	for raw, present := range map[string]bool{
		`{"device":{"session_only":true},"session_grants":{}}`: true,
		`{"device":{"id":"rdev_1"}}`:                           false,
	} {
		msg := decodeStrict(t, "workfort.nexus.v1.LocalRemoteDeviceRecord", json.RawMessage(raw)).(*nexusv1.LocalRemoteDeviceRecord)
		checkBinary(t, msg)
		checkWire(t, msg, json.RawMessage(raw))
		if (msg.SessionGrants != nil) != present || msg.GetDevice().GetSessionOnly() != present {
			t.Errorf("%s: session grants %v, device %v", raw, msg.SessionGrants, msg.Device)
		}
	}
}

// No list of grants has a limit on its number, neither standing nor session ones.
func TestDeviceGrantsHaveNoCountLimit(t *testing.T) {
	const n = 1000
	standing, put := &hivev1.PutDeviceGrantsRequest{}, &nexusv1.PutRemoteDeviceSessionGrantsRequest{}
	check := &hivev1.CheckAuthzRequest{SessionGrants: &hivev1.SessionDeviceGrants{}}
	for i := range n {
		id := fmt.Sprintf("agt_%d", i)
		standing.Grants = append(standing.Grants, &hivev1.DeviceGrantee{Kind: "agent", Id: id})
		put.Grants = append(put.Grants, &nexusv1.RemoteDeviceSessionGrantee{Kind: "agent", Id: id})
		check.SessionGrants.AgentIds = append(check.SessionGrants.AgentIds, id)
		check.SessionGrants.TeamIds = append(check.SessionGrants.TeamIds, fmt.Sprintf("tm_%d", i))
	}
	for _, msg := range []proto.Message{standing, put, check} {
		checkBinary(t, msg)
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		got := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(got, msg) {
			t.Errorf("%s changes on the wire", msg.ProtoReflect().Descriptor().Name())
		}
	}
}
