package wire_test

import (
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type batchReactionsVectors struct {
	Requests []struct {
		ID       string          `json:"id"`
		Body     json.RawMessage `json:"body"`
		Distinct []string        `json:"distinct"`
	} `json:"requests"`
	IDCounts []struct {
		ID     string `json:"id"`
		Count  int    `json:"count"`
		Same   bool   `json:"same"`
		Status int    `json:"status"`
	} `json:"id_counts"`
	InvalidRequests []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_requests"`
	Responses []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"responses"`
	Reads []struct {
		ID         string          `json:"id"`
		MessageIDs []string        `json:"message_ids"`
		Messages   map[string]bool `json:"messages"`
		Answered   []string        `json:"answered"`
	} `json:"reads"`
}

func loadBatchReactionsVectors(t *testing.T) batchReactionsVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_batch_list_reactions.json")
	if err != nil {
		t.Fatal(err)
	}
	var v batchReactionsVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"requests": len(v.Requests), "id_counts": len(v.IDCounts), "invalid_requests": len(v.InvalidRequests),
		"responses": len(v.Responses), "reads": len(v.Reads),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// distinctMessageIDs applies the rules of BatchListReactionsRequest and returns
// each ID once, sorted.
func distinctMessageIDs(req *sharkfinv1.BatchListReactionsRequest) ([]string, error) {
	ids := slices.Clone(req.GetMessageIds())
	if len(ids) > 100 {
		return nil, fmt.Errorf("%d message IDs", len(ids))
	}
	slices.Sort(ids)
	out := []string{}
	for _, id := range slices.Compact(ids) {
		if id <= 0 {
			return nil, fmt.Errorf("message ID %d", id)
		}
		out = append(out, fmt.Sprint(id))
	}
	return out, nil
}

func checkBinaryRoundTrip(t *testing.T, m proto.Message) {
	t.Helper()
	bin, err := proto.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	back := m.ProtoReflect().New().Interface()
	if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(m, back) {
		t.Errorf("read back as %v (%v)", back, err)
	}
}

func TestBatchListReactionsRequests(t *testing.T) {
	v := loadBatchReactionsVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.sharkfin.v1.BatchListReactionsRequest", c.Body).(*sharkfinv1.BatchListReactionsRequest)
			checkBinaryRoundTrip(t, req)
			if ids, err := distinctMessageIDs(req); err != nil || !slices.Equal(ids, c.Distinct) {
				t.Errorf("asks for %v (%v), want %v", ids, err, c.Distinct)
			}
		})
	}
	for _, c := range v.IDCounts {
		t.Run(c.ID, func(t *testing.T) {
			req := &sharkfinv1.BatchListReactionsRequest{}
			for i := range c.Count {
				id := int64(1)
				if !c.Same {
					id += int64(i)
				}
				req.MessageIds = append(req.MessageIds, id)
			}
			status := 200
			if _, err := distinctMessageIDs(req); err != nil {
				status = 400
			}
			if status != c.Status {
				t.Errorf("status %d, want %d", status, c.Status)
			}
		})
	}
	for _, c := range v.InvalidRequests {
		t.Run("invalid "+c.ID, func(t *testing.T) {
			req := &sharkfinv1.BatchListReactionsRequest{}
			if err := protojson.Unmarshal(c.Body, req); err != nil {
				return
			}
			if ids, err := distinctMessageIDs(req); err == nil {
				t.Errorf("accepted as %v", ids)
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.BatchListReactionsRequest{}, "message_ids")
}

func TestBatchListReactionsResponses(t *testing.T) {
	for _, c := range loadBatchReactionsVectors(t).Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.sharkfin.v1.BatchListReactionsResponse", c.Body).(*sharkfinv1.BatchListReactionsResponse)
			checkBinaryRoundTrip(t, res)
			for _, m := range res.GetMessages() {
				if m.GetMessageId() == 0 || m.GetSeq() == 0 || m.GetChannel() == "" || m.GetChannelUuid() == "" {
					t.Errorf("message %d has no complete target", m.GetMessageId())
				}
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.BatchListReactionsResponse{}, "messages")
}

func TestBatchListReactionsReads(t *testing.T) {
	for _, c := range loadBatchReactionsVectors(t).Reads {
		answered := []string{}
		for _, id := range c.MessageIDs {
			if c.Messages[id] && !slices.Contains(answered, id) {
				answered = append(answered, id)
			}
		}
		if !slices.Equal(answered, c.Answered) {
			t.Errorf("%s: answered %v, want %v", c.ID, answered, c.Answered)
		}
	}
}
