package wire_test

import (
	"encoding/json"
	"os"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type serviceCardVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Card *string         `json:"card"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Fields map[string]map[string]protoreflect.FieldNumber `json:"fields"`
}

func loadServiceCardVectors(t *testing.T) serviceCardVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_service_card.json")
	if err != nil {
		t.Fatal(err)
	}
	var v serviceCardVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Fields) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

func TestServiceCardMessages(t *testing.T) {
	covered := map[string]bool{}
	for _, c := range loadServiceCardVectors(t).Messages {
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
			carrier, ok := back.(interface {
				GetBody() string
				GetServiceCard() *sharkfinv1.ServiceCard
			})
			if !ok {
				t.Fatalf("%s has no body and service_card", c.Type)
			}
			if carrier.GetBody() == "" {
				t.Error("the message has no plain-text body")
			}
			card := carrier.GetServiceCard()
			if c.Card == nil {
				covered["absent"] = true
				if card != nil {
					t.Errorf("service_card is %v, want none", card)
				}
				return
			}
			covered[*c.Card] = true
			if card == nil || card.GetLayout() != *c.Card {
				t.Errorf("service_card is %v, want layout %q", card, *c.Card)
			}
		})
	}
	for _, want := range []string{"full", "comment", "slim", "absent"} {
		if !covered[want] {
			t.Errorf("no case for %s", want)
		}
	}
}

func TestServiceCardFields(t *testing.T) {
	for name, fields := range loadServiceCardVectors(t).Fields {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(sharkfinPackage + name))
		if err != nil {
			t.Fatal(err)
		}
		got := mt.Descriptor().Fields()
		for field, number := range fields {
			fd := got.ByName(protoreflect.Name(field))
			if fd == nil || fd.Number() != number {
				t.Errorf("%s.%s is %v, want number %d", name, field, fd, number)
			}
		}
		if strings.HasPrefix(name, "ServiceCard") && got.Len() != len(fields) {
			t.Errorf("%s has %d fields, the vectors list %d", name, got.Len(), len(fields))
		}
	}
}
