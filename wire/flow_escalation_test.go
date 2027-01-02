package wire_test

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
	"time"
	"unicode"
	"unicode/utf8"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
)

type escalationStep struct {
	ID        string
	Kind      string
	At        time.Time
	Caller    string
	EpisodeID string `json:"episode_id"`
	ItemID    string `json:"item_id"`
	Request   json.RawMessage
	Status    int
	Code      string
	Response  json.RawMessage
	Episode   json.RawMessage
}

type escalationBody struct {
	ID   string
	Body json.RawMessage
}

type escalationVectors struct {
	Enums           map[string]map[string]int32
	MaxChars        map[string]int `json:"max_chars"`
	MaxKeyBytes     int            `json:"max_key_bytes"`
	Commands        []escalationBody
	Steps           []escalationStep
	Lists           []escalationBody
	InvalidReceipts []escalationBody `json:"invalid_receipts"`
	Texts           []struct {
		ID     string
		Field  string
		Text   string
		Repeat int
		Valid  bool
	}
}

func loadEscalationVectors(t *testing.T) escalationVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_escalation_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v escalationVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Enums) != 3 || len(v.Commands) == 0 || len(v.Steps) == 0 || len(v.Lists) == 0 ||
		len(v.InvalidReceipts) == 0 || len(v.Texts) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func (v escalationVectors) textAllowed(field, s string) bool {
	if strings.ContainsFunc(s, unicode.IsControl) {
		return false
	}
	switch field {
	case "idempotency_key":
		return s != "" && len(s) <= v.MaxKeyBytes
	case "summary":
		return s != "" && utf8.RuneCountInString(s) <= v.MaxChars[field]
	default:
		return utf8.RuneCountInString(s) <= v.MaxChars[field]
	}
}

func (v escalationVectors) receiptValid(r *flowv1.RecordEscalationReceiptRequest) bool {
	return r.EpisodeGeneration >= 1 && r.OccurredAt.IsValid() &&
		r.Outcome != flowv1.EscalationReceiptOutcome_ESCALATION_RECEIPT_OUTCOME_UNSPECIFIED &&
		v.textAllowed("idempotency_key", r.IdempotencyKey) &&
		v.textAllowed("responder_label", r.ResponderLabel) && v.textAllowed("detail", r.Detail)
}

// The numbers and names are part of the contract.
func TestEscalationEnums(t *testing.T) {
	v := loadEscalationVectors(t)
	for _, e := range []protoreflect.EnumDescriptor{
		flowv1.EscalationEpisodeState(0).Descriptor(),
		flowv1.EscalationCommandKind(0).Descriptor(),
		flowv1.EscalationReceiptOutcome(0).Descriptor(),
	} {
		want := v.Enums[string(e.Name())]
		if e.Values().Len() != len(want) {
			t.Errorf("%s has %d values, want %d", e.Name(), e.Values().Len(), len(want))
		}
		for name, number := range want {
			if got := e.Values().ByName(protoreflect.Name(name)); got == nil || int32(got.Number()) != number {
				t.Errorf("%s: %v, want number %d", name, got, number)
			}
		}
	}
}

func TestEscalationCommands(t *testing.T) {
	v := loadEscalationVectors(t)
	seen := map[flowv1.EscalationCommandKind]bool{}
	for _, c := range v.Commands {
		m := decodeStrict(t, "workfort.flow.v1.EscalationAdapterCommand", c.Body).(*flowv1.EscalationAdapterCommand)
		checkBinary(t, m)
		if m.EpisodeId == "" || m.EpisodeGeneration == 0 || !m.IssuedAt.IsValid() || !v.textAllowed("summary", m.Summary) {
			t.Errorf("%s: incomplete: %v", c.ID, m)
		}
		seen[m.Command] = true
	}
	if len(seen) != 3 || seen[flowv1.EscalationCommandKind_ESCALATION_COMMAND_KIND_UNSPECIFIED] {
		t.Errorf("commands cover %v", seen)
	}
}

