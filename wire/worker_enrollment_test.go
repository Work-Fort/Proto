package wire_test

import (
	"encoding/json"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

func TestWorkerEnrollmentVectors(t *testing.T) {
	seen, types := map[string]bool{}, map[protoreflect.FullName]bool{}
	statuses := map[hivev1.WorkerAttemptEnrollmentStatus]bool{}
	for _, v := range loadContractVectors(t, "worker_enrollment.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			s := enrollmentState{
				leases: map[string]*flowv1.WorkerAttemptLease{},
				leaves: map[string]string{},
				closed: map[string]bool{},
				begun:  map[string]*hivev1.BeginWorkerAttemptEnrollmentRequest{},
				last:   map[string]*hivev1.WorkerAttemptEnrollment{},
			}
			for i, step := range v.Steps {
				if step.Kind == "event" {
					if step.Description == "" {
						t.Errorf("step %d: an event needs a description", i)
					}
					continue
				}
				if step.Kind != "call" || step.Caller == "" || step.Route == "" || step.Expect == nil || step.Expect.HTTPStatus == 0 {
					t.Fatalf("step %d: a call needs caller, route and expect.http_status", i)
				}
				var req, resp proto.Message
				if step.RequestType != "" {
					req = decodeStrict(t, step.RequestType, step.Request)
					markTypes(req.ProtoReflect(), types)
				}
				if step.Expect.ResponseType != "" {
					resp = decodeStrict(t, step.Expect.ResponseType, step.Expect.Response)
					markTypes(resp.ProtoReflect(), types)
				}
				s.check(t, i, step.Expect.HTTPStatus, req, resp)
				if e, is := resp.(interface {
					GetEnrollment() *hivev1.WorkerAttemptEnrollment
				}); is {
					statuses[e.GetEnrollment().GetStatus()] = true
				}
			}
		})
	}
	// Its only field is in the path.
	types[(&flowv1.GetWorkerAttemptLeaseRequest{}).ProtoReflect().Descriptor().FullName()] = true
	for _, f := range []protoreflect.FileDescriptor{
		hivev1.File_workfort_hive_v1_worker_enrollment_proto,
		flowv1.File_workfort_flow_v1_worker_lease_proto,
	} {
		for i := range f.Messages().Len() {
			if name := f.Messages().Get(i).FullName(); !types[name] {
				t.Errorf("no vector has a %s", name)
			}
		}
	}
	for n, name := range hivev1.WorkerAttemptEnrollmentStatus_name {
		if s := hivev1.WorkerAttemptEnrollmentStatus(n); n != 0 && !statuses[s] {
			t.Errorf("no vector has the status %s", name)
		}
	}
}

// enrollmentState is what the steps of a vector have shown so far.
type enrollmentState struct {
	leases map[string]*flowv1.WorkerAttemptLease                  // by attempt
	leaves map[string]string                                      // fingerprint by enrollment
	closed map[string]bool                                        // enrollments that were retired
	begun  map[string]*hivev1.BeginWorkerAttemptEnrollmentRequest // admitted, by key
	last   map[string]*hivev1.WorkerAttemptEnrollment             // latest answer by enrollment
}

var (
	leafSha256 = regexp.MustCompile(`^[0-9a-f]{64}$`)
	serialHex  = regexp.MustCompile(`^[0-9a-f]+$`)
)

