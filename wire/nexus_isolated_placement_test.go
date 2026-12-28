package wire_test

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type placementVector struct {
	ID         string          `json:"id"`
	Type       string          `json:"type"`
	Body       json.RawMessage `json:"body"`
	Intent     json.RawMessage `json:"intent"`
	ReplaySafe bool            `json:"replay_safe"`
	MayReplace bool            `json:"may_replace"`
}

type placementVectors struct {
	Messages  []placementVector `json:"messages"`
	Decisions []placementVector `json:"decisions"`
	Refused   []placementVector `json:"refused"`
}

func loadPlacementVectors(t *testing.T) placementVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_isolated_placement.json")
	if err != nil {
		t.Fatal(err)
	}
	var v placementVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Decisions) == 0 || len(v.Refused) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// attemptAllowsReplacement applies the rules for one stored record.
func attemptAllowsReplacement(a *nexusv1.StoredIsolatedAttempt, replaySafe bool) bool {
	switch a.GetStatus() {
	case nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_FENCED_NEVER_ADMITTED:
		return true
	case nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_ADMITTED:
		return (a.JobState == "failed" || a.JobState == "cancelled") &&
			a.CleanupStatus == nexusv1.IsolationCleanupStatus_ISOLATION_CLEANUP_STATUS_VERIFIED &&
			(a.FailedPreExecution || replaySafe)
	}
	return false
}

// mayReplace applies "Uncertainty" and "Replacement" of isolated_placement.proto.
func mayReplace(t *testing.T, m proto.Message, intent *nexusv1.IsolatedPlacementBinding, replaySafe bool) bool {
	t.Helper()
	const (
		fenced   = nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_FENCED_NEVER_ADMITTED
		admitted = nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_ADMITTED
	)
	var attempt *nexusv1.StoredIsolatedAttempt
	var others []*nexusv1.StoredIsolatedAttempt
	// The status that goes with an outcome after which a replacement is possible.
	var want nexusv1.IsolatedAttemptStatus
	switch r := m.(type) {
	case *nexusv1.AdmitIsolatedPlacementResponse:
		attempt, others = r.Attempt, r.OtherAttempts
		switch r.Outcome {
		case nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_REFUSED_CAPACITY,
			nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_REFUSED_CAPABILITY,
			nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_FENCED:
			want = fenced
		case nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_ALREADY_ADMITTED:
			want = admitted
		}
	case *nexusv1.ResolveOrFenceIsolatedAttemptResponse:
		attempt, others = r.Attempt, r.OtherAttempts
		switch r.Outcome {
		case nexusv1.ResolveIsolatedOutcome_RESOLVE_ISOLATED_OUTCOME_FENCED_NEVER_ADMITTED:
			want = fenced
		case nexusv1.ResolveIsolatedOutcome_RESOLVE_ISOLATED_OUTCOME_ADMITTED_TERMINAL:
			want = admitted
		}
	case *nexusv1.CancelIsolatedPlacementResponse:
		attempt, others = r.Attempt, r.OtherAttempts
		switch r.Outcome {
		case nexusv1.CancelIsolatedOutcome_CANCEL_ISOLATED_OUTCOME_FENCED_NEVER_ADMITTED:
			want = fenced
		case nexusv1.CancelIsolatedOutcome_CANCEL_ISOLATED_OUTCOME_ALREADY_TERMINAL:
			want = admitted
		}
	default:
		t.Fatalf("%T is no response", m)
	}
	if want == 0 || attempt.GetStatus() != want || !proto.Equal(attempt.GetBinding(), intent) ||
		!attemptAllowsReplacement(attempt, replaySafe) {
		return false
	}
	for _, other := range others {
		if !attemptAllowsReplacement(other, replaySafe) {
			return false
		}
	}
	return true
}

func TestIsolatedPlacementMessages(t *testing.T) {
	for _, v := range loadPlacementVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			req, ok := m.(*nexusv1.AdmitIsolatedPlacementRequest)
			if !ok {
				return
			}
			if got := fmt.Sprintf("sha256:%x", sha256.Sum256(req.RawJob)); got != req.Binding.JobDigest {
				t.Errorf("job_digest is %s, want %s", req.Binding.JobDigest, got)
			}
			job := decodeStrict(t, "workfort.nexus.v1.SubmitJobRequest", req.RawJob).(*nexusv1.SubmitJobRequest)
			if !proto.Equal(job.Isolation, req.Binding.Isolation) {
				t.Errorf("raw_job has isolation %v, the binding %v", job.Isolation, req.Binding.Isolation)
			}
		})
	}
}

