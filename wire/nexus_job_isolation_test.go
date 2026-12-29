package wire_test

import (
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type isolationVectors struct {
	Requests []struct {
		ID       string          `json:"id"`
		Accepted bool            `json:"accepted"`
		Body     json.RawMessage `json:"body"`
	} `json:"requests"`
	Jobs []struct {
		ID                   string          `json:"id"`
		QualifiedImageDigest string          `json:"qualified_image_digest"`
		Body                 json.RawMessage `json:"body"`
	} `json:"jobs"`
	ImageDigests []struct {
		ID    string `json:"id"`
		Value string `json:"value"`
		Valid bool   `json:"valid"`
	} `json:"image_digests"`
}

func loadIsolationVectors(t *testing.T) isolationVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_job_isolation.json")
	if err != nil {
		t.Fatal(err)
	}
	var v isolationVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Jobs) == 0 || len(v.ImageDigests) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// isolationAccepted applies the field rules of IsolationRequirement.
func isolationAccepted(r *nexusv1.IsolationRequirement) bool {
	if r == nil {
		return true
	}
	switch r.Profile {
	case nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_OFFLINE:
		return r.InferenceEndpoint == ""
	case nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_INFERENCE:
		return r.InferenceEndpoint != "" && !strings.ContainsAny(r.InferenceEndpoint, ":/")
	}
	return false
}

// provesIsolation applies the rules for a record with the result PASSED.
func provesIsolation(r *nexusv1.IsolationRequirement, e *nexusv1.IsolationEvidence) bool {
	channel := nexusv1.IsolationChannelMode_ISOLATION_CHANNEL_MODE_NONE
	if r.Profile == nexusv1.IsolationProfile_ISOLATION_PROFILE_KATA_INFERENCE {
		channel = nexusv1.IsolationChannelMode_ISOLATION_CHANNEL_MODE_SINGLE_ENDPOINT
	}
	return e.RequestedProfile == r.Profile && e.RequestedVmm == r.RequiredVmm &&
		e.ActualRuntime != "" && e.ActualVmm != "" && (r.RequiredVmm == "" || e.ActualVmm == r.RequiredVmm) &&
		e.GetKvmVmActive() && e.GetKvmVcpuActive() && e.KernelIdentity != "" &&
		e.GuestInterfaces != nil && e.EffectiveExports != nil &&
		e.GuestRoutes != nil && len(e.GuestRoutes.Values) == 0 &&
		e.ChannelMode == channel && e.EnforcedInferenceEndpoint == r.InferenceEndpoint && e.VerifiedAt != ""
}

// checkBinary checks that m survives the binary format.
func checkBinary(t *testing.T, m proto.Message) {
	t.Helper()
	b, err := proto.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	got := m.ProtoReflect().New().Interface()
	if err := proto.Unmarshal(b, got); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(got, m) {
		t.Errorf("binary:\n got %v\nwant %v", got, m)
	}
}

func TestJobIsolationRequests(t *testing.T) {
	for _, v := range loadIsolationVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.nexus.v1.SubmitJobRequest", v.Body).(*nexusv1.SubmitJobRequest)
			checkBinary(t, req)
			if (req.Isolation == nil) != (v.ID == "omitted") {
				t.Errorf("isolation is %v", req.Isolation)
			}
			if got := isolationAccepted(req.Isolation); got != v.Accepted {
				t.Errorf("accepted %v, want %v", got, v.Accepted)
			}
		})
	}
}

// TestJobIsolationUnknownProfile checks that a profile from a newer version
// stays a present requirement that is refused.
func TestJobIsolationUnknownProfile(t *testing.T) {
	for _, profile := range []string{`"ISOLATION_PROFILE_FROM_THE_FUTURE"`, `99`, `"ISOLATION_PROFILE_UNSPECIFIED"`} {
		var req nexusv1.SubmitJobRequest
		if err := wire.Unmarshal([]byte(`{"isolation":{"profile":`+profile+`}}`), &req); err != nil {
			t.Fatalf("%s: %v", profile, err)
		}
		if req.Isolation == nil || isolationAccepted(req.Isolation) {
			t.Errorf("%s: isolation %v is accepted", profile, req.Isolation)
		}
	}
}