// check checks a call against the rules in the comments of both files.
func (s *enrollmentState) check(t *testing.T, i, status int, req, resp proto.Message) {
	t.Helper()
	if e, is := resp.(*commonv1.ProvisioningError); is {
		if want := provisioningStatus[e.Code]; status != want {
			t.Errorf("step %d: %s has the status %d, want %d", i, e.Code, status, want)
		}
	}
	switch r := req.(type) {
	case *hivev1.BeginWorkerAttemptEnrollmentRequest:
		if (r.LeaseGeneration == 0) != (status == 400) {
			t.Errorf("step %d: generation %d answers %d", i, r.LeaseGeneration, status)
		}
		if status != 200 {
			break
		}
		// An exact replay only reads, so it needs no lease.
		if first := s.begun[r.IdempotencyKey]; first != nil {
			if !proto.Equal(first, r) {
				t.Errorf("step %d: the key %s is used for another request", i, r.IdempotencyKey)
			}
			break
		}
		s.begun[r.IdempotencyKey] = r
		answer := resp.(*hivev1.BeginWorkerAttemptEnrollmentResponse).Enrollment
		if answer.Status != hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_PENDING {
			break // A replay of a request from before the vector.
		}
		if l := s.leases[r.AttemptId]; l != nil && !leaseAllows(l, r) {
			t.Errorf("step %d: admitted against the lease %v", i, l)
		}
		for id, e := range s.last {
			if e.AttemptId == r.AttemptId && e.LeaseGeneration == r.LeaseGeneration {
				t.Errorf("step %d: generation %d already had %s", i, r.LeaseGeneration, id)
			}
		}
	case *hivev1.SignAgentEnrollmentCSRRequest:
		if status != 200 {
			break
		}
		if s.closed[r.EnrollmentId] {
			t.Errorf("step %d: signed after %s was retired", i, r.EnrollmentId)
		}
		if e := s.last[r.EnrollmentId]; e != nil && s.leases[e.AttemptId] != nil && !s.leases[e.AttemptId].Active {
			t.Errorf("step %d: signed for %s without an active lease", i, r.EnrollmentId)
		}
	case *hivev1.RenewAgentCertificateRequest:
		if status != 403 {
			t.Errorf("step %d: a renewal answers %d", i, status)
		}
	case *hivev1.RetireWorkerAttemptEnrollmentRequest:
		if status == 200 {
			s.closed[r.EnrollmentId] = true
		}
	}
	switch r := resp.(type) {
	case *flowv1.WorkerAttemptLease:
		if r.LeaseGeneration == 0 {
			t.Errorf("step %d: a lease without a generation", i)
		}
		s.leases[r.AttemptId] = r
	case *hivev1.SignAgentEnrollmentCSRResponse:
		if r.Certificate != nil {
			s.leaf(t, i, r.EnrollmentId, r.Certificate.CertSha256)
		}
	case interface {
		GetEnrollment() *hivev1.WorkerAttemptEnrollment
	}:
		s.enrollment(t, i, r.GetEnrollment())
	}
}

// leaseAllows is the comparison that Hive makes before it admits or signs.
func leaseAllows(l *flowv1.WorkerAttemptLease, r *hivev1.BeginWorkerAttemptEnrollmentRequest) bool {
	now := time.Date(2026, 12, 28, 18, 0, 0, 0, time.UTC)
	return l.Active && l.LeaseExpiresAt != nil && l.LeaseExpiresAt.AsTime().After(now) &&
		l.LeaseGeneration != 0 && l.LeaseGeneration == r.LeaseGeneration &&
		l.AttemptId == r.AttemptId && l.AgentId == r.AgentId &&
		l.NodeId == r.NodeId && l.DriveId == r.SecretsDriveId
}

