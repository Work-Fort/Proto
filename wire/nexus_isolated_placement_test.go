package wire_test

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type placementVector struct {
	ID            string          `json:"id"`
	Type          string          `json:"type"`
	Body          json.RawMessage `json:"body"`
	Intent        json.RawMessage `json:"intent"`
	Head          placementHead   `json:"head"`
	SafeToReplace bool            `json:"safe_to_replace"`
	MayDispatch   bool            `json:"may_dispatch"`
	Mismatch      []string        `json:"mismatch"`
	Member        string          `json:"member"`
	Isolation     json.RawMessage `json:"isolation"`
	MayPlace      bool            `json:"may_place"`
}

// placementHead is what a head stored about a job, apart from the intent for the
// attempt that it asks about.
type placementHead struct {
	PriorIntents    []json.RawMessage `json:"prior_intents"`
	ReplaySafe      bool              `json:"replay_safe"`
	CancelRequested bool              `json:"cancel_requested"`
	RetriesLeft     int               `json:"retries_left"`
	RetryableCodes  []string          `json:"retryable_codes"`
}

type placementVectors struct {
	Messages          []placementVector `json:"messages"`
	Capabilities      []placementVector `json:"capabilities"`
	InvalidAdmissions []placementVector `json:"invalid_admissions"`
	Decisions         []placementVector `json:"decisions"`
	Refused           []placementVector `json:"refused"`
	UnknownNumbers    []placementVector `json:"unknown_numbers"`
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
	for _, list := range [][]placementVector{
		v.Messages, v.Capabilities, v.InvalidAdmissions, v.Decisions, v.Refused, v.UnknownNumbers,
	} {
		if len(list) == 0 {
			t.Fatal("no vectors")
		}
	}
	return v
}

// checkEnums refuses an enum value that isn't defined, at every level. protojson
// accepts such a number even without DiscardUnknown.
func checkEnums(m protoreflect.Message) error {
	var err error
	m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		check := func(d protoreflect.FieldDescriptor, v protoreflect.Value) {
			switch {
			case err != nil:
			case d.Enum() != nil:
				if d.Enum().Values().ByNumber(v.Enum()) == nil {
					err = fmt.Errorf("%s has the unknown value %d", d.FullName(), v.Enum())
				}
			case d.Message() != nil:
				err = checkEnums(v.Message())
			}
		}
		switch {
		case f.IsList():
			for i := range v.List().Len() {
				check(f, v.List().Get(i))
			}
		case f.IsMap():
			v.Map().Range(func(_ protoreflect.MapKey, v protoreflect.Value) bool {
				check(f.MapValue(), v)
				return err == nil
			})
		default:
			check(f, v)
		}
		return err == nil
	})
	return err
}

// mayPlace applies "Discovery" of isolated_placement.proto.
func mayPlace(r *nexusv1.ListIsolatedCapabilitiesResponse, member string, need *nexusv1.IsolationRequirement) bool {
	if r.Machine == "" || r.Machine != member || checkEnums(r.ProtoReflect()) != nil {
		return false
	}
	token := map[nexusv1.IsolationProfile]string{
		nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_OFFLINE:   "isolation.v1.kata_offline",
		nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_INFERENCE: "isolation.v1.kata_inference",
	}[need.Profile]
	return token != "" && slices.ContainsFunc(r.Capabilities, func(c *nexusv1.IsolatedCapability) bool {
		return c.Profile == need.Profile && c.CapabilityToken == token && c.VsockNetnsVerified &&
			c.Hypervisor != "" && (need.RequiredVmm == "" || c.Hypervisor == need.RequiredVmm) &&
			(need.Profile != nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_INFERENCE ||
				slices.Contains(c.InferenceEndpoints, need.InferenceEndpoint))
	})
}

// admissionMismatch lists what in raw_job doesn't match the binding.
func admissionMismatch(t *testing.T, req *nexusv1.AdmitIsolatedPlacementRequest) []string {
	t.Helper()
	var bad []string
	job := decodeStrict(t, "workfort.nexus.v1.SubmitJobRequest", req.RawJob).(*nexusv1.SubmitJobRequest)
	if job.Id == "" || job.Id != req.Binding.MemberJobId {
		bad = append(bad, "id")
	}
	if fmt.Sprintf("sha256:%x", sha256.Sum256(req.RawJob)) != req.Binding.JobDigest {
		bad = append(bad, "digest")
	}
	if job.Isolation == nil || !proto.Equal(job.Isolation, req.Binding.Isolation) {
		bad = append(bad, "isolation")
	}
	return bad
}

