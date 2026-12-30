package wire_test

import (
	"bytes"
	"encoding/json"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
)

const maxEnvelopeBytes = 4 << 20

type boundStep struct {
	ID         string
	Submission *verificationSubmission
	Link       *struct {
		RunID      string `json:"run_id"`
		AttemptID  string `json:"attempt_id"`
		EvidenceID string `json:"evidence_id"`
	}
	Object        json.RawMessage
	ReportText    string `json:"report_text"`
	ReportAttempt string `json:"report_attempt"`
	Repeat        *struct {
		Count         int
		After, Report string
		BoundEvidence json.RawMessage `json:"bound_evidence"`
	}
	ReportSize  int `json:"report_size"`
	MinBodySize int `json:"min_body_size"`
	BodySize    int `json:"body_size"`
	Request     map[string]any
	Status      int
	Code        string
}

type boundVectors struct {
	Limits      struct{ Report, Envelope int }
	ReportTexts map[string]string `json:"report_texts"`
	Submissions []verificationSubmission
	Steps       []boundStep
}

func loadBoundVectors(t *testing.T) boundVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_verification_bound_evidence_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v boundVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Steps) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// byEvidenceID is the request with its bound evidence in the order of the IDs, which is
// how retries are compared.
func byEvidenceID(q *armoryv1.IngestVerificationRequest) *armoryv1.IngestVerificationRequest {
	q = proto.CloneOf(q)
	slices.SortStableFunc(q.BoundEvidence, func(a, b *armoryv1.BoundVerificationEvidence) int {
		return strings.Compare(a.GetEvidenceId(), b.GetEvidenceId())
	})
	return q
}

// inReport is the only entry that binds the evidence.
func inReport(e *scopev1.VerificationEvidence) *armoryv1.BoundVerificationEvidence {
	o := e.GetObject()
	return &armoryv1.BoundVerificationEvidence{
		EvidenceId: e.GetId(), Store: o.GetStore(), Key: o.GetKey(), Digest: o.GetDigest(),
		SizeBytes: o.GetSizeBytes(), MediaType: o.GetMediaType(),
	}
}

// bindsAll says whether there is exactly one entry for each piece of evidence, and
// nothing else.
func bindsAll(bound []*armoryv1.BoundVerificationEvidence, evidence []*scopev1.VerificationEvidence) bool {
	byID := map[string]*armoryv1.BoundVerificationEvidence{}
	for _, b := range bound {
		byID[b.GetEvidenceId()] = b
	}
	return len(byID) == len(bound) && len(bound) == len(evidence) &&
		!slices.ContainsFunc(evidence, func(e *scopev1.VerificationEvidence) bool {
			return !proto.Equal(byID[e.GetId()], inReport(e))
		})
}

// receive is the answer to an HTTP body.
func (a *verificationIngest) receive(t *testing.T, body []byte) (int, string) {
	t.Helper()
	if len(body) > maxEnvelopeBytes {
		return 413, "too_large"
	}
	q := &armoryv1.IngestVerificationRequest{}
	if err := protojson.Unmarshal(body, q); err != nil {
		t.Fatal(err)
	}
	checkBinary(t, q)
	status, code, _ := a.post(q)
	return status, code
}

// link is the object that a link to the evidence is signed for, for somebody who may
// read the record.
func (a *verificationIngest) link(runID, attemptID, evidenceID string) (int, string, *scopev1.VerificationStorageObject) {
	q := a.requests[[2]string{runID, attemptID}]
	evidence := parseReport(q.GetReport()).GetEvidence()
	i := slices.IndexFunc(evidence, func(e *scopev1.VerificationEvidence) bool { return e.GetId() == evidenceID })
	if q == nil || i < 0 {
		return 404, "not_found", nil
	}
	if !slices.ContainsFunc(q.GetBoundEvidence(), func(b *armoryv1.BoundVerificationEvidence) bool {
		return proto.Equal(b, inReport(evidence[i]))
	}) {
		return 409, "evidence_unavailable", nil
	}
	return 200, "", evidence[i].GetObject()
}

