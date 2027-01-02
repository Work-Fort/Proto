package wire_test

import (
	"crypto/ecdsa"
	"crypto/sha256"
	"crypto/x509"
	"encoding/base64"
	"encoding/json"
	"os"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
	"github.com/Work-Fort/Proto/wire"
)

const signatureAlgorithm = "ecdsa-p256-sha256"

// A test vector: the public half of a throwaway P-256 key, whose private half
// was never stored, and its signature over remote_approval_statement.json. A
// changed request or statement needs a new pair.
const (
	remoteApprovalPublicKey = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAExNCP6C5HyWGQ41xxMWcZBWSOM2nhIEu74lD8VmlU0JCodIcFvL4AtREtvHh0MQqELdsXJd3GJc1rj71nsORlJg=="
	remoteApprovalSignature = "MEUCIC/SVnLK0NC+dK5BnonFFYN/N7fnl5+GAxNCXyVqSIw8AiEA6hKWEOwQ7Aq3VwIKMDLktlTAH1cZ5AEsXcIJvnup9AY="
)

// preparationOutput is what a preparation step printed. The markup in it is
// shown as it is.
const preparationOutput = "Changes:\n\t~ web: v1 -> v2 <b>\n1 to update\n"

func mustBase64(s string) []byte {
	raw, err := base64.StdEncoding.DecodeString(s)
	if err != nil {
		panic(err)
	}
	return raw
}

func mustMarshal(m proto.Message) []byte {
	raw, err := wire.Marshal(m)
	if err != nil {
		panic(err)
	}
	return raw
}

func remoteApprovalRequest() *scopev1.RemoteApprovalRequest {
	createdAt := time.Date(2026, 12, 25, 4, 0, 0, 0, time.UTC)
	return &scopev1.RemoteApprovalRequest{
		Version: 1, MachineId: "machine-1", Id: "req-3", Host: "server", Requester: "agent",
		Cwd: "/home/agent", Executable: "/usr/bin/bash",
		Argv:      []string{"bash", "setup.sh", ""},
		Script:    proto.String("#!/bin/bash\nset -eu\necho \"héllo\" > /etc/motd && true\n"),
		Warnings:  []string{"Runs a shell"},
		CreatedAt: timestamppb.New(createdAt), ExpiresAt: timestamppb.New(createdAt.Add(10 * time.Minute)),
		NotifyAgentId: proto.String("agent-1"),
	}
}

func fortRequester() *scopev1.FortRequester {
	return &scopev1.FortRequester{
		FortId: "fort-1", FortName: "Home Fort", Principal: "demo-lead", LeaseId: "lease-1", LeaseGeneration: 7,
	}
}

// requestReason is what an agent wrote. The markup in it is shown as it is.
const requestReason = "Install the <b>update</b>"

func remoteApprovalStatement() *scopev1.RemoteApprovalStatement {
	return &scopev1.RemoteApprovalStatement{
		Version: 1, Purpose: "workfort-remote-approval", MachineId: "machine-1", RequestId: "req-3",
		RequestSha256: sha256Hex(string(mustMarshal(remoteApprovalRequest()))), Decision: "approve",
	}
}

