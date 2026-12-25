package wire_test

import (
	"bytes"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
	"github.com/Work-Fort/Proto/wire"
)

// sudoApprovalSamples are the messages of the local sudo approval socket.
func sudoApprovalSamples() map[string]proto.Message {
	expiresAt := timestamppb.New(time.Date(2026, 12, 25, 4, 10, 0, 0, time.UTC))
	script := "#!/bin/bash\nset -eu\necho \"héllo\"\n"
	return map[string]proto.Message{
		"scope/v1/sudo_approval_request.json": &scopev1.SudoApprovalRequestFrame{
			Type: "request", Id: "req-1", Host: "workstation", Requester: "agent",
			Cwd: "/home/agent", Executable: "/usr/bin/systemctl",
			Argv:          []string{"systemctl", "restart", "nginx"},
			InlineApprove: true, ExpiresAt: expiresAt,
		},
		"scope/v1/sudo_approval_request_script.json": &scopev1.SudoApprovalRequestFrame{
			Type: "request", Id: "req-2", Host: "workstation", Requester: "agent",
			Cwd: "/home/agent", Executable: "/usr/bin/bash",
			Argv:      []string{"bash", "setup.sh", ""},
			Script:    &script,
			Warnings:  []string{"Runs a shell", "The requester can change the script"},
			ExpiresAt: expiresAt,
		},
		"scope/v1/sudo_approval_answer.json": &scopev1.SudoApprovalAnswerFrame{
			Type: "answer", Id: "req-1", Decision: "approve",
		},
		"scope/v1/sudo_approval_resolved.json": &scopev1.SudoApprovalResolvedFrame{
			Type: "resolved", Id: "req-1", Outcome: "approved", ResolvedBy: "admin",
		},
		"scope/v1/sudo_approval_expired.json": &scopev1.SudoApprovalResolvedFrame{
			Type: "resolved", Id: "req-2", Outcome: "expired",
		},
		"scope/v1/sudo_approval_error.json": &scopev1.SudoApprovalErrorFrame{
			Type: "error", Id: "req-1", Code: "already_resolved", Message: "the request was already answered",
		},
	}
}

// Every message fits on one line, also with line breaks in the script, and
// reads back the same.
func TestSudoApprovalFramesAreSingleLines(t *testing.T) {
	for name, msg := range sudoApprovalSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if bytes.ContainsAny(raw, "\r\n") {
			t.Errorf("%s: line break in %q", name, raw)
		}
		got := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(got, msg) {
			t.Errorf("%s: got %v, want %v", name, got, msg)
		}
	}
}

// What a sender leaves out must read as the safe value.
func TestSudoApprovalAbsentFields(t *testing.T) {
	var request scopev1.SudoApprovalRequestFrame
	if err := wire.Unmarshal([]byte(`{"type":"request","id":"req-1"}`), &request); err != nil {
		t.Fatal(err)
	}
	if request.InlineApprove || request.Script != nil || request.ExpiresAt != nil {
		t.Errorf("got %v, want no inline approve, script or expiry", &request)
	}
	if err := wire.Unmarshal([]byte(`{"type":"request","id":"req-1","script":""}`), &request); err != nil {
		t.Fatal(err)
	}
	if request.Script == nil {
		t.Error("an empty script reads as no script")
	}
	var answer scopev1.SudoApprovalAnswerFrame
	if err := wire.Unmarshal([]byte(`{"type":"answer","id":"req-1"}`), &answer); err != nil {
		t.Fatal(err)
	}
	if answer.Decision != "" {
		t.Errorf("got decision %q, want none", answer.Decision)
	}
	for _, raw := range []string{
		`{"type":"answer","id":"req-1","decision":true}`,
		`{"type":"answer","id":"req-1","decision":"approve"`,
	} {
		if err := wire.Unmarshal([]byte(raw), &scopev1.SudoApprovalAnswerFrame{}); err == nil {
			t.Errorf("%s: want an error", raw)
		}
	}
}