func TestJobIsolationEvidence(t *testing.T) {
	cleanup := map[nexusv1.IsolationCleanupStatus]bool{}
	for _, v := range loadIsolationVectors(t).Jobs {
		t.Run(v.ID, func(t *testing.T) {
			job := decodeStrict(t, "workfort.nexus.v1.Job", v.Body).(*nexusv1.Job)
			checkBinary(t, job)
			seen := map[string]bool{}
			for i, e := range job.IsolationEvidence {
				cleanup[e.CleanupStatus] = true
				key := fmt.Sprint(e.JobId, "/", e.Attempt, "/", e.Step, "/", e.SandboxGeneration)
				if seen[key] || e.JobId != job.Id || e.Attempt < 1 || e.Attempt > job.Attempt || e.Step == "" || e.SandboxGeneration == "" {
					t.Errorf("record %d: bound to %s", i, key)
				}
				seen[key] = true
				passed := e.VerificationResult == nexusv1.IsolationVerificationResult_ISOLATION_VERIFICATION_RESULT_PASSED
				if passed != provesIsolation(job.Spec.Isolation, e) {
					t.Errorf("record %d: %s doesn't follow from %v", i, e.VerificationResult, e)
				}
				if !passed {
					continue
				}
				// Without any one observation, nothing is proven.
				for _, name := range []string{"actual_runtime", "actual_vmm", "kvm_vm_active", "kvm_vcpu_active", "kernel_identity", "guest_interfaces", "guest_routes", "effective_exports", "channel_mode"} {
					less := proto.Clone(e).(*nexusv1.IsolationEvidence)
					f := less.ProtoReflect().Descriptor().Fields().ByName(protoreflect.Name(name))
					less.ProtoReflect().Clear(f)
					if provesIsolation(job.Spec.Isolation, less) {
						t.Errorf("record %d passes without %s", i, name)
					}
				}
			}
		})
	}
	for n, name := range nexusv1.IsolationCleanupStatus_name {
		if !cleanup[nexusv1.IsolationCleanupStatus(n)] {
			t.Errorf("no vector has %s", name)
		}
	}
}

// TestObservedStringListPresence checks that "not observed" and "observed, empty"
// stay apart in JSON and in the binary format.
func TestObservedStringListPresence(t *testing.T) {
	for body, observed := range map[string]bool{
		`{}`:                             false,
		`{"guest_routes":null}`:          false,
		`{"guest_routes":{}}`:            true,
		`{"guest_routes":{"values":[]}}`: true,
	} {
		var e nexusv1.IsolationEvidence
		if err := wire.Unmarshal([]byte(body), &e); err != nil {
			t.Fatalf("%s: %v", body, err)
		}
		checkBinary(t, &e)
		if (e.GuestRoutes != nil) != observed || len(e.GuestRoutes.GetValues()) != 0 {
			t.Errorf("%s: guest_routes is %v", body, e.GuestRoutes)
		}
	}
	unset, no := &nexusv1.IsolationEvidence{}, &nexusv1.IsolationEvidence{KvmVmActive: proto.Bool(false)}
	checkBinary(t, no)
	if proto.Equal(unset, no) {
		t.Error("KVM observed to be inactive is the same as not observed")
	}
}

var imageDigest = regexp.MustCompile(`^sha256:[0-9a-f]{64}$`)

// qualifiedImageDigest returns the digest that qualifies the output of a step if
// nothing else says which sandbox generation produced it, or "" if none does.
func qualifiedImageDigest(job *nexusv1.Job, step string) string {
	var current []*nexusv1.IsolationEvidence
	for _, e := range job.IsolationEvidence {
		if e.JobId == job.Id && e.Attempt == job.Attempt && e.Step == step {
			current = append(current, e)
		}
	}
	if len(current) != 1 || !imageDigest.MatchString(current[0].ResolvedImageDigest) {
		return ""
	}
	return current[0].ResolvedImageDigest
}

func TestJobIsolationImageDigest(t *testing.T) {
	f := (&nexusv1.IsolationEvidence{}).ProtoReflect().Descriptor().Fields().ByName("resolved_image_digest")
	if f == nil || f.Number() != 26 || f.Kind() != protoreflect.StringKind {
		t.Fatalf("resolved_image_digest is %v", f)
	}
	vectors := loadIsolationVectors(t)
	for _, v := range vectors.Jobs {
		job := decodeStrict(t, "workfort.nexus.v1.Job", v.Body).(*nexusv1.Job)
		if got := qualifiedImageDigest(job, "s1"); got != v.QualifiedImageDigest {
			t.Errorf("%s: digest %q qualifies, want %q", v.ID, got, v.QualifiedImageDigest)
		}
	}
	for _, v := range vectors.ImageDigests {
		if got := imageDigest.MatchString(v.Value); got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
	// Unknown is written as no key, and read the same with or without one.
	b, err := wire.Marshal(&nexusv1.IsolationEvidence{})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(b), "resolved_image_digest") {
		t.Errorf("an unknown digest is written: %s", b)
	}
	for _, body := range []string{`{}`, `{"resolved_image_digest":""}`, `{"resolved_image_digest":null}`} {
		var e nexusv1.IsolationEvidence
		if err := wire.Unmarshal([]byte(body), &e); err != nil || e.ResolvedImageDigest != "" {
			t.Errorf("%s: digest %q, error %v", body, e.ResolvedImageDigest, err)
		}
	}
}
