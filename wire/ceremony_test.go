package wire_test

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/durationpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

const (
	cerPending    = flowv1.CeremonyState_CEREMONY_STATE_PENDING
	cerInProgress = flowv1.CeremonyState_CEREMONY_STATE_IN_PROGRESS
	cerReady      = flowv1.CeremonyState_CEREMONY_STATE_READY
	cerFailed     = flowv1.CeremonyState_CEREMONY_STATE_FAILED
	cerExpired    = flowv1.CeremonyState_CEREMONY_STATE_EXPIRED
	cerCancelled  = flowv1.CeremonyState_CEREMONY_STATE_CANCELLED
	cerUnknown    = flowv1.CeremonyState_CEREMONY_STATE_UNKNOWN_OUTCOME

	errNone         = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_UNSPECIFIED
	errPRF          = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_PRF_UNSUPPORTED
	errCancelled    = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_CANCELLED
	errWrongKey     = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_WRONG_KEY
	errExpired      = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_EXPIRED
	errBinding      = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_BINDING_MISMATCH
	errOrigin       = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_ORIGIN_MISMATCH
	errReplay       = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_REPLAY_REJECTED
	errUnready      = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_RECIPIENT_UNREADY
	errClaim        = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_CLAIM_CONFLICT
	errStale        = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_STALE_REGISTRATION
	errService      = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_UNAUTHORIZED_SERVICE
	errOperator     = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_UNAUTHORIZED_OPERATOR
	errDelivery     = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_DELIVERY_FAILED
	errUnknownState = flowv1.CeremonyErrorCode_CEREMONY_ERROR_CODE_UNKNOWN_OUTCOME
)

type subjectDigestExample struct {
	ID        string          `json:"id"`
	Binding   json.RawMessage `json:"binding"`
	Canonical string          `json:"canonical"`
	Digest    string          `json:"digest"`
}

// ceremonyCanonical writes the canonical form that ceremony.proto documents.
func ceremonyCanonical(b *flowv1.CeremonyBinding) []byte {
	var out bytes.Buffer
	field := func(v string) { fmt.Fprintf(&out, "%d:%s\n", len(v), v) }
	field("workfort.flow.ceremony-binding.v1")
	field(b.GetFortId())
	field(b.GetRequestId())
	field(b.GetCeremonyOriginId())
	field(strconv.FormatInt(b.GetCeremonyRegistrationRevision(), 10))
	field(b.GetDeliveryServiceId())
	field(b.GetTargetNodeId())
	field(b.GetRecipientId())
	field(b.GetRecipientKeyFingerprint())
	field(b.GetAction())
	field(b.GetSourceRevisionDigest())
	field(b.GetOperatorIssuer())
	field(b.GetOperatorSubject())
	field(strconv.FormatInt(b.GetExpiresAt().GetSeconds(), 10))
	field(b.GetLinkedWorkItemId())
	field(b.GetLinkedGateStepId())
	field(b.GetLinkedGateRevision())
	return out.Bytes()
}

func ceremonyDigest(b *flowv1.CeremonyBinding) string {
	sum := sha256.Sum256(ceremonyCanonical(b))
	return "v1:sha256:" + hex.EncodeToString(sum[:])
}

