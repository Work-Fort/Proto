package wire_test

import (
	"cmp"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"net/url"
	"os"
	"reflect"
	"slices"
	"strconv"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type decisionIdentity struct {
	Username string `json:"username"`
	Type     string `json:"type"`
}

type decisionChannel struct {
	Type     string   `json:"type"`
	Public   bool     `json:"public"`
	Members  []string `json:"members"`
	Denied   []string `json:"denied"`
	ReadOnly []string `json:"read_only"`
	Archived bool     `json:"archived"`
}

type decisionCard struct {
	Channel   string   `json:"channel"`
	SentAt    string   `json:"sent_at"`
	Sender    string   `json:"sender"`
	Kind      string   `json:"kind"`
	For       []string `json:"for"`
	Targets   []string `json:"targets"`
	Responses []string `json:"responses"`
	Unticked  int      `json:"unticked"`
}

type decisionState struct {
	Identities map[string]decisionIdentity `json:"identities"`
	Channels   map[string]decisionChannel  `json:"channels"`
	Cards      map[string]decisionCard     `json:"cards"`
}

// decisionPatch sets the given keys of the entry with each ID, or adds it.
type decisionPatch map[string]map[string]map[string]json.RawMessage

type decisionVectors struct {
	Requests []struct {
		ID    string          `json:"id"`
		Query string          `json:"query"`
		Body  json.RawMessage `json:"body"`
		Limit int32           `json:"limit"`
		Scope string          `json:"scope"`
		Order string          `json:"order"`
	} `json:"requests"`
	InvalidRequests []struct {
		ID    string `json:"id"`
		Query string `json:"query"`
	} `json:"invalid_requests"`
	Cursors []struct {
		ID       string `json:"id"`
		IssuedTo *struct {
			Caller string `json:"caller"`
			Scope  string `json:"scope"`
			Order  string `json:"order"`
			Legacy bool   `json:"legacy"`
		} `json:"issued_to"`
		Cursor string `json:"cursor"`
		Caller string `json:"caller"`
		Scope  string `json:"scope"`
		Order  string `json:"order"`
		Status int    `json:"status"`
	} `json:"cursors"`
	Responses []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"responses"`
	State json.RawMessage `json:"state"`
	Lists []struct {
		ID        string `json:"id"`
		Caller    string `json:"caller"`
		Scope     string `json:"scope"`
		Order     string `json:"order"`
		Limit     int32  `json:"limit"`
		OpenCount int    `json:"open_count"`
		Pages     []struct {
			IDs          []string      `json:"ids"`
			ChangeBefore decisionPatch `json:"change_before"`
			Limit        int32         `json:"limit"`
			OpenCount    *int          `json:"open_count"`
		} `json:"pages"`
	} `json:"lists"`
	Bindings []struct {
		ID         string   `json:"id"`
		For        []string `json:"for"`
		Targets    []string `json:"targets"`
		Untargeted bool     `json:"untargeted"`
	} `json:"bindings"`
	Changes []struct {
		ID       string        `json:"id"`
		Change   decisionPatch `json:"change"`
		Affected []string      `json:"affected"`
		After    []struct {
			Caller    string   `json:"caller"`
			Scope     string   `json:"scope"`
			IDs       []string `json:"ids"`
			OpenCount int      `json:"open_count"`
		} `json:"after"`
	} `json:"changes"`
	Withdrawals []struct {
		ID           string        `json:"id"`
		ChangeBefore decisionPatch `json:"change_before"`
		ChangeDuring decisionPatch `json:"change_during"`
		Caller       string        `json:"caller"`
		Card         string        `json:"card"`
		Status       int           `json:"status"`
		Responses    []string      `json:"responses"`
		SentBefore   bool          `json:"sent_before"`
		SentAfter    bool          `json:"sent_after"`
	} `json:"withdrawals"`
	Frames []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"frames"`
	InvalidEventData []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_event_data"`
}

func loadDecisionVectors(t *testing.T) decisionVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_decisions.json")
	if err != nil {
		t.Fatal(err)
	}
	var v decisionVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"requests": len(v.Requests), "invalid_requests": len(v.InvalidRequests), "cursors": len(v.Cursors),
		"responses": len(v.Responses), "lists": len(v.Lists), "bindings": len(v.Bindings),
		"changes": len(v.Changes), "withdrawals": len(v.Withdrawals), "frames": len(v.Frames), "invalid_event_data": len(v.InvalidEventData),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func (v *decisionVectors) state(t *testing.T) *decisionState {
	t.Helper()
	s := &decisionState{}
	if err := json.Unmarshal(v.State, s); err != nil {
		t.Fatal(err)
	}
	return s
}

func patchEntries[T any](t *testing.T, entries map[string]T, patch map[string]map[string]json.RawMessage) {
	t.Helper()
	for id, keys := range patch {
		raw, err := json.Marshal(keys)
		if err != nil {
			t.Fatal(err)
		}
		entry := entries[id]
		// Clear lists first: decoding into the old one would write into its array.
		fresh := reflect.ValueOf(&entry).Elem()
		for i := range fresh.NumField() {
			if _, ok := keys[fresh.Type().Field(i).Tag.Get("json")]; ok {
				fresh.Field(i).SetZero()
			}
		}
		if err := json.Unmarshal(raw, &entry); err != nil {
			t.Fatal(err)
		}
		entries[id] = entry
	}
}

func (s *decisionState) apply(t *testing.T, p decisionPatch) {
	t.Helper()
	patchEntries(t, s.Identities, p["identities"])
	patchEntries(t, s.Channels, p["channels"])
	patchEntries(t, s.Cards, p["cards"])
}

// readDecisionsRequest reads the query as Sharkfin does, without the cursor's text.
func readDecisionsRequest(query string) (*sharkfinv1.ListMyDecisionsRequest, error) {
	q, err := url.ParseQuery(query)
	if err != nil {
		return nil, err
	}
	fields := (&sharkfinv1.ListMyDecisionsRequest{}).ProtoReflect().Descriptor().Fields()
	body := map[string]string{}
	for name, values := range q {
		if fields.ByTextName(name) == nil || len(values) != 1 {
			return nil, fmt.Errorf("parameter %q", name)
		}
		body[name] = values[0]
	}
	if text, ok := body["limit"]; ok {
		if _, err := strconv.ParseInt(text, 10, 32); err != nil {
			return nil, err
		}
	}
	raw, err := json.Marshal(body)
	if err != nil {
		return nil, err
	}
	req := &sharkfinv1.ListMyDecisionsRequest{}
	if err := protojson.Unmarshal(raw, req); err != nil {
		return nil, err
	}
	if req.GetLimit() < 0 || req.GetLimit() > 200 {
		return nil, fmt.Errorf("limit %d", req.GetLimit())
	}
	if !slices.Contains(append([]string{""}, decisionScopes...), req.GetScope()) {
		return nil, fmt.Errorf("scope %q", req.GetScope())
	}
	if !slices.Contains([]string{"", "asc", "desc"}, req.GetOrder()) {
		return nil, fmt.Errorf("order %q", req.GetOrder())
	}
	return req, nil
}

var decisionScopes = []string{"for_me", "untargeted", "sent"}

func decisionDefaults(limit int32, scope, order string) (int32, string, string) {
	return cmp.Or(limit, 50), cmp.Or(scope, "for_me"), cmp.Or(order, "asc")
}

func TestListMyDecisionsRequests(t *testing.T) {
	v := loadDecisionVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			want := decodeStrict(t, "workfort.sharkfin.v1.ListMyDecisionsRequest", c.Body)
			req, err := readDecisionsRequest(c.Query)
			if err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(req, want) {
				t.Errorf("got %v, want %v", req, want)
			}
			limit, scope, order := decisionDefaults(req.GetLimit(), req.GetScope(), req.GetOrder())
			if limit != c.Limit || scope != c.Scope || order != c.Order {
				t.Errorf("limit %d, scope %q and order %q apply, want %d, %q and %q", limit, scope, order, c.Limit, c.Scope, c.Order)
			}
		})
	}
	for _, c := range v.InvalidRequests {
		t.Run("invalid "+c.ID, func(t *testing.T) {
			if req, err := readDecisionsRequest(c.Query); err == nil {
				t.Errorf("accepted as %v", req)
			}
		})
	}
	// Nothing may name another user.
	checkFieldNames(t, &sharkfinv1.ListMyDecisionsRequest{}, "limit", "cursor", "scope", "order")
}

