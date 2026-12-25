package wire_test

import (
	"crypto/ecdsa"
	"crypto/sha256"
	"crypto/x509"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
	"github.com/Work-Fort/Proto/wire"
)

// A test vector: the public half of a throwaway P-256 key, whose private half
// was never stored, and its signature over remote_job_disable_statement.json. A
// changed statement needs a new pair, here and in ts/src/remote_job.test.ts.
const (
	remoteJobPublicKey = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEeR4BAUagagvn7jUGjqiX+tp4fdIfgl15DriGN3NixUxG762yD0SUDAc8IqKT/ZuektiUwgHe6oQYrUE/4HWeHw=="
	remoteJobSignature = "MEYCIQC/BTF8tjVr4wthSl0RgxpQNwiv8q0tNySZToQlQi29hQIhAOQv4sXNDo/ELeBFnRyrEYd9boI/Sr+60VVB4vZogLuY"
)

func remoteJobDisableStatement() *scopev1.RemoteJobDisableStatement {
	return &scopev1.RemoteJobDisableStatement{
		Version: 1, Purpose: "workfort-remote-job-disable", MachineId: "machine-1", JobName: "deploy", Nonce: "nonce-1",
	}
}

// remoteJobSamples are the fixed jobs of another machine: the signed statement
// that switches one off, the local socket messages that sign it, states and runs.
func remoteJobSamples() map[string]proto.Message {
	startedAt := time.Date(2026, 12, 25, 4, 0, 0, 0, time.UTC)
	return map[string]proto.Message{
		"scope/v1/remote_job_disable_statement.json": remoteJobDisableStatement(),
		"scope/v1/sudo_approval_sign_job_off.json": &scopev1.SudoApprovalSignJobOffFrame{
			Type: "sign_job_off", MachineId: "machine-1", JobName: "deploy", Nonce: "nonce-1",
		},
		"scope/v1/sudo_approval_signed_job_off.json": &scopev1.SudoApprovalSignedFrame{
			Type: "signed", Id: "nonce-1", Statement: mustMarshal(remoteJobDisableStatement()),
			Signature: mustBase64(remoteJobSignature),
			KeyId:     sha256Hex(string(mustBase64(remoteJobPublicKey))), Algorithm: signatureAlgorithm,
		},
		"scope/v1/fixed_job_state_on.json": &scopev1.FixedJobState{
			MachineId: "machine-1", JobName: "deploy", Enabled: true, Nonce: "nonce-1",
			UpdatedAt: timestamppb.New(startedAt), Description: "Deploy a new version of a service",
		},
		"scope/v1/fixed_job_state_off.json": &scopev1.FixedJobState{
			MachineId: "machine-1", JobName: "deploy", Nonce: "nonce-2",
			UpdatedAt: timestamppb.New(startedAt.Add(time.Minute)), Description: "Deploy a new version of a service",
		},
		"scope/v1/fixed_job_run.json": &scopev1.FixedJobRun{
			Id: "run-1", MachineId: "machine-1", JobName: "deploy", Requester: "agent",
			Inputs: []*scopev1.FixedJobInput{
				{Name: "service", Value: "web"},
				{Name: "digest", Value: "sha256:" + sha256Hex("sample container image")},
			},
			StartedAt: timestamppb.New(startedAt), FinishedAt: timestamppb.New(startedAt.Add(42 * time.Second)),
			Result: "completed", ExitCode: proto.Int32(0),
		},
		"scope/v1/fixed_job_run_running.json": &scopev1.FixedJobRun{
			Id: "run-1", MachineId: "machine-1", JobName: "deploy", Requester: "agent",
			Inputs: []*scopev1.FixedJobInput{
				{Name: "service", Value: "web"},
				{Name: "digest", Value: "sha256:" + sha256Hex("sample container image")},
			},
			StartedAt: timestamppb.New(startedAt),
		},
		"scope/v1/fixed_job_run_timed_out.json": &scopev1.FixedJobRun{
			Id: "run-2", MachineId: "machine-1", JobName: "cleanup", Requester: "agent",
			StartedAt: timestamppb.New(startedAt), FinishedAt: timestamppb.New(startedAt.Add(10 * time.Minute)),
			Result: "timed_out",
		},
		"scope/v1/fixed_job_run_unknown.json": &scopev1.FixedJobRun{
			Id: "run-3", MachineId: "machine-1", JobName: "cleanup", Requester: "agent",
			StartedAt: timestamppb.New(startedAt), Result: "unknown",
		},
	}
}