// ceremonySamples are Flow's /v1/ceremonies bodies and the ceremony frame.
func ceremonySamples() map[string]proto.Message {
	at := func(d time.Duration) *timestamppb.Timestamp { return timestamppb.New(firedAt.Add(d)) }
	binding := &flowv1.CeremonyBinding{
		FortId: "fort-1", RequestId: "cer_0a1b2c3d", CeremonyOriginId: "keys", CeremonyRegistrationRevision: 7,
		DeliveryServiceId: "service-delivery", TargetNodeId: "node-1", RecipientId: "rcp-1",
		RecipientKeyFingerprint: "sha256:" + sha256Hex("recipient key"), Action: "install-credentials",
		SourceRevisionDigest: "sha256:" + sha256Hex("source revision"),
		OperatorIssuer:       "https://id.example.com", OperatorSubject: "248289761001", ExpiresAt: at(10 * time.Minute),
		LinkedWorkItemId: "wi_1", LinkedGateStepId: "stp_unlock", LinkedGateRevision: "sha256:" + sha256Hex("gate subject"),
	}
	digest := ceremonyDigest(binding)
	requester := &commonv1.ActorRef{Id: "usr-2", Username: "person-2", Kind: "user", Subject: "248289761002", Issuer: proto.String("https://id.example.com")}
	handoff := &flowv1.CeremonyHandoff{TransactionId: "cer_0a1b2c3d", CeremonyOriginId: "keys", CeremonyRegistrationRevision: 7}
	pending := &flowv1.CeremonyRequest{Binding: binding, SubjectDigest: digest, State: cerPending, Requester: requester,
		Handoff: handoff, CreatedAt: at(0), UpdatedAt: at(0)}
	ready := &flowv1.CeremonyRequest{Binding: binding, SubjectDigest: digest, State: cerReady, Requester: requester,
		Claim: &flowv1.CeremonyClaim{ClaimId: "clm_4e5f", ClaimedAt: at(time.Minute)},
		Receipt: &flowv1.CeremonyReceipt{RequestId: "cer_0a1b2c3d", ClaimId: "clm_4e5f", SubjectDigest: digest, Outcome: cerReady,
			RecipientId: "rcp-1", InstalledRevision: binding.GetSourceRevisionDigest(), RecordedAt: at(2 * time.Minute)},
		CreatedAt: at(0), UpdatedAt: at(2 * time.Minute)}
	failed := &flowv1.CeremonyRequest{Binding: binding, SubjectDigest: digest, State: cerFailed, ErrorCode: errPRF, Requester: requester,
		Receipt: &flowv1.CeremonyReceipt{RequestId: "cer_0a1b2c3d", SubjectDigest: digest, Outcome: cerFailed, ErrorCode: errPRF,
			RecipientId: "rcp-1", RecordedAt: at(time.Minute)},
		CreatedAt: at(0), UpdatedAt: at(time.Minute)}
	return map[string]proto.Message{
		"flow/v1/ceremony_binding.json":         binding,
		"flow/v1/ceremony_handoff.json":         handoff,
		"flow/v1/ceremony_request_pending.json": pending,
		"flow/v1/ceremony_request_ready.json":   ready,
		"flow/v1/ceremony_request_failed.json":  failed,
		"flow/v1/create_ceremony_request.json": &flowv1.CreateCeremonyRequest{CeremonyOriginId: "keys", TargetNodeId: "node-1", RecipientId: "rcp-1",
			Action: "install-credentials", SourceRevisionDigest: binding.GetSourceRevisionDigest(),
			OperatorIssuer: "https://id.example.com", OperatorSubject: "248289761001", Ttl: durationpb.New(10 * time.Minute),
			LinkedWorkItemId: "wi_1", LinkedGateStepId: "stp_unlock", LinkedGateRevision: binding.GetLinkedGateRevision()},
		"flow/v1/list_ceremonies_response.json": &flowv1.ListCeremoniesResponse{Ceremonies: []*flowv1.CeremonyRequest{pending}, NextPageToken: "page-2"},
		"flow/v1/cancel_ceremony_request.json":  &flowv1.CancelCeremonyRequest{RequestId: "cer_0a1b2c3d"},
		"flow/v1/claim_ceremony_request.json": &flowv1.ClaimCeremonyRequest{RequestId: "cer_0a1b2c3d", ClaimId: "clm_4e5f", SubjectDigest: digest,
			OperatorIssuer: "https://id.example.com", OperatorSubject: "248289761001", CeremonyOriginId: "keys", CeremonyRegistrationRevision: 7,
			Origin: "https://keys.fort.example", RpId: "keys.fort.example"},
		"flow/v1/record_ceremony_receipt_request.json": &flowv1.RecordCeremonyReceiptRequest{RequestId: "cer_0a1b2c3d", IdempotencyKey: "rcp_6a7b",
			ClaimId: "clm_4e5f", SubjectDigest: digest, Outcome: cerReady, RecipientId: "rcp-1", InstalledRevision: binding.GetSourceRevisionDigest()},
		"flow/v1/ceremony_error.json":          &flowv1.CeremonyError{Code: errClaim},
		"flow/v1/ceremony_status_changed.json": &flowv1.CeremonyStatusChanged{Type: "ceremony_status", RequestId: "cer_0a1b2c3d", State: cerReady},
		"flow/v1/action_summary_ceremonies.json": &flowv1.ActionSummary{AssignedCount: proto.Int32(0), ApprovalCount: proto.Int32(0),
			TotalCount: proto.Int32(0), CeremonyCount: proto.Int32(1)},
	}
}

