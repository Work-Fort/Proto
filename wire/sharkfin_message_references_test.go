package wire_test

import (
	"cmp"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type referenceChannel struct {
	Name    string   `json:"name"`
	Aliases []string `json:"aliases"`
	Type    string   `json:"type"`
	Public  bool     `json:"public"`
	Members []string `json:"members"`
	Denied  []string `json:"denied"`
}

type referenceTarget struct{ Channel, Seq string }

type referenceMessage struct {
	Channel   string `json:"channel"`
	Seq       string `json:"seq"`
	CreatedAt string `json:"created_at"`
	Body      string `json:"body"`
	Removed   string `json:"removed"`
	// Refs is what Sharkfin stores for each reference in the body: the target it
	// resolved to, or nil. Not in the vectors.
	Refs map[string]*referenceTarget `json:"refs"`
}

type referenceState struct {
	Channels map[string]referenceChannel `json:"channels"`
	Messages map[string]referenceMessage `json:"messages"`
}

// referenceList is what a cursor is bound to.
type referenceList struct {
	Caller  string `json:"caller"`
	Channel string `json:"channel"`
	Seq     string `json:"seq"`
	Order   string `json:"order"`
}

type referenceRead struct {
	referenceList
	Limit  int      `json:"limit"`
	Next   bool     `json:"next"`
	Status int      `json:"status"`
	IDs    []string `json:"ids"`
	More   bool     `json:"more"`
}

type referenceVectors struct {
	Requests []struct {
		ID     string          `json:"id"`
		Target string          `json:"target"`
		Body   json.RawMessage `json:"body"`
		Limit  int32           `json:"limit"`
		Order  string          `json:"order"`
	} `json:"requests"`
	InvalidRequests []struct {
		ID     string `json:"id"`
		Target string `json:"target"`
	} `json:"invalid_requests"`
	Cursors []struct {
		ID       string         `json:"id"`
		IssuedTo *referenceList `json:"issued_to"`
		Tamper   string         `json:"tamper"`
		Cursor   string         `json:"cursor"`
		UsedBy   referenceList  `json:"used_by"`
		Status   int            `json:"status"`
	} `json:"cursors"`
	Responses []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"responses"`
	Parses []struct {
		ID         string   `json:"id"`
		Body       string   `json:"body"`
		References []string `json:"references"`
	} `json:"parses"`
	Backfills []struct {
		ID         string   `json:"id"`
		ChannelRef string   `json:"channel_ref"`
		LedTo      []string `json:"led_to"`
		ResolvesTo *string  `json:"resolves_to"`
	} `json:"backfills"`
	State     json.RawMessage `json:"state"`
	Scenarios []struct {
		ID    string `json:"id"`
		Steps []struct {
			Change  map[string]map[string]map[string]json.RawMessage `json:"change"`
			Restore bool                                             `json:"restore"`
			Read    *referenceRead                                   `json:"read"`
		} `json:"steps"`
	} `json:"scenarios"`
}

func loadReferenceVectors(t *testing.T) referenceVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_message_references.json")
	if err != nil {
		t.Fatal(err)
	}
	var v referenceVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"requests": len(v.Requests), "invalid_requests": len(v.InvalidRequests), "cursors": len(v.Cursors),
		"responses": len(v.Responses), "parses": len(v.Parses), "backfills": len(v.Backfills), "scenarios": len(v.Scenarios),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

var (
	referencesPath = regexp.MustCompile(`^/api/v1/channels/([^/]+)/messages/([^/]+)/references$`)
	referenceSeq   = regexp.MustCompile(`^[1-9][0-9]*$`)
	referenceText  = regexp.MustCompile(`#([A-Za-z0-9][A-Za-z0-9_.-]*)[#/]([0-9]+)`)
	wordCharacter  = regexp.MustCompile(`^\w`)
)

func validReferenceSeq(text string) bool {
	_, err := strconv.ParseInt(text, 10, 64)
	return err == nil && referenceSeq.MatchString(text)
}

// readReferencesRequest reads the path and query as Sharkfin does, without the
// cursor's text.
func readReferencesRequest(target string) (*sharkfinv1.ListMessageReferencesRequest, error) {
	u, err := url.Parse(target)
	if err != nil {
		return nil, err
	}
	path := referencesPath.FindStringSubmatch(u.Path)
	if path == nil || !validReferenceSeq(path[2]) {
		return nil, fmt.Errorf("path %q", u.Path)
	}
	q, err := url.ParseQuery(u.RawQuery)
	if err != nil {
		return nil, err
	}
	body := map[string]string{"channel": path[1], "seq": path[2]}
	for name, values := range q {
		if !slices.Contains([]string{"limit", "order", "cursor"}, name) || len(values) != 1 {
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
	req := &sharkfinv1.ListMessageReferencesRequest{}
	if err := protojson.Unmarshal(raw, req); err != nil {
		return nil, err
	}
	if req.GetLimit() < 0 || req.GetLimit() > 200 {
		return nil, fmt.Errorf("limit %d", req.GetLimit())
	}
	if !slices.Contains([]string{"", "asc", "desc"}, req.GetOrder()) {
		return nil, fmt.Errorf("order %q", req.GetOrder())
	}
	return req, nil
}

func TestListMessageReferencesRequests(t *testing.T) {
	v := loadReferenceVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			want := decodeStrict(t, "workfort.sharkfin.v1.ListMessageReferencesRequest", c.Body)
			req, err := readReferencesRequest(c.Target)
			if err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(req, want) {
				t.Errorf("got %v, want %v", req, want)
			}
			if limit, order := cmp.Or(req.GetLimit(), 50), cmp.Or(req.GetOrder(), "asc"); limit != c.Limit || order != c.Order {
				t.Errorf("limit %d and order %q apply, want %d and %q", limit, order, c.Limit, c.Order)
			}
		})
	}
	for _, c := range v.InvalidRequests {
		t.Run("invalid "+c.ID, func(t *testing.T) {
			if req, err := readReferencesRequest(c.Target); err == nil {
				t.Errorf("accepted as %v", req)
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.ListMessageReferencesRequest{}, "channel", "seq", "limit", "order", "cursor")
}

func TestListMessageReferencesResponses(t *testing.T) {
	for _, c := range loadReferenceVectors(t).Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.sharkfin.v1.ListMessageReferencesResponse", c.Body).(*sharkfinv1.ListMessageReferencesResponse)
			if res.GetTargetChannelUuid() == "" || res.GetTargetChannel() == "" || res.GetTargetSeq() == 0 {
				t.Error("no target")
			}
			for _, r := range res.GetReferences() {
				m := r.GetMessage()
				if r.GetChannelUuid() == "" || m.GetChannel() == "" || m.GetChannelType() == "" || m.GetSeq() == 0 {
					t.Errorf("message %d can't be found from the list", m.GetId())
				}
			}
			bin, err := proto.Marshal(res)
			if err != nil {
				t.Fatal(err)
			}
			back := &sharkfinv1.ListMessageReferencesResponse{}
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(res, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.ListMessageReferencesResponse{}, "target_channel_uuid", "target_channel", "target_seq", "references", "next_cursor")
	checkFieldNames(t, &sharkfinv1.MessageReference{}, "message", "channel_uuid", "channel_display_name")
}

// referenceCursor is one way to make the opaque cursor: JSON and its HMAC.
type referenceCursor struct {
	referenceList
	CreatedAt string `json:"created_at"`
	ID        string `json:"id"`
}

func (c referenceCursor) payload() string {
	raw, _ := json.Marshal(c)
	return base64.RawURLEncoding.EncodeToString(raw)
}

func referenceMAC(payload, key string) string {
	mac := hmac.New(sha256.New, []byte(key))
	mac.Write([]byte(payload))
	return base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

func (c referenceCursor) sign(key string) string {
	return c.payload() + "." + referenceMAC(c.payload(), key)
}

var errReferenceCursor = errors.New("not a cursor of this list")

func readReferenceCursor(text string, list referenceList) (referenceCursor, error) {
	var c referenceCursor
	payload, mac, _ := strings.Cut(text, ".")
	if !hmac.Equal([]byte(mac), []byte(referenceMAC(payload, "test key"))) {
		return c, errReferenceCursor
	}
	raw, err := base64.RawURLEncoding.DecodeString(payload)
	if err != nil {
		return c, err
	}
	if err := json.Unmarshal(raw, &c); err != nil {
		return c, err
	}
	if c.referenceList != list {
		return c, errReferenceCursor
	}
	return c, nil
}

func TestListMessageReferencesCursors(t *testing.T) {
	for _, c := range loadReferenceVectors(t).Cursors {
		used := c.UsedBy
		used.Order = cmp.Or(used.Order, "asc")
		text := c.Cursor
		if c.IssuedTo != nil {
			at := referenceCursor{*c.IssuedTo, "2026-12-01T09:00:11.000000Z", "102"}
			at.Order = cmp.Or(at.Order, "asc")
			text = at.sign("test key")
			payload, mac, _ := strings.Cut(text, ".")
			switch c.Tamper {
			case "":
			case "position":
				at.ID = "1"
				text = at.payload() + "." + mac
			case "caller":
				at.Caller = used.Caller
				text = at.payload() + "." + mac
			case "mac":
				text = payload + "." + strings.Repeat("A", len(mac))
			case "no_mac":
				text = payload
			case "other_key":
				text = at.sign("other key")
			case "truncated":
				text = text[:len(text)-4]
			default:
				t.Fatalf("%s: unknown tamper %q", c.ID, c.Tamper)
			}
		}
		status := 200
		if _, err := readReferenceCursor(text, used); err != nil {
			status = 400
		}
		if status != c.Status {
			t.Errorf("%s: status %d, want %d", c.ID, status, c.Status)
		}
	}
}

// withoutCode blanks fenced code blocks and inline code, enough for the vectors.
func withoutCode(body string) string {
	var text []string
	fence := ""
	for line := range strings.SplitSeq(body, "\n") {
		trimmed := strings.TrimSpace(line)
		run := ""
		if trimmed != "" && (trimmed[0] == '`' || trimmed[0] == '~') {
			run = trimmed[:len(trimmed)-len(strings.TrimLeft(trimmed, trimmed[:1]))]
		}
		switch {
		case fence == "" && len(run) >= 3 && !strings.Contains(trimmed[len(run):], "`"):
			fence = run
		case fence == "":
			text = append(text, line)
		case run == trimmed && strings.HasPrefix(run, fence):
			fence = ""
		}
	}
	rest, out := strings.Join(text, "\n"), ""
	for {
		start := strings.IndexByte(rest, '`')
		if start < 0 {
			return out + rest
		}
		out += rest[:start]
		after := strings.TrimLeft(rest[start:], "`")
		n := len(rest) - start - len(after)
		end := -1
		for i := 0; i < len(after); {
			run := len(after[i:]) - len(strings.TrimLeft(after[i:], "`"))
			if run == n {
				end = i + run
				break
			}
			i += max(run, 1)
		}
		if end >= 0 {
			after = after[end:]
		}
		out += " "
		rest = after
	}
}

// parseReferences returns each reference in the body once, as channel#N.
func parseReferences(body string) []string {
	refs := []string{}
	text := withoutCode(body)
	for _, m := range referenceText.FindAllStringSubmatchIndex(text, -1) {
		channel, seq := text[m[2]:m[3]], text[m[4]:m[5]]
		ref := channel + "#" + seq
		if validReferenceSeq(seq) && !wordCharacter.MatchString(text[m[1]:]) && !slices.Contains(refs, ref) {
			refs = append(refs, ref)
		}
	}
	return refs
}

func TestMessageReferenceParsing(t *testing.T) {
	for _, c := range loadReferenceVectors(t).Parses {
		if got := parseReferences(c.Body); !slices.Equal(got, c.References) {
			t.Errorf("%s: %q, want %q", c.ID, got, c.References)
		}
	}
}

func TestMessageReferenceBackfill(t *testing.T) {
	for _, c := range loadReferenceVectors(t).Backfills {
		got := ""
		if len(c.LedTo) == 1 {
			got = c.LedTo[0]
		}
		want := ""
		if c.ResolvesTo != nil {
			want = *c.ResolvesTo
		}
		if got != want {
			t.Errorf("%s: %q, want %q", c.ID, got, want)
		}
	}
}

func compareIDs(a, b string) int {
	x, _ := strconv.ParseInt(a, 10, 64)
	y, _ := strconv.ParseInt(b, 10, 64)
	return cmp.Compare(x, y)
}

// find returns the UUID of the channel and the global ID of the message, or "".
func (s *referenceState) find(channel, seq string) (uuid, id string) {
	for u, ch := range s.Channels {
		if u == channel || ch.Name == channel || slices.Contains(ch.Aliases, channel) {
			uuid = u
		}
	}
	for i, m := range s.Messages {
		if m.Channel == uuid && m.Seq == seq {
			id = i
		}
	}
	return uuid, id
}

// store resolves the references that the body of a message has now and hadn't before.
func (s *referenceState) store(id string) {
	m := s.Messages[id]
	refs := map[string]*referenceTarget{}
	for _, ref := range parseReferences(m.Body) {
		target, known := m.Refs[ref]
		if !known {
			channel, seq, _ := strings.Cut(ref, "#")
			if uuid, found := s.find(channel, seq); found != "" {
				target = &referenceTarget{uuid, seq}
			}
		}
		refs[ref] = target
	}
	m.Refs = refs
	s.Messages[id] = m
}

func (s *referenceState) apply(t *testing.T, patch map[string]map[string]map[string]json.RawMessage) {
	t.Helper()
	patchEntries(t, s.Channels, patch["channels"])
	patchEntries(t, s.Messages, patch["messages"])
	for _, id := range slices.SortedFunc(maps.Keys(patch["messages"]), compareIDs) {
		if patch["messages"][id]["body"] != nil {
			s.store(id)
		}
	}
}

func (s *referenceState) canRead(caller, uuid string) bool {
	ch, ok := s.Channels[uuid]
	return ok && !slices.Contains(ch.Denied, caller) && (ch.Public || slices.Contains(ch.Members, caller))
}

func (s *referenceState) compare(a, b referenceCursor) int {
	return cmp.Or(cmp.Compare(a.CreatedAt, b.CreatedAt), compareIDs(a.ID, b.ID))
}

func (s *referenceState) read(r referenceRead, cursor string) (status int, ids []string, next string) {
	uuid, id := s.find(r.Channel, r.Seq)
	target := s.Messages[id]
	if id == "" || target.Removed != "" || !s.canRead(r.Caller, uuid) {
		return 404, nil, ""
	}
	list := referenceList{r.Caller, uuid, r.Seq, cmp.Or(r.Order, "asc")}
	at := referenceCursor{list, target.CreatedAt, id}
	var after referenceCursor
	if cursor != "" {
		var err error
		if after, err = readReferenceCursor(cursor, list); err != nil {
			return 400, nil, ""
		}
	}
	sign := 1
	if list.Order == "desc" {
		sign = -1
	}
	var rows []referenceCursor
	for source, m := range s.Messages {
		row := referenceCursor{list, m.CreatedAt, source}
		links := false
		for _, ref := range m.Refs {
			links = links || ref != nil && *ref == referenceTarget{uuid, r.Seq}
		}
		if links && m.Removed == "" && s.canRead(r.Caller, m.Channel) && s.compare(row, at) > 0 &&
			(cursor == "" || sign*s.compare(row, after) > 0) {
			rows = append(rows, row)
		}
	}
	slices.SortFunc(rows, func(a, b referenceCursor) int { return sign * s.compare(a, b) })
	if limit := cmp.Or(r.Limit, 50); len(rows) > limit {
		rows = rows[:limit]
		next = rows[limit-1].sign("test key")
	}
	ids = []string{}
	for _, row := range rows {
		ids = append(ids, row.ID)
	}
	return 200, ids, next
}

func TestMessageReferenceScenarios(t *testing.T) {
	v := loadReferenceVectors(t)
	for _, c := range v.Scenarios {
		t.Run(c.ID, func(t *testing.T) {
			s := &referenceState{}
			if err := json.Unmarshal(v.State, s); err != nil {
				t.Fatal(err)
			}
			for _, id := range slices.SortedFunc(maps.Keys(s.Messages), compareIDs) {
				s.store(id)
			}
			cursor := ""
			for i, step := range c.Steps {
				s.apply(t, step.Change)
				if step.Restore {
					raw, err := json.Marshal(s)
					if err != nil {
						t.Fatal(err)
					}
					s = &referenceState{}
					if err := json.Unmarshal(raw, s); err != nil {
						t.Fatal(err)
					}
				}
				if step.Read == nil {
					continue
				}
				use := ""
				if step.Read.Next {
					if use = cursor; use == "" {
						t.Fatalf("step %d: no cursor", i+1)
					}
				}
				status, ids, next := s.read(*step.Read, use)
				if status != step.Read.Status || !slices.Equal(ids, step.Read.IDs) || (next != "") != step.Read.More {
					t.Errorf("step %d: status %d, %v, more %v; want %d, %v, %v", i+1, status, ids, next != "", step.Read.Status, step.Read.IDs, step.Read.More)
				}
				cursor = cmp.Or(next, cursor)
			}
		})
	}
}
