package wire_test

import (
	"encoding/json"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// TestServiceCallBodies decodes the hand-written JSON the services send each
// other today. Unknown keys fail, so a misspelled field cannot pass, and the
// wire form must read back as the same message.
func TestServiceCallBodies(t *testing.T) {
	for _, tc := range []struct {
		name, today string
		msg         proto.Message
		want        string
	}{
		{"hive agent, PascalCase", `{"ID":"agt_1","Name":"dev","TeamID":"t1","NexusVMID":"vm-1","AssignedRole":"","LeaseExpiresAt":"0001-01-01T00:00:00Z","Switch":{"enabled":true,"step":"on"},"roles":[{"AgentID":"agt_1","RoleID":"r1","Priority":2}]}`,
			&hivev1.AgentRecord{},
			`{"id":"agt_1","name":"dev","team_id":"t1","nexus_vm_id":"vm-1","lease_expires_at":"0001-01-01T00:00:00Z","switch":{"enabled":true,"step":"on"},"roles":[{"agent_id":"agt_1","role_id":"r1","priority":2}]}`},
		{"hive wake answer, held", `{"status":"held","hold_check":"active","hold_id":"hold_1"}`,
			&hivev1.WakeAgentResponse{}, `{"status":"held","hold_check":"active","hold_id":"hold_1"}`},
		{"sharkfin send answer, numeric ids", `{"id":7,"seq":12}`,
			&sharkfinv1.SendMessageResponse{}, `{"id":"7","seq":"12"}`},
		{"sharkfin question", `{"question":"Ship?","options":[{"id":"a","label":"Yes","image":"att_1"}],"other":true}`,
			&sharkfinv1.AskQuestionRequest{},
			`{"question":"Ship?","options":[{"id":"a","label":"Yes","image":"att_1"}],"other":true}`},
		{"nexus vm create", `{"name":"w","env":{"A":"1"}}`,
			&nexusv1.CreateVmRequest{}, `{"name":"w","env":{"A":"1"}}`},
		{"nexus exec", `{"exit_code":0,"stdout":"ok"}`,
			&nexusv1.ExecVmResponse{}, ``},
		{"combine issue create", `{"title":"T","body":"B"}`,
			&combinev1.CreateIssueRequest{}, `{"title":"T","body":"B"}`},
		{"flow runtime stop", `{}`, &flowv1.StopRuntimeAgentRequest{}, `{}`},
		{"allot select", `{"project":"flow","priority":"high","avoid_cold_start":false,"candidates":[{"id":"c1","tier":"subscription","allot":{"provider":"p","account":"a","group":"g"}}]}`,
			&allotv1.SelectAccountRequest{},
			`{"project":"flow","priority":"high","avoid_cold_start":false,"candidates":[{"id":"c1","tier":"subscription","allot":{"provider":"p","account":"a","group":"g"}}]}`},
		{"allot pools, camelCase", `{"at":1797809994014,"freshForSeconds":21600,"pools":[{"account":"a","fresh":false,"headroom":0,"provider":"p","updatedAt":1797809626000,"windows":[{"primary":true,"resetsAt":1797998400000,"remaining":0},{"primary":false,"resetsAt":null}]}]}`,
			&allotv1.ListPoolsResponse{}, ``},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(tc.today), tc.msg); err != nil {
				t.Fatalf("decode today's JSON: %v", err)
			}
			got, err := wire.Marshal(tc.msg)
			if err != nil {
				t.Fatal(err)
			}
			if tc.want != "" && string(got) != tc.want {
				t.Errorf("Marshal:\n got %s\nwant %s", got, tc.want)
			}
			back := tc.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(got, back); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(tc.msg, back) {
				t.Errorf("round trip mismatch:\n got %v\nwant %v", back, tc.msg)
			}
		})
	}
}

// TestZeroStaysPresent checks values where 0 means something else than absent.
func TestZeroStaysPresent(t *testing.T) {
	var pools allotv1.ListPoolsResponse
	if err := wire.Unmarshal([]byte(`{"pools":[{"account":"spent","headroom":0},{"account":"unknown","headroom":null}]}`), &pools); err != nil {
		t.Fatal(err)
	}
	if p := pools.Pools[0]; p.Headroom == nil || p.GetHeadroom() != 0 {
		t.Errorf("headroom 0 must be present: %v", p)
	}
	if p := pools.Pools[1]; p.Headroom != nil {
		t.Errorf("headroom null must be absent: %v", p)
	}
}

// TestSelectAvoidColdStartKey checks that a plain ProtoJSON writer, without the
// wire helpers, also sends the only key Allot's hub reads.
func TestSelectAvoidColdStartKey(t *testing.T) {
	raw, err := protojson.Marshal(&allotv1.SelectAccountRequest{AvoidColdStart: proto.Bool(true)})
	if err != nil {
		t.Fatal(err)
	}
	var got map[string]any
	if err := json.Unmarshal(raw, &got); err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || got["avoid_cold_start"] != true {
		t.Errorf("got %s, want only avoid_cold_start: true", raw)
	}
}