// TestCeremonyFields pins the names and numbers that the architecture review
// cleared (wi_c8d35b50), and with them that nothing else has a place: no secret,
// payload, URL of a client or free text.
func TestCeremonyFields(t *testing.T) {
	want := map[string]string{ // in order of field number, from 1
		"CeremonyBinding": "fort_id request_id ceremony_origin_id ceremony_registration_revision delivery_service_id target_node_id " +
			"recipient_id recipient_key_fingerprint action source_revision_digest operator_issuer operator_subject expires_at " +
			"linked_work_item_id linked_gate_step_id linked_gate_revision",
		"CeremonyHandoff": "transaction_id ceremony_origin_id ceremony_registration_revision",
		"CeremonyRequest": "binding subject_digest state error_code requester handoff claim receipt created_at updated_at",
		"CeremonyClaim":   "claim_id claimed_at",
		"CeremonyReceipt": "request_id claim_id subject_digest outcome error_code recipient_id installed_revision recorded_at",
		"CreateCeremonyRequest": "ceremony_origin_id target_node_id recipient_id action source_revision_digest operator_issuer operator_subject ttl " +
			"linked_work_item_id linked_gate_step_id linked_gate_revision",
		"ListCeremoniesResponse":       "ceremonies next_page_token",
		"CancelCeremonyRequest":        "request_id",
		"ClaimCeremonyRequest":         "request_id claim_id subject_digest operator_issuer operator_subject ceremony_origin_id ceremony_registration_revision origin rp_id",
		"RecordCeremonyReceiptRequest": "request_id idempotency_key claim_id subject_digest outcome error_code recipient_id installed_revision",
		"CeremonyError":                "code",
	}
	msgs := flowv1.File_workfort_flow_v1_ceremony_proto.Messages()
	if msgs.Len() != len(want) {
		t.Errorf("%d messages, want %d", msgs.Len(), len(want))
	}
	for i := range msgs.Len() {
		d := msgs.Get(i)
		var got []string
		for n := range d.Fields().Len() {
			f := d.Fields().ByNumber(protoreflect.FieldNumber(n + 1))
			if f == nil {
				t.Fatalf("%s has a gap at %d", d.Name(), n+1)
			}
			got = append(got, string(f.Name()))
		}
		if s := strings.Join(got, " "); s != want[string(d.Name())] {
			t.Errorf("%s:\n got %s\nwant %s", d.Name(), s, want[string(d.Name())])
		}
	}
	states := []string{"UNSPECIFIED", "PENDING", "IN_PROGRESS", "READY", "FAILED", "EXPIRED", "CANCELLED", "UNKNOWN_OUTCOME"}
	for i, name := range states {
		if got := flowv1.CeremonyState(i).String(); got != "CEREMONY_STATE_"+name {
			t.Errorf("state %d is %s, want %s", i, got, name)
		}
	}
	if n := cerPending.Descriptor().Values().Len(); n != len(states) {
		t.Errorf("%d states", n)
	}
	if n := errNone.Descriptor().Values().Len(); n != 15 {
		t.Errorf("%d error codes", n)
	}
	if raw, _ := wire.Marshal(&flowv1.ActionSummary{CeremonyCount: proto.Int32(0)}); string(raw) != `{"ceremony_count":0}` {
		t.Errorf("no ceremonies are written as %s", raw)
	}
}