// remoteApprovalSamples are the signed remote approval types and the local
// socket messages that sign them.
func remoteApprovalSamples() map[string]proto.Message {
	publicKey := mustBase64(remoteApprovalPublicKey)
	keyID := sha256Hex(string(publicKey))
	return map[string]proto.Message{
		"scope/v1/remote_approval_request.json": remoteApprovalRequest(),
		"scope/v1/remote_approval_request_details.json": &scopev1.RemoteApprovalRequest{
			Version: 1, MachineId: "machine-1", Id: "req-4", Host: "server", Requester: "agent",
			Cwd: "/home/agent", Executable: "/usr/bin/deploy", Argv: []string{"deploy", "web"},
			CreatedAt: timestamppb.New(time.Date(2026, 12, 25, 4, 0, 0, 0, time.UTC)),
			Details:   proto.String(preparationOutput),
		},
		"scope/v1/remote_approval_request_fort.json": &scopev1.RemoteApprovalRequest{
			Version: 2, MachineId: "machine-1", Id: "req-5", Host: "server", Requester: "helper",
			Cwd: "/", Executable: "/usr/bin/pacman", Argv: []string{"pacman", "-Syu"},
			CreatedAt:     timestamppb.New(time.Date(2026, 12, 25, 4, 0, 0, 0, time.UTC)),
			NotifyAgentId: proto.String("demo-lead"), FortRequester: fortRequester(), Reason: proto.String(requestReason),
		},
		"scope/v1/remote_approval_statement.json": remoteApprovalStatement(),
		"scope/v1/sudo_approval_device_key.json": &scopev1.SudoApprovalDeviceKeyFrame{
			Type: "device_key", KeyId: keyID, Algorithm: signatureAlgorithm, PublicKey: publicKey,
		},
		"scope/v1/sudo_approval_sign.json": &scopev1.SudoApprovalSignFrame{
			Type: "sign", Request: mustMarshal(remoteApprovalRequest()), Decision: "approve",
		},
		"scope/v1/sudo_approval_signed.json": &scopev1.SudoApprovalSignedFrame{
			Type: "signed", Id: "req-3", Statement: mustMarshal(remoteApprovalStatement()),
			Signature: mustBase64(remoteApprovalSignature), KeyId: keyID, Algorithm: signatureAlgorithm,
		},
		"scope/v1/sudo_approval_error_unparsed.json": &scopev1.SudoApprovalErrorFrame{
			Type: "error", Code: "invalid_request", Message: "the request could not be read",
		},
	}
}

// signedDecisionSamples are Flow's side: any signature, whose statement Flow
// doesn't read.
func signedDecisionSamples() map[string]proto.Message {
	signature := &flowv1.ApprovalSignature{
		KeyId: sha256Hex("sample public key"), Algorithm: signatureAlgorithm,
		// Not UTF-8, and with characters that differ in URL-safe base64.
		Statement: []byte{0x00, 0xff, 0xfe, 0xfb, 0xef, 0xbe}, Signature: []byte("sample signature"),
	}
	digest := sha256Hex("sample container image deploy action")
	return map[string]proto.Message{
		"flow/v1/approve_work_item_request_signed.json": &flowv1.ApproveWorkItemRequest{
			SubjectDigest: digest, Signature: signature,
		},
		"flow/v1/reject_work_item_request_signed.json": &flowv1.RejectWorkItemRequest{
			Comment: "The destination is wrong.", Signature: signature,
		},
		"flow/v1/list_work_item_approvals_response.json": &flowv1.ListWorkItemApprovalsResponse{
			Approvals: []*flowv1.WorkItemApproval{
				{
					Id: "apr_1", WorkItemId: "wi_6450fabc", StepId: "stp_approval", AgentId: "sample-lead",
					Decision: "approved", Timestamp: timestamppb.New(firedAt), ApproverKind: "user",
					SubjectDigest: digest, Signature: signature,
				},
				{
					Id: "apr_2", WorkItemId: "wi_6450fabc", StepId: "stp_approval", AgentId: "sample-lead",
					Decision: "rejected", Timestamp: timestamppb.New(firedAt), ApproverKind: "user",
				},
			},
		},
		"flow/v1/template_step_signed_gate.json": &flowv1.TemplateStep{
			Id: "stp_approval", Key: "approval", Name: "Approval", Type: "gate", Position: 1,
			Approval: &flowv1.StepApproval{
				Mode: "any", RequiredApprovers: 1, ApproverRoleId: "rol_1",
				RequireSignature: true, AllowNonApproverClose: true,
			},
		},
		"flow/v1/item_gate_signed.json": &flowv1.ItemGate{
			CanApprove: true, CanReject: true, RequireSignature: true,
			Subject: &flowv1.ApprovalSubject{
				Kind: "container-image-deploy", Ref: "sha256:" + sha256Hex("sample container image"), Digest: digest,
			},
		},
		"flow/v1/instance_item_event.json": &flowv1.InstanceItemEvent{ItemId: "wi_6450fabc", Event: "gate.approved"},
	}
}

