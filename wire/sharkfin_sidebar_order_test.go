package wire_test

import (
	"cmp"
	"encoding/json"
	"maps"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

type sidebarChannel struct {
	Type        string   `json:"type"`
	Name        string   `json:"name"`
	DisplayName string   `json:"display_name"`
	Parent      string   `json:"parent"`
	Public      bool     `json:"public"`
	Members     []string `json:"members"`
	Denied      []string `json:"denied"`
	Archived    bool     `json:"archived"`
}

type sidebarPut struct {
	Parent string          `json:"parent"`
	Body   json.RawMessage `json:"body"`
}

type sidebarVectors struct {
	CacheControl string `json:"cache_control"`
	Responses    []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"responses"`
	Requests []struct {
		ID               string          `json:"id"`
		Body             json.RawMessage `json:"body"`
		ExpectedRevision int64           `json:"expected_revision,string"`
		Children         []string        `json:"children"`
	} `json:"requests"`
	InvalidRequests []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_requests"`
	State          json.RawMessage `json:"state"`
	RefusedParents struct {
		Status  int    `json:"status"`
		Caller  string `json:"caller"`
		Parents []struct {
			Why    string `json:"why"`
			Parent string `json:"parent"`
		} `json:"parents"`
	} `json:"refused_parents"`
	RefusedChildren struct {
		Status   int    `json:"status"`
		Caller   string `json:"caller"`
		Parent   string `json:"parent"`
		Children []struct {
			Why   string `json:"why"`
			Child string `json:"child"`
		} `json:"children"`
	} `json:"refused_children"`
	Scenarios []struct {
		ID    string `json:"id"`
		Steps []struct {
			Change  map[string]map[string]json.RawMessage `json:"change"`
			Caller  string                                `json:"caller"`
			Put     *sidebarPut                           `json:"put"`
			Status  int                                   `json:"status"`
			Order   json.RawMessage                       `json:"order"`
			Parents json.RawMessage                       `json:"parents"`
		} `json:"steps"`
	} `json:"scenarios"`
}

func loadSidebarVectors(t *testing.T) sidebarVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_sidebar_order.json")
	if err != nil {
		t.Fatal(err)
	}
	var v sidebarVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Responses) == 0 || len(v.Requests) == 0 || len(v.InvalidRequests) == 0 ||
		len(v.RefusedParents.Parents) == 0 || len(v.RefusedChildren.Children) == 0 || len(v.Scenarios) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

type savedOrder struct {
	children []string
	revision int64
}

// sidebarServer is a small model of the rules in sidebar_order_api.proto.
type sidebarServer struct {
	channels map[string]sidebarChannel
	saved    map[[2]string]savedOrder // by caller and parent
}

func (v *sidebarVectors) server(t *testing.T) *sidebarServer {
	t.Helper()
	s := &sidebarServer{saved: map[[2]string]savedOrder{}}
	if err := json.Unmarshal(v.State, &s.channels); err != nil {
		t.Fatal(err)
	}
	return s
}

func (s *sidebarServer) visible(caller, id string) bool {
	ch, ok := s.channels[id]
	return ok && ch.Type == "channel" && !ch.Archived && !slices.Contains(ch.Denied, caller) &&
		(ch.Public || slices.Contains(ch.Members, caller))
}

// children returns the visible children of a visible parent, alphabetically.
func (s *sidebarServer) children(caller, parent string) []string {
	var ids []string
	for id, ch := range s.channels {
		if ch.Parent == parent && s.visible(caller, id) {
			ids = append(ids, id)
		}
	}
	slices.SortFunc(ids, func(a, b string) int {
		x, y := s.channels[a], s.channels[b]
		// Names are ASCII, and so are the labels of sub-channels.
		return cmp.Or(
			strings.Compare(strings.ToLower(cmp.Or(x.DisplayName, x.Name)), strings.ToLower(cmp.Or(y.DisplayName, y.Name))),
			strings.Compare(x.Name, y.Name),
			strings.Compare(a, b),
		)
	})
	return ids
}

func (s *sidebarServer) order(caller, parent string) *sharkfinv1.SidebarOrder {
	saved := s.saved[[2]string{caller, parent}]
	children := s.children(caller, parent)
	var ids []string
	for _, id := range saved.children {
		if slices.Contains(children, id) {
			ids = append(ids, id)
		}
	}
	sorted := len(ids)
	for _, id := range children {
		if !slices.Contains(ids, id) {
			ids = append(ids, id)
		}
	}
	return &sharkfinv1.SidebarOrder{
		ParentChannelUuid: parent, ChildChannelUuids: ids, SortedCount: int32(sorted), Revision: saved.revision,
	}
}

func (s *sidebarServer) get(caller string) *sharkfinv1.GetSidebarOrderResponse {
	res := &sharkfinv1.GetSidebarOrderResponse{}
	for _, id := range slices.Sorted(maps.Keys(s.channels)) {
		if s.visible(caller, id) && len(s.children(caller, id)) > 0 {
			res.Parents = append(res.Parents, s.order(caller, id))
		}
	}
	return res
}

func readSidebarRequest(body []byte) (*sharkfinv1.SetSidebarOrderRequest, string) {
	req := &sharkfinv1.SetSidebarOrderRequest{}
	if err := protojson.Unmarshal(body, req); err != nil {
		return nil, "invalid body"
	}
	if req.ExpectedRevision == nil || req.GetExpectedRevision() < 0 {
		return nil, "expected_revision is required"
	}
	seen := map[string]bool{}
	for _, id := range req.GetChildChannelUuids() {
		if seen[id] {
			return nil, "a child is listed twice"
		}
		seen[id] = true
	}
	return req, ""
}