// ended says whether an admitted job ended without completing. Any other state,
// also one that isn't known, is not an end.
func ended(a *nexusv1.StoredIsolatedAttempt) bool {
	return a.JobState == "failed" || a.JobState == "cancelled"
}

// attemptSafeToReplace applies the rules for one stored record.
func attemptSafeToReplace(a *nexusv1.StoredIsolatedAttempt, replaySafe bool) bool {
	switch a.GetStatus() {
	case nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_FENCED_NEVER_ADMITTED:
		// Nothing but the binding and the status goes with a fence.
		return proto.Equal(a, &nexusv1.StoredIsolatedAttempt{Binding: a.Binding, Status: a.Status})
	case nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_ADMITTED:
		if a.FailedPreExecution && (a.SinkReceipt != nil || a.VerifiedHypervisor != "" ||
			slices.ContainsFunc(a.IsolationEvidence, func(e *nexusv1.IsolationEvidence) bool {
				return e.ActualVmm != "" || e.GetKvmVmActive() || e.GetKvmVcpuActive()
			})) {
			return false
		}
		return ended(a) &&
			a.CleanupStatus == nexusv1.IsolationCleanupStatus_ISOLATION_CLEANUP_STATUS_VERIFIED &&
			(a.FailedPreExecution || replaySafe)
	}
	return false
}

// placementResponse is any of the three answers.
type placementResponse interface {
	proto.Message
	GetAttempt() *nexusv1.StoredIsolatedAttempt
	GetOtherAttempts() []*nexusv1.StoredIsolatedAttempt
}

// safeToReplace applies "Uncertainty" and question 1 of "Replacement" of
// isolated_placement.proto. prior are the other intents that the head stored for
// the generation.
func safeToReplace(t *testing.T, m placementResponse, intent *nexusv1.IsolatedPlacementBinding, prior []*nexusv1.IsolatedPlacementBinding, replaySafe bool) bool {
	t.Helper()
	const (
		fenced   = nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_FENCED_NEVER_ADMITTED
		admitted = nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_ADMITTED
	)
	// The status that goes with an outcome after which a replacement is possible.
	var want nexusv1.IsolatedAttemptStatus
	switch r := m.(type) {
	case *nexusv1.AdmitIsolatedPlacementResponse:
		switch r.Outcome {
		case nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_REFUSED_CAPACITY,
			nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_REFUSED_CAPABILITY,
			nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_FENCED:
			want = fenced
		case nexusv1.AdmitIsolatedOutcome_ADMIT_ISOLATED_OUTCOME_ALREADY_ADMITTED:
			want = admitted
		}
	case *nexusv1.ResolveOrFenceIsolatedAttemptResponse:
		switch r.Outcome {
		case nexusv1.ResolveIsolatedOutcome_RESOLVE_ISOLATED_OUTCOME_FENCED_NEVER_ADMITTED:
			want = fenced
		case nexusv1.ResolveIsolatedOutcome_RESOLVE_ISOLATED_OUTCOME_ADMITTED_TERMINAL:
			want = admitted
		}
	case *nexusv1.CancelIsolatedPlacementResponse:
		switch r.Outcome {
		case nexusv1.CancelIsolatedOutcome_CANCEL_ISOLATED_OUTCOME_FENCED_NEVER_ADMITTED:
			want = fenced
		case nexusv1.CancelIsolatedOutcome_CANCEL_ISOLATED_OUTCOME_ALREADY_TERMINAL:
			want = admitted
		}
	default:
		t.Fatalf("%T is no response", m)
	}
	attempt := m.GetAttempt()
	if checkEnums(m.ProtoReflect()) != nil || want == 0 || attempt.GetStatus() != want ||
		attempt.GetBinding() == nil || !proto.Equal(attempt.GetBinding(), intent) ||
		!attemptSafeToReplace(attempt, replaySafe) {
		return false
	}
	// Each stored intent may account for one record.
	left := slices.Clone(prior)
	for _, other := range m.GetOtherAttempts() {
		i := slices.IndexFunc(left, func(b *nexusv1.IsolatedPlacementBinding) bool {
			return other.GetBinding() != nil && proto.Equal(b, other.GetBinding())
		})
		if i < 0 || !attemptSafeToReplace(other, replaySafe) {
			return false
		}
		left = slices.Delete(left, i, i+1)
	}
	return true
}