func (s *enrollmentState) enrollment(t *testing.T, i int, e *hivev1.WorkerAttemptEnrollment) {
	t.Helper()
	for name, set := range map[string]bool{
		"enrollment_id": e.EnrollmentId != "", "agent_id": e.AgentId != "", "attempt_id": e.AttemptId != "",
		"lease_generation": e.LeaseGeneration != 0, "node_id": e.NodeId != "", "drive_id": e.DriveId != "",
		"common_name": e.CommonName != "", "dns_name": e.DnsName != "", "revision": e.Revision != 0,
	} {
		if !set {
			t.Errorf("step %d: the enrollment has no %s", i, name)
		}
	}
	if e.CommonName != e.DnsName {
		t.Errorf("step %d: the common name %q isn't the DNS name %q", i, e.CommonName, e.DnsName)
	}
	s.progress(t, i, e)
	issued := e.CertSha256 != ""
	if (e.CertSerial != "") != issued || (e.CertNotAfter != nil) != issued {
		t.Errorf("step %d: only a part of the certificate fields is set", i)
	}
	switch e.Status {
	case hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_ENROLLED:
		if !issued {
			t.Errorf("step %d: ENROLLED without a certificate", i)
		}
	case hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_PENDING,
		hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_UNKNOWN_OUTCOME,
		hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_FAILED:
		if issued {
			t.Errorf("step %d: %s with a certificate", i, e.Status)
		}
	}
	if !issued {
		return
	}
	if !serialHex.MatchString(e.CertSerial) {
		t.Errorf("step %d: serial %q", i, e.CertSerial)
	}
	s.leaf(t, i, e.EnrollmentId, e.CertSha256)
	if l := s.leases[e.AttemptId]; l != nil && e.CertNotAfter.AsTime().After(l.LeaseExpiresAt.AsTime()) {
		t.Errorf("step %d: the certificate outlives the lease", i)
	}
}

// progress checks an answer against the one before it: a retirement is never
// undone, and what may have been signed is never reported as failed.
func (s *enrollmentState) progress(t *testing.T, i int, e *hivev1.WorkerAttemptEnrollment) {
	t.Helper()
	const (
		unknown  = hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_UNKNOWN_OUTCOME
		failed   = hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_FAILED
		retiring = hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_RETIREMENT_PENDING
		retired  = hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_RETIRED
	)
	if e.Status == retiring || e.Status == retired {
		s.closed[e.EnrollmentId] = true
	} else if s.closed[e.EnrollmentId] {
		t.Errorf("step %d: %s after it was retired", i, e.Status)
	}
	if last := s.last[e.EnrollmentId]; last != nil {
		if e.Revision < last.Revision || (e.Status != last.Status && e.Revision == last.Revision) {
			t.Errorf("step %d: %s has the revision %d after %s with %d", i, e.Status, e.Revision, last.Status, last.Revision)
		}
		if e.Status == failed && (last.Status == unknown || last.CertSha256 != "") {
			t.Errorf("step %d: FAILED after %s", i, last.Status)
		}
		if last.Status == retired && e.Status != retired {
			t.Errorf("step %d: %s after RETIRED", i, e.Status)
		}
	}
	s.last[e.EnrollmentId] = e
}

// leaf checks that an enrollment keeps its one certificate and shares it with no
// other.
func (s *enrollmentState) leaf(t *testing.T, i int, enrollment, sha string) {
	t.Helper()
	if !leafSha256.MatchString(sha) {
		t.Errorf("step %d: fingerprint %q", i, sha)
	}
	for id, other := range s.leaves {
		if (id == enrollment) != (other == sha) {
			t.Errorf("step %d: %s has the fingerprint %s, %s has %s", i, enrollment, sha, id, other)
		}
	}
	s.leaves[enrollment] = sha
}

// A caller can't choose an expiry, a name or a key usage.
func TestWorkerEnrollmentRequestFields(t *testing.T) {
	want := "idempotency_key agent_id attempt_id lease_generation node_id secrets_drive_id"
	if got := strings.Join(fieldNames(&hivev1.BeginWorkerAttemptEnrollmentRequest{}), " "); got != want {
		t.Errorf("the request has the fields %q, want %q", got, want)
	}
}

// Nothing that these files define holds a secret or a certificate.
func TestWorkerEnrollmentHasNoSecrets(t *testing.T) {
	msgs := hivev1.File_workfort_hive_v1_worker_enrollment_proto.Messages()
	for i := range msgs.Len() {
		for _, name := range descFieldNames(msgs.Get(i)) {
			if slices.ContainsFunc([]string{"token", "pem", "private", "secret_"}, func(s string) bool { return strings.Contains(name, s) }) {
				t.Errorf("%s has %s", msgs.Get(i).FullName(), name)
			}
		}
	}
}