func TestIsolatedPlacementDecisions(t *testing.T) {
	// Every enum value that a response can carry, by full name of the enum.
	seen := map[protoreflect.FullName]map[protoreflect.EnumNumber]bool{}
	see := func(e protoreflect.Enum) {
		name := e.Descriptor().FullName()
		if seen[name] == nil {
			seen[name] = map[protoreflect.EnumNumber]bool{}
		}
		seen[name][e.Number()] = true
	}
	for _, v := range loadPlacementVectors(t).Decisions {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			intent := decodeStrict(t, "workfort.nexus.v1.IsolatedPlacementBinding", v.Intent).(*nexusv1.IsolatedPlacementBinding)
			if got := mayReplace(t, m, intent, v.ReplaySafe); got != v.MayReplace {
				t.Errorf("may replace: %v, want %v", got, v.MayReplace)
			}
			r := m.(interface {
				proto.Message
				GetAttempt() *nexusv1.StoredIsolatedAttempt
				GetOtherAttempts() []*nexusv1.StoredIsolatedAttempt
			})
			f := r.ProtoReflect().Descriptor().Fields().ByName("outcome")
			outcome, err := protoregistry.GlobalTypes.FindEnumByName(f.Enum().FullName())
			if err != nil {
				t.Fatal(err)
			}
			see(outcome.New(r.ProtoReflect().Get(f).Enum()))
			for _, a := range append(r.GetOtherAttempts(), r.GetAttempt()) {
				see(a.GetStatus())
				if b := a.GetBinding(); b != nil && (b.HeadGeneration < 1 || b.Attempt < 1 || len(b.MemberJobId) > 48) {
					t.Errorf("binding %v", b)
				}
				for _, e := range a.GetIsolationEvidence() {
					if e.JobId != a.Binding.MemberJobId {
						t.Errorf("evidence of %s for %s", e.JobId, a.Binding.MemberJobId)
					}
				}
			}
			// The binding of a decision that allows a replacement counts in full.
			if !v.MayReplace {
				return
			}
			fields := intent.ProtoReflect().Descriptor().Fields()
			for i := range fields.Len() {
				less := proto.Clone(intent).(*nexusv1.IsolatedPlacementBinding)
				less.ProtoReflect().Clear(fields.Get(i))
				if mayReplace(t, m, less, v.ReplaySafe) {
					t.Errorf("may replace with another %s", fields.Get(i).Name())
				}
			}
		})
	}
	for _, e := range []protoreflect.Enum{
		nexusv1.IsolatedAttemptStatus(0), nexusv1.AdmitIsolatedOutcome(0),
		nexusv1.ResolveIsolatedOutcome(0), nexusv1.CancelIsolatedOutcome(0),
	} {
		d := e.Descriptor()
		if n := len(seen[d.FullName()]); n != d.Values().Len() {
			t.Errorf("the vectors have %d of %d values of %s", n, d.Values().Len(), d.FullName())
		}
	}
}

// TestIsolatedPlacementRefused checks that a strict reader refuses what the `wire`
// helpers would drop.
func TestIsolatedPlacementRefused(t *testing.T) {
	for _, v := range loadPlacementVectors(t).Refused {
		t.Run(v.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
			if err != nil {
				t.Fatal(err)
			}
			if err := protojson.Unmarshal(v.Body, mt.New().Interface()); err == nil {
				t.Error("a strict reader accepts it")
			}
			if err := wire.Unmarshal(v.Body, mt.New().Interface()); err != nil {
				t.Errorf("refused for another reason: %v", err)
			}
		})
	}
}

// TestFailedPreExecutionDefault checks that only an explicit true is a proof.
func TestFailedPreExecutionDefault(t *testing.T) {
	for body, want := range map[string]bool{
		`{}`:                             false,
		`{"failed_pre_execution":null}`:  false,
		`{"failed_pre_execution":false}`: false,
		`{"failed_pre_execution":true}`:  true,
	} {
		var a nexusv1.StoredIsolatedAttempt
		if err := protojson.Unmarshal([]byte(body), &a); err != nil {
			t.Fatalf("%s: %v", body, err)
		}
		if a.FailedPreExecution != want {
			t.Errorf("%s: %v", body, a.FailedPreExecution)
		}
	}
}
