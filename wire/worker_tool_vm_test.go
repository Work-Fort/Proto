package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// workerToolVMSamples are the bodies of Flow's POST /v1/items/{id}/worker/tool-vm.
func workerToolVMSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/create_worker_tool_vm_request.json": &flowv1.CreateWorkerToolVmRequest{
			SpawnAttemptId: "attempt_1",
		},
		"flow/v1/create_worker_tool_vm_response.json": &flowv1.CreateWorkerToolVmResponse{
			VmId: "vm_1", VmName: "tool-vm-1", Node: "https://nexus.example:8443",
			ExecToken:          "nxe_example",
			ExecTokenExpiresAt: timestamppb.New(time.Date(2026, 12, 31, 13, 0, 0, 0, time.UTC)),
		},
	}
}

func TestWorkerToolVMRoundTrip(t *testing.T) {
	want := map[string]string{
		"flow/v1/create_worker_tool_vm_request.json":  `{"spawn_attempt_id":"attempt_1"}`,
		"flow/v1/create_worker_tool_vm_response.json": `{"vm_id":"vm_1","vm_name":"tool-vm-1","node":"https://nexus.example:8443","exec_token":"nxe_example","exec_token_expires_at":"2026-12-31T13:00:00Z"}`,
	}
	for name, msg := range workerToolVMSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != want[name] {
			t.Errorf("%s: got %s, want %s", name, raw, want[name])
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

// Only exec_token is a secret, and it is marked as one.
func TestWorkerToolVMExecTokenIsRedacted(t *testing.T) {
	msgs := flowv1.File_workfort_flow_v1_worker_tool_vm_proto.Messages()
	for i := range msgs.Len() {
		fields := msgs.Get(i).Fields()
		for j := range fields.Len() {
			f := fields.Get(j)
			opts, _ := f.Options().(*descriptorpb.FieldOptions)
			if got, want := opts.GetDebugRedact(), f.Name() == "exec_token"; got != want {
				t.Errorf("%s: debug_redact is %v, want %v", f.FullName(), got, want)
			}
		}
	}
}