// TestCeremonySubjectDigest checks the fixed examples, that every field counts
// and that values can't move from one field to the next.
func TestCeremonySubjectDigest(t *testing.T) {
	examples := loadContractFile(t, "ceremonies.json").SubjectDigests
	if len(examples) < 3 {
		t.Fatalf("only %d examples", len(examples))
	}
	for _, e := range examples {
		b := decodeStrict(t, "workfort.flow.v1.CeremonyBinding", e.Binding).(*flowv1.CeremonyBinding)
		if got := string(ceremonyCanonical(b)); got != e.Canonical {
			t.Errorf("%s:\n got %q\nwant %q", e.ID, got, e.Canonical)
		}
		if got := ceremonyDigest(b); got != e.Digest {
			t.Errorf("%s: got %s, want %s", e.ID, got, e.Digest)
		}
	}
	// Pinned here too, so that changing vector and code together is noticed.
	if want := "v1:sha256:8575c973cb889c0cac02480d75c52b8d0ab6889af0deecd18bc6ff5b9ef751e1"; examples[0].Digest != want {
		t.Errorf("the first example has %s, want %s", examples[0].Digest, want)
	}

	sample := ceremonySamples()["flow/v1/ceremony_binding.json"].(*flowv1.CeremonyBinding)
	path := "../samples/flow/v1/ceremony_binding_canonical.txt"
	if os.Getenv("UPDATE_SAMPLES") != "" {
		if err := os.WriteFile(path, ceremonyCanonical(sample), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if raw, err := os.ReadFile(path); err != nil || !bytes.Equal(raw, ceremonyCanonical(sample)) {
		t.Errorf("%s is out of date (%v)", path, err)
	}

	seen := map[string]protoreflect.Name{ceremonyDigest(sample): "none"}
	fields := sample.ProtoReflect().Descriptor().Fields()
	for i := range fields.Len() {
		f, m := fields.Get(i), proto.Clone(sample).(*flowv1.CeremonyBinding)
		switch f.Kind() {
		case protoreflect.StringKind:
			m.ProtoReflect().Set(f, protoreflect.ValueOfString(m.ProtoReflect().Get(f).String()+"x"))
		case protoreflect.Int64Kind:
			m.ProtoReflect().Set(f, protoreflect.ValueOfInt64(m.ProtoReflect().Get(f).Int()+1))
		default:
			m.ExpiresAt.Seconds++
		}
		if other, dup := seen[ceremonyDigest(m)]; dup {
			t.Errorf("changing %s gives the digest of changing %s", f.Name(), other)
		}
		seen[ceremonyDigest(m)] = f.Name()
	}
	moved := proto.Clone(sample).(*flowv1.CeremonyBinding)
	moved.TargetNodeId, moved.RecipientId = "node-1r", "cp-1"
	if ceremonyDigest(moved) == ceremonyDigest(sample) {
		t.Error("the digest doesn't separate fields")
	}
}

// ceremonyStatus is the HTTP status of each code that refuses a call.
var ceremonyStatus = map[flowv1.CeremonyErrorCode]int{
	errService: 403, errOperator: 403,
	errBinding: 409, errOrigin: 409, errStale: 409, errExpired: 409, errClaim: 409, errReplay: 409,
}

// ceremonyRun is what the steps of one vector have shown so far.
type ceremonyRun struct {
	now      map[string]*flowv1.CeremonyRequest
	receipts map[string]*flowv1.RecordCeremonyReceiptRequest
	event    bool // something happened since the last answer about a ceremony
}

// TestCeremonyVectors checks the vectors against the types and the rules that
// ceremony.proto documents. What the services do is for them to test.
func TestCeremonyVectors(t *testing.T) {
	seen := map[string]bool{}
	for _, v := range loadContractVectors(t, "ceremonies.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			run := &ceremonyRun{now: map[string]*flowv1.CeremonyRequest{}, receipts: map[string]*flowv1.RecordCeremonyReceiptRequest{}}
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
				if s.Kind == "event" {
					run.event = true
				}
				if s.Kind == "call" && strings.Contains(s.Route, " /v1/ceremonies") {
					run.check(t, i, s)
				}
			}
		})
	}
	for _, id := range []string{
		"ceremony-happy-path", "ceremony-direct-start", "ceremony-prf-unsupported", "ceremony-wrong-key",
		"ceremony-cancelled-at-the-key", "ceremony-ready-without-claim", "ceremony-cancel-wins", "ceremony-claim-wins",
		"ceremony-second-claim", "ceremony-claim-answer-lost", "ceremony-stale-discovery", "ceremony-origin-not-registered",
		"ceremony-stale-registration-at-claim", "ceremony-origin-recreated", "ceremony-recipient-key-changed",
		"ceremony-gate-changed", "ceremony-pylon-unreachable", "ceremony-origin-mismatch", "ceremony-wrong-service",
		"ceremony-wrong-operator", "ceremony-operator-required", "ceremony-operator-unknown", "ceremony-digest-mismatch",
		"ceremony-receipt-replay", "ceremony-replay-after-deadline", "ceremony-expired", "ceremony-ready-after-deadline",
		"ceremony-ready-binding-changed", "ceremony-recipient-unready", "ceremony-receipt-contradicts-itself",
		"ceremony-unknown-outcome", "ceremony-unknown-keys-refused", "ceremony-no-other-evidence", "ceremony-visibility",
		"ceremony-status-after-restart",
		// The review of what a request may ask for, and of lost claims.
		"ceremony-gate-other-action", "ceremony-gate-link-right", "ceremony-origin-not-allowed", "ceremony-direct-not-allowed",
		"ceremony-policy-changed-before-claim", "ceremony-policy-changed-before-ready",
		"ceremony-claim-answer-lost-registration-changed", "ceremony-claim-answer-lost-expired",
		"ceremony-recipient-checks-delivery",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
}

