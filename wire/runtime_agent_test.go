package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// runtimeAgentSamples are the answers of Flow's /v1/runtime/agents/{id}/start
// and .../stop.
func runtimeAgentSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/runtime_agent_started.json": &flowv1.RuntimeAgentResponse{
			Status: "started", AgentId: "agent_1", ContainerId: "container_1",
		},
		"flow/v1/runtime_agent_stopped.json": &flowv1.RuntimeAgentResponse{
			Status: "stopped", AgentId: "agent_1", ContainerId: "container_1", WasRunning: proto.Bool(true),
		},
		"flow/v1/runtime_agent_stopped_not_running.json": &flowv1.RuntimeAgentResponse{
			Status: "stopped", AgentId: "agent_1", ContainerId: "container_1", WasRunning: proto.Bool(false),
		},
	}
}

func TestRuntimeAgentRoundTrip(t *testing.T) {
	for name, msg := range runtimeAgentSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		back := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(msg, back) {
			t.Errorf("%s: got %v, want %v", name, back, msg)
		}
	}
}

// An explicit false is written; an absent was_running stays absent, so callers
// can tell "was not running" from a Flow that doesn't report it.
func TestRuntimeAgentWasRunningPresence(t *testing.T) {
	for raw, want := range map[string]*bool{
		`{"status":"stopped","agent_id":"agent_1","was_running":true}`:  proto.Bool(true),
		`{"status":"stopped","agent_id":"agent_1","was_running":false}`: proto.Bool(false),
		`{"status":"stopped","agent_id":"agent_1"}`:                     nil,
		`{"status":"started","agent_id":"agent_1"}`:                     nil,
	} {
		var msg flowv1.RuntimeAgentResponse
		if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
			t.Fatal(err)
		}
		if (msg.WasRunning == nil) != (want == nil) || msg.GetWasRunning() != (want != nil && *want) {
			t.Errorf("%s: got was_running %v, want %v", raw, msg.WasRunning, want)
		}
		got, err := wire.Marshal(&msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != raw {
			t.Errorf("got %s, want %s", got, raw)
		}
	}
}