// The samples follow the formats that remote_approval.proto defines, end to
// end: request bytes, statement, key ID and signature.
func TestRemoteApprovalSignature(t *testing.T) {
	samples := remoteApprovalSamples()
	key := samples["scope/v1/sudo_approval_device_key.json"].(*scopev1.SudoApprovalDeviceKeyFrame)
	sign := samples["scope/v1/sudo_approval_sign.json"].(*scopev1.SudoApprovalSignFrame)
	signed := samples["scope/v1/sudo_approval_signed.json"].(*scopev1.SudoApprovalSignedFrame)

	parsed, err := x509.ParsePKIXPublicKey(key.PublicKey)
	if err != nil {
		t.Fatal(err)
	}
	pub, ok := parsed.(*ecdsa.PublicKey)
	if !ok || pub.Curve.Params().Name != "P-256" {
		t.Fatalf("got key %T, want P-256", parsed)
	}
	if signed.KeyId != key.KeyId || key.KeyId != sha256Hex(string(key.PublicKey)) {
		t.Errorf("key_id %q is not the SHA-256 of the public key", signed.KeyId)
	}
	valid := func(statement []byte) bool {
		sum := sha256.Sum256(statement)
		return ecdsa.VerifyASN1(pub, sum[:], signed.Signature)
	}
	if !valid(signed.Statement) {
		t.Error("the signature is not valid for the statement")
	}

	var request scopev1.RemoteApprovalRequest
	if err := wire.Unmarshal(sign.Request, &request); err != nil {
		t.Fatal(err)
	}
	var statement scopev1.RemoteApprovalStatement
	if err := wire.Unmarshal(signed.Statement, &statement); err != nil {
		t.Fatal(err)
	}
	if statement.RequestSha256 != sha256Hex(string(sign.Request)) || statement.RequestId != request.Id ||
		statement.MachineId != request.MachineId || signed.Id != request.Id {
		t.Errorf("statement %v is not about request %v", &statement, &request)
	}

	statement.Decision = "deny"
	if valid(mustMarshal(&statement)) {
		t.Error("the signature is also valid for another decision")
	}
}

// RemoteApprovalRequest has every field of the local request but the frame's
// "type", so that a new one isn't forgotten there.
func TestRemoteApprovalRequestHasLocalFields(t *testing.T) {
	remote := (&scopev1.RemoteApprovalRequest{}).ProtoReflect().Descriptor().Fields()
	local := (&scopev1.SudoApprovalRequestFrame{}).ProtoReflect().Descriptor().Fields()
	for i := range local.Len() {
		want := local.Get(i)
		if want.Name() == "type" {
			continue
		}
		got := remote.ByName(want.Name())
		if got == nil || got.Kind() != want.Kind() || got.Cardinality() != want.Cardinality() ||
			got.HasPresence() != want.HasPresence() {
			t.Errorf("%s: got %v, want %v", want.Name(), got, want)
		}
	}
	if got, want := remote.Len(), local.Len()-1+2; got != want {
		t.Errorf("got %d fields, want %d: those of the local request, version and machine_id", got, want)
	}
}

// remoteApprovalProblem is why an approver that knows the versions up to the given one
// doesn't show or sign a request. Empty: it does.
func remoteApprovalProblem(r *scopev1.RemoteApprovalRequest, known int32) string {
	if r.GetVersion() < 1 || r.GetVersion() > known {
		return "version"
	}
	if known == 1 {
		return "" // It doesn't know the later fields.
	}
	f := r.GetFortRequester()
	switch {
	case r.GetVersion() == 1 && (f != nil || r.Reason != nil):
		return "attribution in version 1"
	case f == nil:
		return ""
	case f.GetFortId() == "" || f.GetFortName() == "" || f.GetPrincipal() == "" || f.GetLeaseId() == "" || f.GetLeaseGeneration() == 0:
		return "incomplete fort_requester"
	case r.GetInlineApprove():
		return "inline_approve"
	}
	return ""
}

