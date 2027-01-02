package wire_test

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
	"unicode"

	"google.golang.org/protobuf/proto"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
)

type createItemVectors struct {
	MaxKeyBytes int `json:"max_key_bytes"`
	Calls       []struct {
		ID         string
		Caller     string
		InstanceID string `json:"instance_id"`
		Body       json.RawMessage
		Status     int
		Item       string
	}
	Keys []struct {
		ID     string
		Text   string
		Repeat int
		Valid  bool
	}
}

func loadCreateItemVectors(t *testing.T) createItemVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_create_item_idempotency_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v createItemVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if v.MaxKeyBytes == 0 || len(v.Calls) == 0 || len(v.Keys) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// The calls run through the rule of CreateWorkItemRequest.idempotency_key.
func TestCreateWorkItemIdempotency(t *testing.T) {
	type scope struct{ caller, instance, key string }
	type created struct {
		request *flowv1.CreateWorkItemRequest
		item    string
	}
	byKey, items := map[scope]created{}, map[string]bool{}
	for _, c := range loadCreateItemVectors(t).Calls {
		r := decodeStrict(t, "workfort.flow.v1.CreateWorkItemRequest", c.Body).(*flowv1.CreateWorkItemRequest)
		checkBinary(t, r)
		at := scope{c.Caller, c.InstanceID, r.IdempotencyKey}
		first, used := byKey[at]
		switch {
		case used && !proto.Equal(first.request, r):
			if c.Status != 409 || c.Item != "" {
				t.Errorf("%s: %d %q, want 409 without an item", c.ID, c.Status, c.Item)
			}
		case used:
			if c.Status != 200 || c.Item != first.item {
				t.Errorf("%s: %d %q, want 200 %q", c.ID, c.Status, c.Item, first.item)
			}
		default:
			if c.Status != 200 || c.Item == "" || items[c.Item] {
				t.Errorf("%s: %d %q, want 200 and a new item", c.ID, c.Status, c.Item)
			}
			items[c.Item] = true
			if r.IdempotencyKey != "" {
				byKey[at] = created{r, c.Item}
			}
		}
	}
}

func TestCreateWorkItemIdempotencyKeys(t *testing.T) {
	v := loadCreateItemVectors(t)
	for _, k := range v.Keys {
		key := strings.Repeat(k.Text, max(k.Repeat, 1))
		if valid := len(key) <= v.MaxKeyBytes && !strings.ContainsFunc(key, unicode.IsControl); valid != k.Valid {
			t.Errorf("%s: valid is %v, want %v", k.ID, valid, k.Valid)
		}
		checkBinary(t, &flowv1.CreateWorkItemRequest{Title: "Add a type", IdempotencyKey: key})
	}
}

// The number is part of the contract, and an item without a key has none on the wire.
func TestCreateWorkItemIdempotencyField(t *testing.T) {
	f := (&flowv1.CreateWorkItemRequest{}).ProtoReflect().Descriptor().Fields().ByName("idempotency_key")
	if f == nil || f.Number() != 13 {
		t.Fatalf("field is %v, want number 13", f)
	}
	decodeStrict(t, "workfort.flow.v1.CreateWorkItemRequest", json.RawMessage(`{"title":"Add a type"}`))
}