// check checks one call: its answer must follow from the request and from what
// earlier steps showed.
func (run *ceremonyRun) check(t *testing.T, i int, s contractStep) {
	t.Helper()
	method, path, _ := strings.Cut(s.Route, " ")
	path, _, _ = strings.Cut(path, "?")
	id, verb, _ := strings.Cut(strings.TrimPrefix(strings.TrimPrefix(path, "/v1/ceremonies"), "/"), "/")
	requestType := map[string]string{"": "CreateCeremonyRequest", "cancel": "CancelCeremonyRequest",
		"claim": "ClaimCeremonyRequest", "receipt": "RecordCeremonyReceiptRequest"}[verb]
	if method == "POST" && requestType == "" || method == "GET" && verb != "" {
		t.Fatalf("step %d: route %s", i, s.Route)
	}

	var answer *flowv1.CeremonyRequest
	code := errNone
	body := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response)
	switch r := body.(type) {
	case *flowv1.CeremonyRequest:
		answer = r
		checkCeremony(t, i, r)
		if id != "" && r.GetBinding().GetRequestId() != id {
			t.Errorf("step %d: answers with %s", i, r.GetBinding().GetRequestId())
		}
	case *flowv1.ListCeremoniesResponse:
		for _, c := range r.GetCeremonies() {
			checkCeremony(t, i, c)
		}
	case *flowv1.CeremonyError:
		code = r.GetCode()
		if want := ceremonyStatus[code]; want != s.Expect.HTTPStatus {
			t.Errorf("step %d: %s has status %d, want %d", i, code, s.Expect.HTTPStatus, want)
		}
	case *commonv1.Problem:
		if !slices.Contains([]int{400, 401, 403, 404, 503}, s.Expect.HTTPStatus) || int(r.GetStatus()) != s.Expect.HTTPStatus {
			t.Errorf("step %d: a Problem with status %d", i, s.Expect.HTTPStatus)
		}
	default:
		t.Fatalf("step %d: answers with a %s", i, s.Expect.ResponseType)
	}

	before := run.now[id]
	if method == "POST" && s.RequestType == "" {
		// A key that the type doesn't have.
		m := map[string]proto.Message{"": &flowv1.CreateCeremonyRequest{}, "claim": &flowv1.ClaimCeremonyRequest{},
			"receipt": &flowv1.RecordCeremonyReceiptRequest{}}[verb]
		if s.Expect.HTTPStatus != 400 || m == nil || protojson.Unmarshal(s.Request, m) == nil {
			t.Errorf("step %d: a body without a type must have an unknown key and get 400", i)
		}
		// Neither the key nor its value comes back, so the answer is generic.
		if !proto.Equal(body, &commonv1.Problem{Title: "Bad Request", Status: 400}) {
			t.Errorf("step %d: an unknown key gets %v", i, body)
		}
		return
	}
	if method == "POST" && s.RequestType != "workfort.flow.v1."+requestType {
		t.Fatalf("step %d: %s takes a %s", i, s.Route, requestType)
	}
	if method == "POST" && verb != "" && before == nil {
		t.Fatalf("step %d: no earlier step created %s", i, id)
	}

	// refused: the code follows from the request alone, if want is set. Otherwise
	// an event or the registration has to explain it.
	refused := func(want flowv1.CeremonyErrorCode, or ...flowv1.CeremonyErrorCode) {
		t.Helper()
		if want != errNone && code != want {
			t.Errorf("step %d: got %s, want %s", i, code, want)
		}
		if want == errNone && code != errNone && !slices.Contains(or, code) {
			t.Errorf("step %d: nothing explains %s", i, code)
		}
	}
	state := before.GetState()
	b := before.GetBinding()
	var next []flowv1.CeremonyState
	if method == "POST" && s.Expect.HTTPStatus != 503 {
		switch r := decodeStrict(t, s.RequestType, s.Request).(type) {
		case *flowv1.CreateCeremonyRequest:
			if r.GetOperatorIssuer() == "" || r.GetOperatorSubject() == "" {
				if s.Expect.HTTPStatus != 400 {
					t.Errorf("step %d: no full operator pair, but status %d", i, s.Expect.HTTPStatus)
				}
				return
			}
			if r.GetOperatorIssuer() == agentIssuer {
				refused(errOperator)
			}
			refused(errNone, errOperator, errStale, errBinding, errOrigin)
			if answer == nil {
				return
			}
			b = answer.GetBinding()
			if s.Expect.HTTPStatus != 201 || run.now[b.GetRequestId()] != nil || answer.GetState() != cerPending {
				t.Errorf("step %d: not a new pending ceremony", i)
			}
			rb := b.ProtoReflect()
			r.ProtoReflect().Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
				if f.Name() != "ttl" && !rb.Get(rb.Descriptor().Fields().ByName(f.Name())).Equal(v) {
					t.Errorf("step %d: %s isn't bound as asked", i, f.Name())
				}
				return true
			})
			run.now[b.GetRequestId()] = answer
			return
		case *flowv1.CancelCeremonyRequest:
			next = []flowv1.CeremonyState{cerCancelled}
			if state != cerPending {
				refused(errClaim)
			} else {
				refused(errNone)
			}
		case *flowv1.ClaimCeremonyRequest:
			next = []flowv1.CeremonyState{cerInProgress}
			if s.Caller != b.GetDeliveryServiceId() {
				refused(errService)
			} else if r.GetOperatorIssuer() != b.GetOperatorIssuer() || r.GetOperatorSubject() != b.GetOperatorSubject() {
				refused(errOperator)
			} else if r.GetRequestId() != id || r.GetSubjectDigest() != before.GetSubjectDigest() ||
				r.GetCeremonyOriginId() != b.GetCeremonyOriginId() || r.GetCeremonyRegistrationRevision() != b.GetCeremonyRegistrationRevision() {
				refused(errBinding)
			} else if state == cerExpired {
				refused(errExpired)
			} else if state != cerPending {
				refused(errClaim)
			} else if r.GetOrigin() != "https://keys.fort.example" || r.GetRpId() != "keys.fort.example" {
				refused(errOrigin)
			} else if run.event {
				refused(errNone, errStale, errBinding, errOrigin, errOperator, errExpired)
			} else {
				refused(errNone)
			}
			if answer != nil && answer.GetClaim().GetClaimId() != r.GetClaimId() {
				t.Errorf("step %d: another claim won", i)
			}
		case *flowv1.RecordCeremonyReceiptRequest:
			next = []flowv1.CeremonyState{r.GetOutcome()}
			if s.Expect.HTTPStatus == 400 {
				if ceremonyReceiptValid(r) {
					t.Errorf("step %d: a valid receipt gets 400", i)
				}
				return
			}
			if !ceremonyReceiptValid(r) {
				t.Errorf("step %d: an invalid receipt gets %d", i, s.Expect.HTTPStatus)
			}
			recorded := run.receipts[id]
			if s.Caller != b.GetDeliveryServiceId() {
				refused(errService)
			} else if recorded != nil && proto.Equal(recorded, r) {
				if !proto.Equal(before, answer) {
					t.Errorf("step %d: a replay got %v, want %v", i, body, before)
				}
				return
			} else if recorded != nil {
				refused(errReplay)
			} else if r.GetRequestId() != id || r.GetSubjectDigest() != before.GetSubjectDigest() || r.GetRecipientId() != b.GetRecipientId() ||
				r.GetOutcome() == cerReady && r.GetInstalledRevision() != b.GetSourceRevisionDigest() {
				refused(errBinding)
			} else if state == cerExpired {
				refused(errExpired)
			} else if state != cerPending && state != cerInProgress || r.GetClaimId() != before.GetClaim().GetClaimId() ||
				state == cerPending && r.GetOutcome() != cerFailed {
				refused(errClaim)
			} else if run.event {
				refused(errNone, errStale, errBinding, errOrigin, errOperator, errExpired)
			} else {
				refused(errNone)
			}
			if answer != nil {
				run.receipts[id] = r
				got := answer.GetReceipt()
				if got.GetClaimId() != r.GetClaimId() || got.GetOutcome() != r.GetOutcome() || got.GetErrorCode() != r.GetErrorCode() ||
					got.GetInstalledRevision() != r.GetInstalledRevision() || got.GetRecipientId() != r.GetRecipientId() {
					t.Errorf("step %d: recorded %v for %v", i, got, r)
				}
			}
		}
	}
	if answer == nil {
		return // what the event did shows in a later answer
	}
	if before != nil {
		if !proto.Equal(before.GetBinding(), answer.GetBinding()) || !proto.Equal(before.GetRequester(), answer.GetRequester()) {
			t.Errorf("step %d: the binding or requester changed", i)
		}
		if c := before.GetClaim(); c != nil && !proto.Equal(c, answer.GetClaim()) {
			t.Errorf("step %d: the claim changed", i)
		}
		if method == "GET" {
			// By itself, Flow only ends a request, and only after an event.
			if run.event && state == cerPending {
				next = []flowv1.CeremonyState{cerExpired, cerFailed}
			} else if run.event && state == cerInProgress {
				next = []flowv1.CeremonyState{cerUnknown}
			}
			if proto.Equal(before, answer) {
				next = []flowv1.CeremonyState{state}
			}
		}
		if !slices.Contains(next, answer.GetState()) {
			t.Errorf("step %d: %s goes to %s", i, state, answer.GetState())
		}
	}
	run.now[id], run.event = answer, false
}