func checkFieldNames(t *testing.T, m proto.Message, want ...string) {
	t.Helper()
	fields := m.ProtoReflect().Descriptor().Fields()
	var got []string
	for i := range fields.Len() {
		if f := fields.Get(i); int(f.Number()) == i+1 {
			got = append(got, string(f.Name()))
		}
	}
	if fields.Len() != len(want) || !slices.Equal(got, want) {
		t.Errorf("%s has the fields %v, want %v", m.ProtoReflect().Descriptor().Name(), got, want)
	}
}

func TestListMyDecisionsResponses(t *testing.T) {
	for _, c := range loadDecisionVectors(t).Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.sharkfin.v1.ListMyDecisionsResponse", c.Body).(*sharkfinv1.ListMyDecisionsResponse)
			for _, d := range res.GetDecisions() {
				m := d.GetMessage()
				if d.GetChannelUuid() == "" || m.GetChannel() == "" || m.GetChannelType() == "" || m.GetSeq() == 0 {
					t.Errorf("message %d can't be found from the inbox", m.GetId())
				}
				var metadata struct {
					Prompt json.RawMessage `json:"a2ui_prompt"`
				}
				if err := json.Unmarshal([]byte(m.GetMetadata()), &metadata); err != nil {
					t.Fatal(err)
				}
				prompt := &sharkfinv1.QuestionPrompt{}
				if err := protojson.Unmarshal(metadata.Prompt, prompt); err != nil || prompt.GetQuestion() == "" {
					t.Errorf("message %d has no prompt to show: %v", m.GetId(), err)
				}
			}
			bin, err := proto.Marshal(res)
			if err != nil {
				t.Fatal(err)
			}
			back := &sharkfinv1.ListMyDecisionsResponse{}
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(res, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.ListMyDecisionsResponse{}, "decisions", "open_count", "next_cursor")
	checkFieldNames(t, &sharkfinv1.DecisionItem{}, "message", "channel_uuid", "channel_display_name")
}