// The signed statement says what the sign_job_off message asked for, and the
// signature holds for nothing else.
func TestRemoteJobDisableSignature(t *testing.T) {
	samples := remoteJobSamples()
	sign := samples["scope/v1/sudo_approval_sign_job_off.json"].(*scopev1.SudoApprovalSignJobOffFrame)
	signed := samples["scope/v1/sudo_approval_signed_job_off.json"].(*scopev1.SudoApprovalSignedFrame)

	parsed, err := x509.ParsePKIXPublicKey(mustBase64(remoteJobPublicKey))
	if err != nil {
		t.Fatal(err)
	}
	pub, ok := parsed.(*ecdsa.PublicKey)
	if !ok || pub.Curve.Params().Name != "P-256" {
		t.Fatalf("got key %T, want P-256", parsed)
	}
	valid := func(statement []byte) bool {
		sum := sha256.Sum256(statement)
		return ecdsa.VerifyASN1(pub, sum[:], signed.Signature)
	}
	if !valid(signed.Statement) {
		t.Error("the signature is not valid for the statement")
	}

	var statement scopev1.RemoteJobDisableStatement
	if err := wire.Unmarshal(signed.Statement, &statement); err != nil {
		t.Fatal(err)
	}
	if statement.MachineId != sign.MachineId || statement.JobName != sign.JobName ||
		statement.Nonce != sign.Nonce || signed.Id != sign.Nonce {
		t.Errorf("statement %v is not what %v asked for", &statement, sign)
	}
	state := samples["scope/v1/fixed_job_state_on.json"].(*scopev1.FixedJobState)
	if statement.MachineId != state.MachineId || statement.JobName != state.JobName || statement.Nonce != state.Nonce {
		t.Errorf("statement %v is not for the job in %v", &statement, state)
	}
	statement.Nonce = samples["scope/v1/fixed_job_state_off.json"].(*scopev1.FixedJobState).Nonce
	if valid(mustMarshal(&statement)) {
		t.Error("the signature is also valid for another nonce")
	}
}

// Read as the other kind, a statement keeps its purpose, by which the root
// service refuses it.
func TestRemoteStatementPurposesDiffer(t *testing.T) {
	var approval scopev1.RemoteApprovalStatement
	if err := wire.Unmarshal(mustMarshal(remoteJobDisableStatement()), &approval); err != nil {
		t.Fatal(err)
	}
	if approval.Purpose == remoteApprovalStatement().Purpose || approval.Decision != "" {
		t.Errorf("a job statement reads as the approval %v", &approval)
	}
	var disable scopev1.RemoteJobDisableStatement
	if err := wire.Unmarshal(mustMarshal(remoteApprovalStatement()), &disable); err != nil {
		t.Fatal(err)
	}
	if disable.Purpose == remoteJobDisableStatement().Purpose || disable.JobName != "" || disable.Nonce != "" {
		t.Errorf("an approval reads as the job statement %v", &disable)
	}
}

// Exit code 0 differs from none.
func TestFixedJobRunExitCode(t *testing.T) {
	for raw, want := range map[string]bool{
		`{"result":"completed","exit_code":0}`: true,
		`{"result":"unknown"}`:                 false,
	} {
		var run scopev1.FixedJobRun
		if err := wire.Unmarshal([]byte(raw), &run); err != nil {
			t.Fatal(err)
		}
		if got := run.ExitCode != nil; got != want {
			t.Errorf("%s: got exit code %v, want %v", raw, got, want)
		}
	}
}