// headMayDispatch applies question 2 of "Replacement", for a response that is
// safe to replace.
func headMayDispatch(m placementResponse, h placementHead) bool {
	if h.CancelRequested {
		return false
	}
	for _, a := range append([]*nexusv1.StoredIsolatedAttempt{m.GetAttempt()}, m.GetOtherAttempts()...) {
		if a.GetStatus() == nexusv1.IsolatedAttemptStatus_ISOLATED_ATTEMPT_STATUS_ADMITTED &&
			(a.JobState != "failed" || !slices.Contains(h.RetryableCodes, a.ErrorCode) || h.RetriesLeft < 1) {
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
			if bad := admissionMismatch(t, req); bad != nil {
				t.Errorf("raw_job doesn't match the binding: %v", bad)
			}
		})
	}
}

func TestIsolatedPlacementInvalidAdmissions(t *testing.T) {
	for _, v := range loadPlacementVectors(t).InvalidAdmissions {
		t.Run(v.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.nexus.v1.AdmitIsolatedPlacementRequest", v.Body).(*nexusv1.AdmitIsolatedPlacementRequest)
			if got := admissionMismatch(t, req); len(got) == 0 || !slices.Equal(got, v.Mismatch) {
				t.Errorf("mismatch %v, want %v", got, v.Mismatch)
			}
		})
	}
}

func TestIsolatedCapabilities(t *testing.T) {
	for _, v := range loadPlacementVectors(t).Capabilities {
		t.Run(v.ID, func(t *testing.T) {
			r := decodeStrict(t, "workfort.nexus.v1.ListIsolatedCapabilitiesResponse", v.Body).(*nexusv1.ListIsolatedCapabilitiesResponse)
			checkBinary(t, r)
			need := decodeStrict(t, "workfort.nexus.v1.IsolationRequirement", v.Isolation).(*nexusv1.IsolationRequirement)
			if got := mayPlace(r, v.Member, need); got != v.MayPlace {
				t.Errorf("may place: %v, want %v", got, v.MayPlace)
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
			r := decodeStrict(t, v.Type, v.Body).(placementResponse)
			checkBinary(t, r)
			intent := decodeStrict(t, "workfort.nexus.v1.IsolatedPlacementBinding", v.Intent).(*nexusv1.IsolatedPlacementBinding)
			var prior []*nexusv1.IsolatedPlacementBinding
			for _, raw := range v.Head.PriorIntents {
				b := decodeStrict(t, "workfort.nexus.v1.IsolatedPlacementBinding", raw).(*nexusv1.IsolatedPlacementBinding)
				if b.Head != intent.Head || b.HeadJob != intent.HeadJob ||
					b.HeadGeneration != intent.HeadGeneration || b.Attempt == intent.Attempt {
					t.Errorf("%v is no other intent of this generation", b)
				}
				prior = append(prior, b)
			}
			safe := safeToReplace(t, r, intent, prior, v.Head.ReplaySafe)
			if safe != v.SafeToReplace {
				t.Errorf("safe to replace: %v, want %v", safe, v.SafeToReplace)
			}
			if got := safe && headMayDispatch(r, v.Head); got != v.MayDispatch {
				t.Errorf("may dispatch: %v, want %v", got, v.MayDispatch)
			}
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
			// The bindings of a decision that allows a replacement count in full.
			if !v.SafeToReplace {
				return
			}
			fields := intent.ProtoReflect().Descriptor().Fields()
			for i := range fields.Len() {
				without := func(b *nexusv1.IsolatedPlacementBinding) *nexusv1.IsolatedPlacementBinding {
					less := proto.Clone(b).(*nexusv1.IsolatedPlacementBinding)
					less.ProtoReflect().Clear(fields.Get(i))
					return less
				}
				if safeToReplace(t, r, without(intent), prior, v.Head.ReplaySafe) {
					t.Errorf("safe to replace with another %s", fields.Get(i).Name())
				}
				if len(r.GetOtherAttempts()) == 0 {
					continue
				}
				changed := slices.Clone(prior)
				for j := range changed {
					changed[j] = without(changed[j])
				}
				if safeToReplace(t, r, intent, changed, v.Head.ReplaySafe) {
					t.Errorf("safe to replace with another %s of another attempt", fields.Get(i).Name())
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

// TestIsolatedPlacementUnknownNumbers checks that enum numbers are checked apart
// from decoding, because protojson accepts any.
func TestIsolatedPlacementUnknownNumbers(t *testing.T) {
	for _, v := range loadPlacementVectors(t).UnknownNumbers {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			if checkEnums(m.ProtoReflect()) == nil {
				t.Error("an unknown enum number is accepted")
			}
		})
	}
	v := loadPlacementVectors(t)
	for _, v := range append(v.Messages, v.Decisions...) {
		if err := checkEnums(decodeStrict(t, v.Type, v.Body).ProtoReflect()); err != nil {
			t.Errorf("%s: %v", v.ID, err)
		}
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