func TestRemoteApprovalVersions(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/scope_remote_approval_v2.json")
	if err != nil {
		t.Fatal(err)
	}
	var v struct {
		Requests []struct {
			ID            string `json:"id"`
			Request       string `json:"request"`
			RequestSHA256 string `json:"request_sha256"`
			V1Approver    string `json:"v1_approver"`
			V2Approver    string `json:"v2_approver"`
			Statement     string `json:"statement"`
		} `json:"requests"`
		Frames []struct {
			ID            string          `json:"id"`
			Body          json.RawMessage `json:"body"`
			InlineApprove bool            `json:"inline_approve"`
		} `json:"frames"`
	}
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Frames) == 0 {
		t.Fatal("no vectors")
	}
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			r := decodeStrict(t, "workfort.scope.v1.RemoteApprovalRequest", json.RawMessage(c.Request)).(*scopev1.RemoteApprovalRequest)
			if got := string(mustMarshal(r)); got != c.Request {
				t.Errorf("written as %s, want %s", got, c.Request)
			}
			if got := remoteApprovalProblem(r, 1); got != c.V1Approver {
				t.Errorf("an approver of version 1: %q, want %q", got, c.V1Approver)
			}
			if got := remoteApprovalProblem(r, 2); got != c.V2Approver {
				t.Errorf("an approver of version 2: %q, want %q", got, c.V2Approver)
			}
			if got := sha256Hex(c.Request); got != c.RequestSHA256 {
				t.Errorf("SHA-256 %s, want %s", got, c.RequestSHA256)
			}
			if (c.Statement != "") != (c.V2Approver == "") {
				t.Fatal("a statement is for the requests that an approver of version 2 signs")
			}
			if c.Statement == "" {
				return
			}
			want := &scopev1.RemoteApprovalStatement{
				Version: 1, Purpose: "workfort-remote-approval", MachineId: r.GetMachineId(), RequestId: r.GetId(),
				RequestSha256: c.RequestSHA256, Decision: "approve",
			}
			if got := string(mustMarshal(want)); got != c.Statement {
				t.Errorf("statement %s, want %s", got, c.Statement)
			}
		})
	}
	for _, c := range v.Frames {
		t.Run("frame: "+c.ID, func(t *testing.T) {
			f := decodeStrict(t, "workfort.scope.v1.SudoApprovalRequestFrame", c.Body).(*scopev1.SudoApprovalRequestFrame)
			if got := f.GetInlineApprove() && f.GetFortRequester() == nil; got != c.InlineApprove {
				t.Errorf("approving on the notification: %v, want %v", got, c.InlineApprove)
			}
		})
	}
}

// What a sender leaves out must never approve or count as a signature.
func TestRemoteApprovalAbsentFields(t *testing.T) {
	var statement scopev1.RemoteApprovalStatement
	if err := wire.Unmarshal([]byte(`{"version":1}`), &statement); err != nil {
		t.Fatal(err)
	}
	if statement.Decision != "" || statement.Purpose != "" {
		t.Errorf("got %v, want no decision or purpose", &statement)
	}
	// No preparation step differs from one without output.
	for body, want := range map[string]bool{`{"version":1}`: false, `{"version":1,"details":""}`: true} {
		var request scopev1.RemoteApprovalRequest
		if err := wire.Unmarshal([]byte(body), &request); err != nil {
			t.Fatal(err)
		}
		if got := request.Details != nil; got != want {
			t.Errorf("%s: got details %v, want %v", body, got, want)
		}
	}
	var approve flowv1.ApproveWorkItemRequest
	if err := wire.Unmarshal([]byte(`{"subject_digest":"d"}`), &approve); err != nil {
		t.Fatal(err)
	}
	if approve.Signature != nil {
		t.Errorf("got signature %v, want none", approve.Signature)
	}
	var approval flowv1.StepApproval
	if err := wire.Unmarshal([]byte(`{"mode":"any"}`), &approval); err != nil {
		t.Fatal(err)
	}
	if approval.AllowNonApproverClose || approval.RequireSignature {
		t.Errorf("got %v, want both settings off", &approval)
	}
	if err := wire.Unmarshal([]byte(`{"type":"sign","request":"not base64!"}`), &scopev1.SudoApprovalSignFrame{}); err == nil {
		t.Error("want an error for request bytes that aren't base64")
	}
}