// decisionCursor is one way to make the opaque cursor.
type decisionCursor struct {
	Caller, Scope string
	// Order is absent in a cursor from before the field existed, which is ascending.
	Order  string `json:",omitempty"`
	SentAt string
	ID     int64
}

func (c decisionCursor) String() string {
	raw, _ := json.Marshal(c)
	return base64.RawURLEncoding.EncodeToString(raw)
}

func readDecisionCursor(text, caller, scope, order string) (decisionCursor, error) {
	var c decisionCursor
	raw, err := base64.RawURLEncoding.DecodeString(text)
	if err != nil {
		return c, err
	}
	if err := json.Unmarshal(raw, &c); err != nil {
		return c, err
	}
	c.Order = cmp.Or(c.Order, "asc")
	if c.Caller != caller || c.Scope != scope || c.Order != order {
		return c, fmt.Errorf("the cursor is for %s, %s and %s", c.Caller, c.Scope, c.Order)
	}
	return c, nil
}

func TestListMyDecisionsCursors(t *testing.T) {
	for _, c := range loadDecisionVectors(t).Cursors {
		text := c.Cursor
		if c.IssuedTo != nil {
			_, scope, order := decisionDefaults(0, c.IssuedTo.Scope, c.IssuedTo.Order)
			if c.IssuedTo.Legacy {
				order = ""
			}
			text = decisionCursor{c.IssuedTo.Caller, scope, order, "2026-12-01T09:00:00.000Z", 9}.String()
		}
		_, scope, order := decisionDefaults(0, c.Scope, c.Order)
		status := 200
		if _, err := readDecisionCursor(text, c.Caller, scope, order); err != nil {
			status = 400
		}
		if status != c.Status {
			t.Errorf("%s: status %d, want %d", c.ID, status, c.Status)
		}
	}
}

func (c decisionCard) isOpen() bool {
	return len(c.Responses) == 0 && (c.Kind == "question" || c.Kind == "checklist" && c.Unticked > 0)
}

func (s *decisionState) canRead(id, channel string) bool {
	ch := s.Channels[channel]
	return !slices.Contains(ch.Denied, id) && (ch.Public || slices.Contains(ch.Members, id))
}

