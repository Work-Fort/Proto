package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// hostedServiceSamples are Nexus's VM endpoints, project, lifecycle and log
// events. Addresses are documentation addresses (RFC 5737, RFC 3849).
func hostedServiceSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	endpoints := func(address string) []*nexusv1.VmEndpoint {
		return []*nexusv1.VmEndpoint{
			{Name: "admin", Port: 8080, Protocol: "http", Roles: []string{"ui", "admin"}, Address: address},
			{Name: "stats", Port: 9090, Protocol: "http", Roles: []string{"metrics"}, Path: "/metrics"},
		}
	}
	return map[string]proto.Message{
		"nexus/v1/vm_ref_endpoints.json": &nexusv1.VmRef{
			Id: sampleVMID, Name: "wiki", NodeId: "node_a", Owner: "wiki-lead", State: "running",
			ProjectId: "prj_wiki", Endpoints: endpoints("192.0.2.10:30080"),
		},
		"nexus/v1/vm_event_moved.json": &nexusv1.VmEvent{
			Meta: &commonv1.EventMeta{Source: "nexus", Subject: sampleVMID},
			Type: "moved", VmId: sampleVMID, VmName: "wiki", NodeId: "node_b", Owner: "wiki-lead",
			State: "running", Timestamp: at, Labels: map[string]string{"tier": "web"},
			ProjectId: "prj_wiki", Endpoints: endpoints("[2001:db8::b]:30081"),
		},
		"nexus/v1/vm_log_event.json": &nexusv1.VmLogEvent{
			VmId: sampleVMID, Line: "\x1b[31merror\x1b[0m: connection ", Partial: true,
			Stream: "stderr", Time: at, Offset: 4096,
		},
		"nexus/v1/vm_log_event_untagged.json": &nexusv1.VmLogEvent{
			VmId: sampleVMID, Line: "listening on :8080", Offset: 512,
		},
	}
}

// Each lifecycle event travels as a Standard Webhook named vm.<type>.
func TestVmLifecycleWebhooks(t *testing.T) {
	moved := hostedServiceSamples()["nexus/v1/vm_event_moved.json"].(*nexusv1.VmEvent)
	for _, typ := range []string{"created", "started", "stopped", "deleted", "moved"} {
		want := proto.Clone(moved).(*nexusv1.VmEvent)
		want.Type = typ
		body, err := wire.MarshalStandardWebhook("vm."+typ, firedAt, want)
		if err != nil {
			t.Fatal(err)
		}
		var got nexusv1.VmEvent
		gotType, _, err := wire.UnmarshalStandardWebhook(body, &got)
		if err != nil || gotType != "vm."+typ || !proto.Equal(&got, want) {
			t.Errorf("vm.%s: type %q, err %v, got %v", typ, gotType, err, &got)
		}
	}
}

func TestVmLogEventWire(t *testing.T) {
	// The first line of a log has offset 0, which is left out.
	raw, err := wire.Marshal(&nexusv1.VmLogEvent{VmId: "vm_1", Line: "a"})
	if err != nil {
		t.Fatal(err)
	}
	if string(raw) != `{"vm_id":"vm_1","line":"a"}` {
		t.Errorf("first line = %s", raw)
	}
	// Offsets are written as strings; numbers are read too.
	var ev nexusv1.VmLogEvent
	if err := wire.Unmarshal([]byte(`{"vm_id":"vm_1","line":"b","offset":9007199254740993}`), &ev); err != nil {
		t.Fatal(err)
	}
	if ev.GetOffset() != 9007199254740993 || ev.GetTime() != nil || ev.GetStream() != "" {
		t.Errorf("event = %v", &ev)
	}
}