// ceremonyReceiptValid is the table of RecordCeremonyReceiptRequest, without
// the state.
func ceremonyReceiptValid(r *flowv1.RecordCeremonyReceiptRequest) bool {
	code := r.GetErrorCode()
	if r.GetIdempotencyKey() == "" || (r.GetInstalledRevision() != "") != (r.GetOutcome() == cerReady) {
		return false
	}
	switch r.GetOutcome() {
	case cerReady:
		return code == errNone
	case cerFailed:
		if r.GetClaimId() == "" {
			return slices.Contains([]flowv1.CeremonyErrorCode{errPRF, errCancelled, errWrongKey, errBinding, errOrigin}, code)
		}
		return code == errUnready || code == errDelivery
	case cerUnknown:
		return code == errUnknownState
	}
	return false
}

// checkCeremony checks that the fields of one answer fit together.
func checkCeremony(t *testing.T, i int, c *flowv1.CeremonyRequest) {
	t.Helper()
	bad := func(format string, args ...any) {
		t.Helper()
		t.Errorf("step %d: "+format, append([]any{i}, args...)...)
	}
	b, state := c.GetBinding(), c.GetState()
	if got := ceremonyDigest(b); got != c.GetSubjectDigest() {
		bad("subject_digest is %s, want %s", c.GetSubjectDigest(), got)
	}
	fields, linked := b.ProtoReflect().Descriptor().Fields(), 0
	for n := range fields.Len() {
		has := b.ProtoReflect().Has(fields.Get(n))
		if strings.HasPrefix(string(fields.Get(n).Name()), "linked_") {
			if has {
				linked++
			}
		} else if !has {
			bad("the binding has no %s", fields.Get(n).Name())
		}
	}
	if linked != 0 && linked != 3 {
		bad("%d of 3 linked_ fields", linked)
	}
	if b.GetExpiresAt().GetNanos() != 0 {
		bad("expires_at isn't in whole seconds")
	}
	if h := c.GetHandoff(); (h != nil) != (state == cerPending) {
		bad("a handoff in %s", state)
	} else if h != nil && (h.GetTransactionId() != b.GetRequestId() || h.GetCeremonyOriginId() != b.GetCeremonyOriginId() ||
		h.GetCeremonyRegistrationRevision() != b.GetCeremonyRegistrationRevision()) {
		bad("the handoff isn't for the binding")
	}
	if (c.GetErrorCode() != errNone) != slices.Contains([]flowv1.CeremonyState{cerFailed, cerExpired, cerCancelled, cerUnknown}, state) {
		bad("%s with error_code %s", state, c.GetErrorCode())
	}
	if want, ok := map[flowv1.CeremonyState]flowv1.CeremonyErrorCode{cerExpired: errExpired, cerCancelled: errCancelled, cerUnknown: errUnknownState}[state]; ok && c.GetErrorCode() != want {
		bad("%s with error_code %s", state, c.GetErrorCode())
	}
	claimed := slices.Contains([]flowv1.CeremonyState{cerInProgress, cerReady, cerUnknown}, state)
	if c.GetClaim() == nil && claimed || c.GetClaim() != nil && !claimed && state != cerFailed {
		bad("%s, claim %v", state, c.GetClaim())
	}
	r := c.GetReceipt()
	if r == nil {
		if state == cerReady {
			bad("READY without a receipt")
		}
		return
	}
	if r.GetRequestId() != b.GetRequestId() || r.GetSubjectDigest() != c.GetSubjectDigest() || r.GetRecipientId() != b.GetRecipientId() ||
		r.GetClaimId() != c.GetClaim().GetClaimId() || r.GetOutcome() != state || r.GetErrorCode() != c.GetErrorCode() || r.GetRecordedAt() == nil {
		bad("the receipt %v isn't that of %v", r, c)
	}
	if state == cerReady && r.GetInstalledRevision() != b.GetSourceRevisionDigest() {
		bad("installed %s", r.GetInstalledRevision())
	}
}