func padded(t *testing.T, b []byte, size int) []byte {
	t.Helper()
	if size == 0 {
		return b
	}
	if len(b) > size {
		t.Fatalf("%d bytes, more than %d", len(b), size)
	}
	return append(b, bytes.Repeat([]byte(" "), size-len(b))...)
}

// body is the HTTP body of a step.
func (v boundVectors) body(t *testing.T, s boundStep) []byte {
	t.Helper()
	attempt := s.ReportAttempt
	if attempt == "" {
		attempt = s.Request["attempt_id"].(string)
	}
	text := strings.ReplaceAll(v.ReportTexts[s.ReportText], "{attempt_id}", attempt)
	if text == "" {
		t.Fatalf("%s: no report %q", s.ID, s.ReportText)
	}
	if r := s.Repeat; r != nil {
		if strings.Count(text, r.After) != 1 {
			t.Fatalf("%s: bad repeat", s.ID)
		}
		var items strings.Builder
		bound := s.Request["bound_evidence"].([]any)
		for n := range r.Count {
			items.WriteString(strings.ReplaceAll(r.Report, "{n}", strconv.Itoa(n)))
			bound = append(bound, json.RawMessage(strings.ReplaceAll(string(r.BoundEvidence), "{n}", strconv.Itoa(n))))
		}
		text = strings.Replace(text, r.After, r.After+items.String(), 1)
		s.Request["bound_evidence"] = bound
	}
	s.Request["report"] = padded(t, []byte(text), s.ReportSize) // base64 in JSON
	body, err := json.Marshal(s.Request)
	if err != nil {
		t.Fatal(err)
	}
	if len(body) < s.MinBodySize {
		t.Fatalf("%s: the body has only %d bytes", s.ID, len(body))
	}
	return padded(t, body, s.BodySize)
}

func TestArmoryBoundEvidence(t *testing.T) {
	vectors := loadBoundVectors(t)
	if vectors.Limits.Report != maxReportBytes || vectors.Limits.Envelope != maxEnvelopeBytes {
		t.Errorf("limits %+v", vectors.Limits)
	}
	armory := verificationIngest{
		suites:      loadTrustedSuites(t, loadVerificationVectors(t)),
		submissions: map[string]verificationSubmission{},
		requests:    map[[2]string]*armoryv1.IngestVerificationRequest{},
		records:     map[[2]string]*armoryv1.VerificationRecord{},
	}
	for _, s := range vectors.Submissions {
		armory.submissions[s.ID] = s
	}
	created := 0
	for _, s := range vectors.Steps {
		if s.Submission != nil {
			armory.submissions[s.Submission.ID] = *s.Submission
			continue
		}
		var status int
		var code string
		var object *scopev1.VerificationStorageObject
		if s.Link != nil {
			status, code, object = armory.link(s.Link.RunID, s.Link.AttemptID, s.Link.EvidenceID)
		} else {
			status, code = armory.receive(t, vectors.body(t, s))
		}
		if status != s.Status || code != s.Code || (object != nil) != (s.Object != nil) {
			t.Errorf("%s: %d %q, want %d %q", s.ID, status, code, s.Status, s.Code)
			continue
		}
		if object != nil {
			sameMessage(t, s.ID, object, s.Object)
		}
		if status == 201 {
			created++
		}
	}
	if created == 0 || len(armory.records) != created {
		t.Errorf("%d records, want %d", len(armory.records), created)
	}
}

func TestArmoryBoundEvidenceRoundTrip(t *testing.T) {
	vectors := loadBoundVectors(t)
	i := slices.IndexFunc(vectors.Steps, func(s boundStep) bool { return s.ID == "bound" })
	checkBinary(t, decodeStrict(t, "workfort.armory.v1.IngestVerificationRequest", vectors.body(t, vectors.Steps[i])))
}