// open returns the ascending cursors of all cards in the scope.
func (s *decisionState) open(caller, scope string) []decisionCursor {
	var out []decisionCursor
	for id, c := range s.Cards {
		ch := s.Channels[c.Channel]
		if ch.Archived || !s.canRead(caller, c.Channel) || !c.isOpen() {
			continue
		}
		var in bool
		switch scope {
		case "for_me":
			in = slices.Contains(c.Targets, caller)
		case "untargeted":
			in = len(c.For) == 0 && slices.Contains(ch.Members, caller) && ch.Type == "channel" && s.Identities[caller].Type == "user"
		case "sent":
			in = c.Sender == caller
		}
		if in {
			n, _ := strconv.ParseInt(id, 10, 64)
			out = append(out, decisionCursor{caller, scope, "asc", c.SentAt, n})
		}
	}
	slices.SortFunc(out, compareDecisions)
	return out
}

func compareDecisions(a, b decisionCursor) int {
	return cmp.Or(cmp.Compare(a.SentAt, b.SentAt), cmp.Compare(a.ID, b.ID))
}

func decisionIDs(cards []decisionCursor) []string {
	ids := []string{}
	for _, c := range cards {
		ids = append(ids, strconv.FormatInt(c.ID, 10))
	}
	return ids
}

func (s *decisionState) page(caller, scope, order, cursor string, limit int32) (ids []string, count int, next string, err error) {
	cards := s.open(caller, scope)
	compare := compareDecisions
	if order == "desc" {
		compare = func(a, b decisionCursor) int { return compareDecisions(b, a) }
		for i := range cards {
			cards[i].Order = order
		}
		slices.SortFunc(cards, compare)
	}
	if cursor != "" {
		after, err := readDecisionCursor(cursor, caller, scope, order)
		if err != nil {
			return nil, 0, "", err
		}
		cards = slices.DeleteFunc(cards, func(c decisionCursor) bool { return compare(c, after) <= 0 })
	}
	if len(cards) > int(limit) {
		cards = cards[:limit]
		next = cards[limit-1].String()
	}
	return decisionIDs(cards), len(s.open(caller, "for_me")), next, nil
}

func TestListMyDecisionsPages(t *testing.T) {
	v := loadDecisionVectors(t)
	for _, c := range v.Lists {
		t.Run(c.ID, func(t *testing.T) {
			s := v.state(t)
			limit, scope, order := decisionDefaults(c.Limit, c.Scope, c.Order)
			cursor := ""
			for i, p := range c.Pages {
				if i > 0 && cursor == "" {
					t.Fatalf("no page %d", i+1)
				}
				s.apply(t, p.ChangeBefore)
				ids, count, next, err := s.page(c.Caller, scope, order, cursor, cmp.Or(p.Limit, limit))
				if err != nil {
					t.Fatal(err)
				}
				want := c.OpenCount
				if p.OpenCount != nil {
					want = *p.OpenCount
				}
				if !slices.Equal(ids, p.IDs) || count != want {
					t.Errorf("page %d: %v and open_count %d, want %v and %d", i+1, ids, count, p.IDs, want)
				}
				cursor = next
			}
			if cursor != "" {
				t.Error("there is another page")
			}
		})
	}
}

func TestDecisionTargets(t *testing.T) {
	v := loadDecisionVectors(t)
	s := v.state(t)
	for _, c := range v.Bindings {
		targets := []string{}
		for _, name := range c.For {
			var found []string
			for id, who := range s.Identities {
				if who.Username == name {
					found = append(found, id)
				}
			}
			if len(found) == 1 && !slices.Contains(targets, found[0]) {
				targets = append(targets, found[0])
			}
		}
		// Not len(targets) == 0: that would show a private question to everyone.
		if untargeted := len(c.For) == 0; !slices.Equal(targets, c.Targets) || untargeted != c.Untargeted {
			t.Errorf("%s: targets %v, untargeted %v", c.ID, targets, untargeted)
		}
	}
}