// The steps run through the rules in the comments of escalation.proto.
func TestEscalationLifecycle(t *testing.T) {
	const (
		active       = flowv1.EscalationEpisodeState_ESCALATION_EPISODE_STATE_ACTIVE
		acknowledged = flowv1.EscalationEpisodeState_ESCALATION_EPISODE_STATE_ACKNOWLEDGED
		cancelled    = flowv1.EscalationEpisodeState_ESCALATION_EPISODE_STATE_CANCELLED
	)
	stateOf := map[flowv1.EscalationReceiptOutcome]flowv1.EscalationEpisodeState{
		flowv1.EscalationReceiptOutcome_ESCALATION_RECEIPT_OUTCOME_ACKNOWLEDGED: acknowledged,
		flowv1.EscalationReceiptOutcome_ESCALATION_RECEIPT_OUTCOME_EXHAUSTED:    flowv1.EscalationEpisodeState_ESCALATION_EPISODE_STATE_EXHAUSTED,
		flowv1.EscalationReceiptOutcome_ESCALATION_RECEIPT_OUTCOME_RATE_LIMITED: flowv1.EscalationEpisodeState_ESCALATION_EPISODE_STATE_RATE_LIMITED,
		flowv1.EscalationReceiptOutcome_ESCALATION_RECEIPT_OUTCOME_CANCELLED:    cancelled,
	}
	type receiptKey struct {
		generation uint64
		key        string
	}
	v := loadEscalationVectors(t)
	receipts := map[receiptKey]*flowv1.RecordEscalationReceiptRequest{}
	var ep *flowv1.EscalationEpisode

	closeAs := func(state flowv1.EscalationEpisodeState, at *timestamppb.Timestamp) {
		ep.State, ep.UpdatedAt, ep.ClosedAt = state, at, at
	}
	receipt := func(s escalationStep, r *flowv1.RecordEscalationReceiptRequest) (int, string, bool) {
		at := receiptKey{r.EpisodeGeneration, r.IdempotencyKey}
		first, used := receipts[at]
		switch {
		case !v.receiptValid(r):
			return 400, "", false
		case s.EpisodeID != ep.Id:
			return 404, "", false
		case s.Caller != ep.AdapterService:
			return 403, "", false
		case r.EpisodeGeneration != ep.EpisodeGeneration:
			return 409, "stale_generation", false
		case used && !proto.Equal(first, r):
			return 409, "idempotency_conflict", false
		case used:
			return 200, "", true
		}
		receipts[at] = r
		if ep.State == active {
			closeAs(stateOf[r.Outcome], timestamppb.New(s.At))
			if ep.State == acknowledged {
				ep.AcknowledgedBy = r.ResponderLabel
			}
		}
		ep.LastReceiptOutcome, ep.LastReceiptDetail, ep.UpdatedAt = r.Outcome, r.Detail, timestamppb.New(s.At)
		return 200, "", false
	}

	for _, s := range v.Steps {
		at := timestamppb.New(s.At)
		var want, got proto.Message
		status, code := 0, ""
		switch s.Kind {
		case "trigger":
			want = decodeStrict(t, "workfort.flow.v1.EscalationEpisode", s.Episode)
			if ep == nil {
				ep = proto.Clone(want).(*flowv1.EscalationEpisode)
				if ep.EpisodeGeneration != 1 || ep.State != active || !strings.HasPrefix(ep.Id, "esc_") {
					t.Fatalf("%s: starts as %v", s.ID, ep)
				}
				break
			}
			if ep.State == active {
				t.Fatalf("%s: reopens an active episode", s.ID)
			}
			ep.EpisodeGeneration++
			ep.State, ep.UpdatedAt, ep.ClosedAt = active, at, nil
			ep.AcknowledgedBy, ep.LastReceiptOutcome, ep.LastReceiptDetail = "", 0, ""
			got = ep
		case "cancel":
			want = decodeStrict(t, "workfort.flow.v1.EscalationEpisode", s.Episode)
			closeAs(cancelled, at)
			got = ep
		case "receipt":
			r := decodeStrict(t, "workfort.flow.v1.RecordEscalationReceiptRequest", s.Request).(*flowv1.RecordEscalationReceiptRequest)
			checkBinary(t, r)
			var duplicate bool
			status, code, duplicate = receipt(s, r)
			if s.Response != nil {
				want = decodeStrict(t, "workfort.flow.v1.RecordEscalationReceiptResponse", s.Response)
				got = &flowv1.RecordEscalationReceiptResponse{Episode: ep, Duplicate: duplicate}
			}
		case "acknowledge":
			r := decodeStrict(t, "workfort.flow.v1.AcknowledgeWorkItemEscalationRequest", s.Request).(*flowv1.AcknowledgeWorkItemEscalationRequest)
			checkBinary(t, r)
			switch {
			case !v.textAllowed("note", r.Note):
				status = 400
			case r.EpisodeId != ep.Id || s.ItemID != ep.WorkItemId:
				status = 404
			case ep.State == active:
				closeAs(acknowledged, at)
				ep.AcknowledgedBy = s.Caller
				status = 200
			case ep.State == acknowledged:
				status = 200
			default:
				status = 409
			}
			if s.Response != nil {
				want, got = decodeStrict(t, "workfort.flow.v1.EscalationEpisode", s.Response), ep
			}
		default:
			t.Fatalf("%s: unknown kind %q", s.ID, s.Kind)
		}
		if status != s.Status || code != s.Code || (status == 200) != (s.Response != nil) {
			t.Errorf("%s: %d %q, want %d %q", s.ID, status, code, s.Status, s.Code)
		}
		if got != nil {
			checkBinary(t, got)
			if !proto.Equal(got, want) {
				t.Errorf("%s:\n got %v\nwant %v", s.ID, got, want)
			}
		}
	}
}

func TestEscalationLists(t *testing.T) {
	for _, l := range loadEscalationVectors(t).Lists {
		checkBinary(t, decodeStrict(t, "workfort.flow.v1.ListWorkItemEscalationsResponse", l.Body))
	}
}

func TestEscalationInvalidReceipts(t *testing.T) {
	v := loadEscalationVectors(t)
	for _, r := range v.InvalidReceipts {
		if v.receiptValid(decodeStrict(t, "workfort.flow.v1.RecordEscalationReceiptRequest", r.Body).(*flowv1.RecordEscalationReceiptRequest)) {
			t.Errorf("%s: is valid", r.ID)
		}
	}
}

func TestEscalationTexts(t *testing.T) {
	v := loadEscalationVectors(t)
	for _, c := range v.Texts {
		if got := v.textAllowed(c.Field, strings.Repeat(c.Text, max(c.Repeat, 1))); got != c.Valid {
			t.Errorf("%s: allowed is %v, want %v", c.ID, got, c.Valid)
		}
	}
}

// What an adapter may send is closed: nothing in it names a work item, a
// service or a target.
func TestEscalationReceiptFields(t *testing.T) {
	want := []protoreflect.Name{"episode_generation", "idempotency_key", "outcome", "responder_label", "detail", "occurred_at"}
	fields := (&flowv1.RecordEscalationReceiptRequest{}).ProtoReflect().Descriptor().Fields()
	if fields.Len() != len(want) {
		t.Fatalf("%d fields, want %v", fields.Len(), want)
	}
	for i, name := range want {
		if f := fields.ByName(name); f == nil || int(f.Number()) != i+1 {
			t.Errorf("%s is %v, want number %d", name, f, i+1)
		}
	}
}