// put returns the status with the new order or the text of the refusal.
func (s *sidebarServer) put(caller string, p sidebarPut) (int, *sharkfinv1.SidebarOrder, string) {
	req, text := readSidebarRequest(p.Body)
	if req == nil {
		return 400, nil, text
	}
	if !s.visible(caller, p.Parent) {
		return 404, nil, "channel not found"
	}
	key := [2]string{caller, p.Parent}
	revision := s.saved[key].revision
	if req.GetExpectedRevision() != revision {
		return 409, nil, "the order has changed"
	}
	children := s.children(caller, p.Parent)
	for _, id := range req.GetChildChannelUuids() {
		if !slices.Contains(children, id) {
			return 400, nil, "a listed channel is not a sub-channel of this channel"
		}
	}
	s.saved[key] = savedOrder{req.GetChildChannelUuids(), revision + 1}
	return 200, s.order(caller, p.Parent), ""
}

// checkWire compares the JSON of m with a vector.
func checkWire(t *testing.T, m proto.Message, want json.RawMessage) {
	t.Helper()
	raw, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	var g, w any
	if json.Unmarshal(raw, &g) != nil || json.Unmarshal(want, &w) != nil || !reflect.DeepEqual(g, w) {
		t.Errorf("got  %s\nwant %s", raw, want)
	}
}

func TestSidebarOrderMessages(t *testing.T) {
	v := loadSidebarVectors(t)
	if v.CacheControl != "private, no-store" {
		t.Errorf("Cache-Control %q", v.CacheControl)
	}
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.sharkfin.v1.GetSidebarOrderResponse", c.Body).(*sharkfinv1.GetSidebarOrderResponse)
			for _, o := range res.GetParents() {
				if o.GetParentChannelUuid() == "" || int(o.GetSortedCount()) > len(o.GetChildChannelUuids()) {
					t.Errorf("bad order %v", o)
				}
			}
			bin, err := proto.Marshal(res)
			if err != nil {
				t.Fatal(err)
			}
			back := &sharkfinv1.GetSidebarOrderResponse{}
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(res, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			decodeStrict(t, "workfort.sharkfin.v1.SetSidebarOrderRequest", c.Body)
			req, text := readSidebarRequest(c.Body)
			if req == nil {
				t.Fatal(text)
			}
			if req.GetExpectedRevision() != c.ExpectedRevision || !slices.Equal(req.GetChildChannelUuids(), c.Children) {
				t.Errorf("read as %v", req)
			}
		})
	}
	for _, c := range v.InvalidRequests {
		if req, _ := readSidebarRequest(c.Body); req != nil {
			t.Errorf("%s: accepted as %v", c.ID, req)
		}
	}
	// Nothing may name another user, or say that a channel was left out.
	checkFieldNames(t, &sharkfinv1.GetSidebarOrderResponse{}, "parents")
	checkFieldNames(t, &sharkfinv1.SidebarOrder{}, "parent_channel_uuid", "child_channel_uuids", "sorted_count", "revision")
	checkFieldNames(t, &sharkfinv1.SetSidebarOrderRequest{}, "expected_revision", "child_channel_uuids")
}

// TestSidebarOrderRefusalsTellNothing checks that all refusals of a group are
// the same, so that none tells whether a channel exists.
func TestSidebarOrderRefusalsTellNothing(t *testing.T) {
	v := loadSidebarVectors(t)
	check := func(caller, parent string, children []string, status int, texts map[string]bool, why string) {
		t.Helper()
		s := v.server(t)
		before := s.get(caller)
		zero := int64(0)
		body, err := wire.Marshal(&sharkfinv1.SetSidebarOrderRequest{ExpectedRevision: &zero, ChildChannelUuids: children})
		if err != nil {
			t.Fatal(err)
		}
		got, _, text := s.put(caller, sidebarPut{parent, body})
		if got != status {
			t.Errorf("%s: status %d, want %d", why, got, status)
		}
		if !proto.Equal(before, s.get(caller)) {
			t.Errorf("%s: the refused request changed the order", why)
		}
		texts[text] = true
	}
	texts := map[string]bool{}
	for _, c := range v.RefusedParents.Parents {
		check(v.RefusedParents.Caller, c.Parent, nil, v.RefusedParents.Status, texts, c.Why)
	}
	if len(texts) != 1 {
		t.Errorf("parents are refused with different texts: %v", texts)
	}
	texts = map[string]bool{}
	for _, c := range v.RefusedChildren.Children {
		check(v.RefusedChildren.Caller, v.RefusedChildren.Parent, []string{c.Child}, v.RefusedChildren.Status, texts, c.Why)
	}
	if len(texts) != 1 {
		t.Errorf("children are refused with different texts: %v", texts)
	}
}

func TestSidebarOrderScenarios(t *testing.T) {
	v := loadSidebarVectors(t)
	for _, c := range v.Scenarios {
		t.Run(c.ID, func(t *testing.T) {
			s := v.server(t)
			for i, step := range c.Steps {
				patchEntries(t, s.channels, step.Change)
				if step.Put == nil {
					want, err := json.Marshal(map[string]json.RawMessage{"parents": step.Parents})
					if err != nil {
						t.Fatal(err)
					}
					checkWire(t, s.get(step.Caller), want)
					continue
				}
				status, order, text := s.put(step.Caller, *step.Put)
				if status != step.Status {
					t.Fatalf("step %d: status %d (%s), want %d", i+1, status, text, step.Status)
				}
				if status == 200 {
					checkWire(t, order, step.Order)
				}
			}
		})
	}
}
