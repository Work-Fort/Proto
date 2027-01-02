package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type decisionCardVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	OutcomeUpdates []struct {
		ID      string          `json:"id"`
		Before  json.RawMessage `json:"before"`
		Request json.RawMessage `json:"request"`
		After   json.RawMessage `json:"after"`
	} `json:"outcome_updates"`
	Fields map[string]map[string]protoreflect.FieldNumber `json:"fields"`
}

func loadDecisionCardVectors(t *testing.T) decisionCardVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_decision_cards.json")
	if err != nil {
		t.Fatal(err)
	}
	var v decisionCardVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.OutcomeUpdates) == 0 || len(v.Fields) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

func TestDecisionCardMessages(t *testing.T) {
	v := loadDecisionCardVectors(t)
	covered := map[string]bool{}
	for _, c := range v.Messages {
		covered[c.Type] = true
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, sharkfinPackage+c.Type, c.Body)
			bin, err := proto.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			back := m.ProtoReflect().New().Interface()
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(m, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	for name, fields := range v.Fields {
		if !covered[name] {
			t.Errorf("%s has no case", name)
		}
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(sharkfinPackage + name))
		if err != nil {
			t.Fatal(err)
		}
		for field, number := range fields {
			fd := mt.Descriptor().Fields().ByName(protoreflect.Name(field))
			if fd == nil || fd.Number() != number {
				t.Errorf("%s.%s is %v, want number %d", name, field, fd, number)
			}
		}
	}
}

// TestDecisionCardNoteIsNotOtherText checks that a note and a free-text answer
// never turn into each other, in a request, a stored answer and the webhook.
func TestDecisionCardNoteIsNotOtherText(t *testing.T) {
	type answer interface {
		GetNote() string
		GetOtherText() string
		GetChoices() []string
	}
	notes, texts := map[string]bool{}, map[string]bool{}
	for _, c := range loadDecisionCardVectors(t).Messages {
		m, ok := decodeStrict(t, sharkfinPackage+c.Type, c.Body).(answer)
		if !ok {
			continue
		}
		if m.GetNote() != "" {
			notes[c.Type] = true
			if m.GetOtherText() != "" || len(m.GetChoices()) == 0 {
				t.Errorf("%s: a note needs a choice and no free text", c.ID)
			}
		}
		if m.GetOtherText() != "" {
			texts[c.Type] = true
		}
	}
	for _, name := range []string{"AnswerQuestionRequest", "QuestionAnswer", "A2UIResponded"} {
		if !notes[name] || !texts[name] {
			t.Errorf("%s needs a case with a note and one with free text", name)
		}
	}
}

// TestDecisionCardOutcomeUpdates checks that an update changes only the outcome
// of the recorded answer.
func TestDecisionCardOutcomeUpdates(t *testing.T) {
	for _, c := range loadDecisionCardVectors(t).OutcomeUpdates {
		t.Run(c.ID, func(t *testing.T) {
			got := decodeStrict(t, sharkfinPackage+"QuestionAnswer", c.Before).(*sharkfinv1.QuestionAnswer)
			req := decodeStrict(t, sharkfinPackage+"UpdatePromptOutcomeRequest", c.Request).(*sharkfinv1.UpdatePromptOutcomeRequest)
			want := decodeStrict(t, sharkfinPackage+"QuestionAnswer", c.After)
			if req.GetOutcome() == nil || (req.GetResponseId() != 0 && req.GetResponseId() != got.GetId()) {
				t.Fatalf("the request isn't for this answer: %v", req)
			}
			got.Outcome = req.GetOutcome()
			if !proto.Equal(got, want) {
				t.Errorf("got %v, want %v", got, want)
			}
		})
	}
}

// TestDecisionCardResolveNote checks that a note given in another system comes
// with a choice and isn't the summary.
func TestDecisionCardResolveNote(t *testing.T) {
	found := false
	for _, c := range loadDecisionCardVectors(t).Messages {
		if c.Type != "ResolveQuestionRequest" {
			continue
		}
		req := decodeStrict(t, sharkfinPackage+c.Type, c.Body).(*sharkfinv1.ResolveQuestionRequest)
		if req.GetNote() == "" {
			continue
		}
		found = true
		if len(req.GetChoices()) == 0 || req.GetWithdrawn() || req.GetSummary() == req.GetNote() {
			t.Errorf("%s: a note needs a choice and a field of its own", c.ID)
		}
	}
	if !found {
		t.Error("no ResolveQuestionRequest has a note")
	}
}

// TestDecisionCardOutcomeEvent checks that the event has the whole answer that
// an update leaves behind, so that a client can replace the one it shows.
func TestDecisionCardOutcomeEvent(t *testing.T) {
	v := loadDecisionCardVectors(t)
	want := decodeStrict(t, sharkfinPackage+"QuestionAnswer", v.OutcomeUpdates[0].After)
	found := false
	for _, c := range v.Messages {
		if c.Type != "PromptOutcomeUpdated" {
			continue
		}
		found = true
		ev := decodeStrict(t, sharkfinPackage+c.Type, c.Body).(*sharkfinv1.PromptOutcomeUpdated)
		if !proto.Equal(ev.GetResponse(), want) {
			t.Errorf("%s: got %v, want %v", c.ID, ev.GetResponse(), want)
		}
	}
	if !found {
		t.Error("no PromptOutcomeUpdated case")
	}
}