func TestDecisionsChangedAffects(t *testing.T) {
	v := loadDecisionVectors(t)
	for _, c := range v.Changes {
		t.Run(c.ID, func(t *testing.T) {
			before, after := v.state(t), v.state(t)
			after.apply(t, c.Change)
			affected := []string{}
			for id := range after.Identities {
				for _, scope := range decisionScopes {
					if !slices.Equal(before.open(id, scope), after.open(id, scope)) && !slices.Contains(affected, id) {
						affected = append(affected, id)
					}
				}
			}
			slices.Sort(affected)
			if !slices.Equal(affected, c.Affected) {
				t.Errorf("affects %v, want %v", affected, c.Affected)
			}
			if c.Change["identities"] == nil && c.Change["channels"] == nil {
				if told := after.told(before, c.Change["cards"]); !slices.Equal(told, c.Affected) {
					t.Errorf("tells %v, want %v", told, c.Affected)
				}
			}
			for _, a := range c.After {
				ids, count, _, err := after.page(a.Caller, a.Scope, "asc", "", 200)
				if err != nil {
					t.Fatal(err)
				}
				if !slices.Equal(ids, a.IDs) || count != a.OpenCount {
					t.Errorf("%s of %s: %v and open_count %d, want %v and %d", a.Scope, a.Caller, ids, count, a.IDs, a.OpenCount)
				}
			}
		})
	}
}

// told returns who gets the event when cards are posted or closed, each once, by
// the rule of DecisionsChangedEvent.
func (s *decisionState) told(before *decisionState, cards map[string]map[string]json.RawMessage) []string {
	ids := []string{}
	for card := range cards {
		c := s.Cards[card]
		if c.isOpen() == before.Cards[card].isOpen() {
			continue
		}
		ids = append(append(ids, c.Sender), c.Targets...)
		if ch := s.Channels[c.Channel]; len(c.For) == 0 && ch.Type == "channel" {
			for _, id := range ch.Members {
				if s.Identities[id].Type == "user" {
					ids = append(ids, id)
				}
			}
		}
		ids = slices.DeleteFunc(ids, func(id string) bool { return !s.canRead(id, c.Channel) })
	}
	slices.Sort(ids)
	return slices.Compact(ids)
}

// withdraw is ResolveQuestionRequest with `withdrawn`, by a caller who is no prompt
// resolver. during runs between the checks and storing the response.
func (s *decisionState) withdraw(caller, card string, during func()) int {
	c := s.Cards[card]
	ch := s.Channels[c.Channel]
	switch {
	case !s.canRead(caller, c.Channel) || slices.Contains(ch.ReadOnly, caller) || c.Sender != caller:
		return 403
	case ch.Archived || len(c.Responses) > 0:
		return 409
	}
	during()
	if c = s.Cards[card]; len(c.Responses) > 0 {
		return 409
	}
	c.Responses = []string{"withdrawn"}
	s.Cards[card] = c
	return 200
}

func TestDecisionWithdrawals(t *testing.T) {
	v := loadDecisionVectors(t)
	for _, c := range v.Withdrawals {
		t.Run(c.ID, func(t *testing.T) {
			s := v.state(t)
			s.apply(t, c.ChangeBefore)
			listed := func() bool { return slices.Contains(decisionIDs(s.open(c.Caller, "sent")), c.Card) }
			before := listed()
			status := s.withdraw(c.Caller, c.Card, func() { s.apply(t, c.ChangeDuring) })
			if status != c.Status || !slices.Equal(s.Cards[c.Card].Responses, c.Responses) {
				t.Errorf("status %d and responses %v, want %d and %v", status, s.Cards[c.Card].Responses, c.Status, c.Responses)
			}
			if after := listed(); before != c.SentBefore || after != c.SentAfter {
				t.Errorf("in sent before %v and after %v, want %v and %v", before, after, c.SentBefore, c.SentAfter)
			}
		})
	}
}

func TestDecisionsChangedEventIsEmpty(t *testing.T) {
	v := loadDecisionVectors(t)
	for _, c := range v.Frames {
		frame := decodeStrict(t, "workfort.sharkfin.v1.SocketFrame", c.Body).(*sharkfinv1.SocketFrame)
		if frame.GetType() != "decisions.changed" || len(frame.GetD().GetFields()) != 0 || frame.GetRef() != "" || frame.Ok != nil {
			t.Errorf("%s: %v", c.ID, frame)
		}
	}
	decodeStrict(t, "workfort.sharkfin.v1.DecisionsChangedEvent", json.RawMessage(`{}`))
	for _, c := range v.InvalidEventData {
		if err := protojson.Unmarshal(c.Body, &sharkfinv1.DecisionsChangedEvent{}); err == nil {
			t.Errorf("%s: accepted", c.ID)
		}
	}
	checkFieldNames(t, &sharkfinv1.DecisionsChangedEvent{})
}