func TestWorkerLeaseGenerationWire(t *testing.T) {
	for _, raw := range []string{`"-1"`, `-1`, `1.5`, `"x"`, `"18446744073709551616"`} {
		body := json.RawMessage(`{"lease_generation":` + raw + `}`)
		if err := wire.Unmarshal(body, &hivev1.BeginWorkerAttemptEnrollmentRequest{}); err == nil {
			t.Errorf("a request with the generation %s is read", raw)
		}
		if err := wire.Unmarshal(body, &flowv1.WorkerAttemptLease{}); err == nil {
			t.Errorf("a lease with the generation %s is read", raw)
		}
	}
	// A number is read too, and written as a string.
	decodeReencode(t, `{"attempt_id":"att-a","lease_generation":7,"active":false}`, &flowv1.WorkerAttemptLease{},
		`{"attempt_id":"att-a","lease_generation":"7"}`)
}

func descFieldNames(d protoreflect.MessageDescriptor) (names []string) {
	for i := range d.Fields().Len() {
		names = append(names, string(d.Fields().Get(i).Name()))
	}
	return names
}

func workerEnrollmentSamples() map[string]proto.Message {
	enrollment := func(st hivev1.WorkerAttemptEnrollmentStatus, revision int64) *hivev1.WorkerAttemptEnrollment {
		return &hivev1.WorkerAttemptEnrollment{
			EnrollmentId:    "wen-1",
			Status:          st,
			AgentId:         "example-dev",
			AttemptId:       "att-1",
			LeaseGeneration: 1,
			NodeId:          "node-1",
			DriveId:         "drv-1",
			CommonName:      "example-dev.agents.example.com",
			DnsName:         "example-dev.agents.example.com",
			CertSha256:      strings.Repeat("0a1b2c3d", 8),
			CertSerial:      "5f3a9c",
			CertNotAfter:    timestamppb.New(firedAt.Add(time.Hour)),
			Revision:        revision,
		}
	}
	return map[string]proto.Message{
		"hive/v1/begin_worker_attempt_enrollment_request.json": &hivev1.BeginWorkerAttemptEnrollmentRequest{
			IdempotencyKey:  "begin-att-1-1",
			AgentId:         "example-dev",
			AttemptId:       "att-1",
			LeaseGeneration: 1,
			NodeId:          "node-1",
			SecretsDriveId:  "drv-1",
		},
		"hive/v1/get_worker_attempt_enrollment_response.json": &hivev1.GetWorkerAttemptEnrollmentResponse{
			Enrollment: enrollment(hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_ENROLLED, 2),
		},
		"hive/v1/retire_worker_attempt_enrollment_request.json": &hivev1.RetireWorkerAttemptEnrollmentRequest{
			IdempotencyKey: "retire-att-1",
			EnrollmentId:   "wen-1",
			AttemptId:      "att-1",
		},
		"hive/v1/retire_worker_attempt_enrollment_response.json": &hivev1.RetireWorkerAttemptEnrollmentResponse{
			Enrollment: enrollment(hivev1.WorkerAttemptEnrollmentStatus_WORKER_ATTEMPT_ENROLLMENT_STATUS_RETIREMENT_PENDING, 3),
		},
		"hive/v1/worker_pool_eligibility.json": &hivev1.WorkerPoolEligibility{
			AgentId:            "example-dev",
			WorkerPoolEligible: true,
		},
		"flow/v1/worker_attempt_lease.json": &flowv1.WorkerAttemptLease{
			AttemptId:       "att-1",
			AgentId:         "example-dev",
			LeaseGeneration: 1,
			NodeId:          "node-1",
			DriveId:         "drv-1",
			Active:          true,
			LeaseExpiresAt:  timestamppb.New(firedAt.Add(time.Hour)),
		},
		"flow/v1/worker_attempt_lease_inactive.json": &flowv1.WorkerAttemptLease{
			AttemptId:       "att-1",
			AgentId:         "example-dev",
			LeaseGeneration: 1,
			NodeId:          "node-1",
			DriveId:         "drv-1",
		},
	}
}
