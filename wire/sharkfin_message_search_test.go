package wire_test

import (
	"cmp"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"
	"unicode"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type searchIdentity struct {
	Username  string `json:"username"`
	NoHistory bool   `json:"no_history"`
}

type searchChannel struct {
	UUID    string   `json:"uuid"`
	Name    string   `json:"name"`
	Public  bool     `json:"public"`
	Members []string `json:"members"`
	Denied  []string `json:"denied"`
}

type searchMessage struct {
	Channel   string            `json:"channel"`
	CreatedAt string            `json:"created_at"`
	From      string            `json:"from"`
	Body      string            `json:"body"`
	BodyFor   map[string]string `json:"body_for"`
	Deleted   bool              `json:"deleted"`
	Redacted  bool              `json:"redacted"`
}

type searchState struct {
	Identities map[string]searchIdentity `json:"identities"`
	Channels   map[string]searchChannel  `json:"channels"`
	Messages   map[string]searchMessage  `json:"messages"`
}

// searchPatch sets the given keys of the entry with each ID, or adds it.
type searchPatch map[string]map[string]map[string]json.RawMessage

type searchVectors struct {
	NFC      [][2]string `json:"nfc"`
	Requests []struct {
		ID    string          `json:"id"`
		Query string          `json:"query"`
		Body  json.RawMessage `json:"body"`
		Limit int32           `json:"limit"`
	} `json:"requests"`
	InvalidRequests []struct {
		ID    string `json:"id"`
		Query string `json:"query"`
	} `json:"invalid_requests"`
	Statuses []struct {
		ID     string  `json:"id"`
		Caller *string `json:"caller"`
		Query  string  `json:"query"`
		Status int     `json:"status"`
	} `json:"statuses"`
	Tokens []struct {
		ID     string   `json:"id"`
		Text   string   `json:"text"`
		Tokens []string `json:"tokens"`
	} `json:"tokens"`
	Matches []struct {
		ID    string `json:"id"`
		Q     string `json:"q"`
		Body  string `json:"body"`
		Match bool   `json:"match"`
	} `json:"matches"`
	Snippets []struct {
		ID      string `json:"id"`
		Q       string `json:"q"`
		Body    string `json:"body"`
		Snippet string `json:"snippet"`
		Valid   bool   `json:"valid"`
	} `json:"snippets"`
	Responses []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"responses"`
	EqualResponses []struct {
		ID     string          `json:"id"`
		Body   json.RawMessage `json:"body"`
		SameAs json.RawMessage `json:"same_as"`
	} `json:"equal_responses"`
	State    json.RawMessage `json:"state"`
	Searches []struct {
		ID      string          `json:"id"`
		Caller  string          `json:"caller"`
		Request json.RawMessage `json:"request"`
		Pages   []struct {
			IDs          []string    `json:"ids"`
			ChangeBefore searchPatch `json:"change_before"`
			Limit        int32       `json:"limit"`
		} `json:"pages"`
	} `json:"searches"`
	Cursors []struct {
		ID       string `json:"id"`
		IssuedTo *struct {
			Caller  string          `json:"caller"`
			Request json.RawMessage `json:"request"`
		} `json:"issued_to"`
		Cursor       string          `json:"cursor"`
		Tamper       string          `json:"tamper"`
		ChangeFirst  searchPatch     `json:"change_first"`
		ChangeBefore searchPatch     `json:"change_before"`
		Caller       string          `json:"caller"`
		Request      json.RawMessage `json:"request"`
		Status       int             `json:"status"`
	} `json:"cursors"`
}

func loadSearchVectors(t *testing.T) *searchVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_message_search.json")
	if err != nil {
		t.Fatal(err)
	}
	v := &searchVectors{}
	if err := json.Unmarshal(raw, v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"nfc": len(v.NFC), "requests": len(v.Requests), "invalid_requests": len(v.InvalidRequests),
		"statuses": len(v.Statuses), "tokens": len(v.Tokens), "matches": len(v.Matches),
		"snippets": len(v.Snippets), "responses": len(v.Responses), "equal_responses": len(v.EqualResponses),
		"searches": len(v.Searches), "cursors": len(v.Cursors),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func (v *searchVectors) state(t *testing.T) *searchState {
	t.Helper()
	s := &searchState{}
	if err := json.Unmarshal(v.State, s); err != nil {
		t.Fatal(err)
	}
	return s
}

func (s *searchState) apply(t *testing.T, p searchPatch) {
	t.Helper()
	patchEntries(t, s.Identities, p["identities"])
	patchEntries(t, s.Channels, p["channels"])
	patchEntries(t, s.Messages, p["messages"])
}

// normalize is NFC for the text in the vectors. This module has no normalizer; the
// TypeScript test checks with a real one that nothing else in the file needs it.
func (v *searchVectors) normalize(text string) string {
	var pairs []string
	for _, p := range v.NFC {
		pairs = append(pairs, p[0], p[1])
	}
	return strings.NewReplacer(pairs...).Replace(text)
}

// searchToken is a token and where it is in the normalized text, in runes.
type searchToken struct {
	text       string
	start, end int
}

func searchTokens(normalized string) []searchToken {
	var out []searchToken
	runes := []rune(normalized)
	for i := 0; i < len(runes); {
		start, solid, lower := i, false, []rune{}
		for ; i < len(runes) && unicode.In(runes[i], unicode.L, unicode.M, unicode.N); i++ {
			solid = solid || !unicode.Is(unicode.M, runes[i])
			lower = append(lower, unicode.ToLower(runes[i]))
		}
		if solid {
			out = append(out, searchToken{string(lower), start, i})
		}
		if i == start {
			i++
		}
	}
	return out
}

func tokenTexts(tokens []searchToken) []string {
	out := []string{}
	for _, t := range tokens {
		out = append(out, t.text)
	}
	return out
}

func (v *searchVectors) matches(q, body string) bool {
	want, have := tokenTexts(searchTokens(v.normalize(q))), tokenTexts(searchTokens(v.normalize(body)))
	for _, w := range want {
		if !slices.Contains(have, w) {
			return false
		}
	}
	return len(want) > 0
}

var searchInstant = regexp.MustCompile(`^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d{1,9})?Z$`)

func readSearchInstant(text string) (time.Time, error) {
	if !searchInstant.MatchString(text) {
		return time.Time{}, fmt.Errorf("time %q", text)
	}
	return time.Parse(time.RFC3339Nano, text)
}

// checkSearchRequest applies the rules of SearchMessagesRequest, except for the cursor.
func (v *searchVectors) checkSearchRequest(req *sharkfinv1.SearchMessagesRequest) error {
	if q := req.GetQ(); strings.TrimSpace(q) == "" || utf8.RuneCountInString(v.normalize(q)) > 256 {
		return fmt.Errorf("q %q", q)
	}
	if req.GetLimit() < 0 || req.GetLimit() > 100 {
		return fmt.Errorf("limit %d", req.GetLimit())
	}
	var bounds []time.Time
	for _, text := range []string{req.GetAfter(), req.GetBefore()} {
		if text == "" {
			continue
		}
		at, err := readSearchInstant(text)
		if err != nil {
			return err
		}
		bounds = append(bounds, at)
	}
	if len(bounds) == 2 && !bounds[0].Before(bounds[1]) {
		return errors.New("after isn't before before")
	}
	return nil
}

// readSearchRequest reads the query as Sharkfin does, without the cursor's text.
func (v *searchVectors) readSearchRequest(query string) (*sharkfinv1.SearchMessagesRequest, error) {
	q, err := url.ParseQuery(query)
	if err != nil {
		return nil, err
	}
	fields := (&sharkfinv1.SearchMessagesRequest{}).ProtoReflect().Descriptor().Fields()
	body := map[string]string{}
	for name, values := range q {
		if fields.ByTextName(name) == nil || len(values) != 1 || !utf8.ValidString(values[0]) {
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
	req := &sharkfinv1.SearchMessagesRequest{}
	if err := protojson.Unmarshal(raw, req); err != nil {
		return nil, err
	}
	return req, v.checkSearchRequest(req)
}

func searchLimit(limit int32) int { return int(cmp.Or(limit, 25)) }

func TestSearchMessagesRequests(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			want := decodeStrict(t, "workfort.sharkfin.v1.SearchMessagesRequest", c.Body)
			req, err := v.readSearchRequest(c.Query)
			if err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(req, want) || searchLimit(req.GetLimit()) != int(c.Limit) {
				t.Errorf("got %v with limit %d, want %v with %d", req, searchLimit(req.GetLimit()), want, c.Limit)
			}
		})
	}
	for _, c := range v.InvalidRequests {
		t.Run("invalid "+c.ID, func(t *testing.T) {
			if req, err := v.readSearchRequest(c.Query); err == nil {
				t.Errorf("accepted as %v", req)
			}
		})
	}
	checkFieldNames(t, &sharkfinv1.SearchMessagesRequest{}, "q", "channel", "from", "after", "before", "limit", "cursor")
}

func TestSearchMessagesTokens(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Tokens {
		if got := tokenTexts(searchTokens(v.normalize(c.Text))); !slices.Equal(got, c.Tokens) {
			t.Errorf("%s: %q, want %q", c.ID, got, c.Tokens)
		}
	}
	for _, c := range v.Matches {
		if got := v.matches(c.Q, c.Body); got != c.Match {
			t.Errorf("%s: %v, want %v", c.ID, got, c.Match)
		}
	}
}

const maxSnippet = 240

// validSnippet says whether the rules of SearchMessageHit.snippet allow it.
func (v *searchVectors) validSnippet(q, body, snippet string) bool {
	text := strings.Join(strings.Fields(v.normalize(body)), " ")
	runes, want := []rune(text), tokenTexts(searchTokens(v.normalize(q)))
	if utf8.RuneCountInString(snippet) > maxSnippet {
		return false
	}
	// Without a mark at an end, the piece reaches that end of the body.
	allowed := func(piece string, cutStart, cutEnd bool) bool {
		n := utf8.RuneCountInString(piece)
		for start := 0; start+n <= len(runes); start++ {
			end := start + n
			if string(runes[start:end]) != piece || cutStart != (start > 0) || cutEnd != (end < len(runes)) {
				continue
			}
			for _, token := range searchTokens(text) {
				whole := start <= token.start && token.end <= end
				tooLong := token.end-token.start > maxSnippet-2 && start < token.end && token.start < end
				if slices.Contains(want, token.text) && (whole || tooLong) {
					return true
				}
			}
		}
		return false
	}
	tail, cutStart := strings.CutPrefix(snippet, "…")
	head, cutEnd := strings.CutSuffix(snippet, "…")
	both, cutBoth := strings.CutSuffix(tail, "…")
	return allowed(snippet, false, false) || cutStart && allowed(tail, true, false) ||
		cutEnd && allowed(head, false, true) || cutStart && cutBoth && allowed(both, true, true)
}

func TestSearchMessagesSnippets(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Snippets {
		if got := v.validSnippet(c.Q, c.Body, c.Snippet); got != c.Valid {
			t.Errorf("%s: %v, want %v", c.ID, got, c.Valid)
		}
	}
}

func TestSearchMessagesResponses(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Responses {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.sharkfin.v1.SearchMessagesResponse", c.Body).(*sharkfinv1.SearchMessagesResponse)
			for _, hit := range res.GetResults() {
				m := hit.GetMessage()
				if hit.GetChannelUuid() == "" || m.GetId() == 0 || m.GetSeq() == 0 || m.GetChannel() == "" || m.GetChannelType() == "" {
					t.Errorf("message %d can't be found from the result", m.GetId())
				}
				if !v.validSnippet("deploy", m.GetBody(), hit.GetSnippet()) {
					t.Errorf("message %d has the snippet %q", m.GetId(), hit.GetSnippet())
				}
			}
			bin, err := proto.Marshal(res)
			if err != nil {
				t.Fatal(err)
			}
			back := &sharkfinv1.SearchMessagesResponse{}
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(res, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	for _, c := range v.EqualResponses {
		a, b := &sharkfinv1.SearchMessagesResponse{}, &sharkfinv1.SearchMessagesResponse{}
		if err := errors.Join(protojson.Unmarshal(c.Body, a), protojson.Unmarshal(c.SameAs, b)); err != nil || !proto.Equal(a, b) {
			t.Errorf("%s: %v and %v differ (%v)", c.ID, a, b, err)
		}
	}
	checkFieldNames(t, &sharkfinv1.SearchMessagesResponse{}, "results", "next_cursor")
	checkFieldNames(t, &sharkfinv1.SearchMessageHit{}, "message", "channel_uuid", "channel_display_name", "snippet")
}

// searchCursor is the content of one way to make the opaque cursor: the content and
// its HMAC, both in base64url.
type searchCursor struct {
	Route, Caller, Q, Channel, From string
	After, Before                   time.Time
	CreatedAt                       time.Time
	ID                              int64
}

const (
	searchRoute = "messages/search"
	searchKey   = "key of the reference in this test"
)

func signSearchCursor(payload, key string) string {
	mac := hmac.New(sha256.New, []byte(key))
	mac.Write([]byte(payload))
	return payload + "." + base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

func (c searchCursor) sign(key string) string {
	raw, _ := json.Marshal(c)
	return signSearchCursor(base64.RawURLEncoding.EncodeToString(raw), key)
}

func readSearchCursor(text string) (searchCursor, error) {
	var c searchCursor
	payload, _, _ := strings.Cut(text, ".")
	if !hmac.Equal([]byte(text), []byte(signSearchCursor(payload, searchKey))) {
		return c, errors.New("the cursor isn't authentic")
	}
	raw, err := base64.RawURLEncoding.DecodeString(payload)
	if err != nil {
		return c, err
	}
	return c, json.Unmarshal(raw, &c)
}

// tamperSearchCursor changes a cursor as the vectors name it.
func tamperSearchCursor(t *testing.T, text, how string) string {
	t.Helper()
	payload, mac, _ := strings.Cut(text, ".")
	c, err := readSearchCursor(text)
	if err != nil {
		t.Fatal(err)
	}
	keepMAC := func(c searchCursor) string {
		changed, _, _ := strings.Cut(c.sign(searchKey), ".")
		return changed + "." + mac
	}
	switch how {
	case "":
		return text
	case "position":
		c.ID++
		return keepMAC(c)
	case "caller":
		c.Caller = "id-2"
		return keepMAC(c)
	case "signature":
		first := "A"
		if mac[0] == 'A' {
			first = "B"
		}
		return payload + "." + first + mac[1:]
	case "no-signature":
		return payload
	case "truncated":
		return text[:len(text)-1]
	case "other-key":
		return c.sign("another key")
	case "other-route":
		c.Route = "me/decisions"
		return c.sign(searchKey)
	}
	t.Fatalf("unknown tamper %q", how)
	return ""
}

func (s *searchState) canRead(id, channel string) bool {
	ch := s.Channels[channel]
	return !slices.Contains(ch.Denied, id) && (ch.Public || slices.Contains(ch.Members, id))
}

func compareSearchRows(a, b searchCursor) int {
	return cmp.Or(a.CreatedAt.Compare(b.CreatedAt), cmp.Compare(a.ID, b.ID))
}

// search answers a request of a caller, nil when not signed in, with a status.
func (v *searchVectors) search(s *searchState, caller *string, req *sharkfinv1.SearchMessagesRequest) (ids []string, next string, status int) {
	if caller == nil {
		return nil, "", 401
	}
	if s.Identities[*caller].NoHistory {
		return nil, "", 403
	}
	if v.checkSearchRequest(req) != nil {
		return nil, "", 400
	}
	bound := searchCursor{Route: searchRoute, Caller: *caller, Q: v.normalize(req.GetQ()), Channel: req.GetChannel(), From: req.GetFrom()}
	if req.GetAfter() != "" {
		bound.After, _ = readSearchInstant(req.GetAfter())
	}
	if req.GetBefore() != "" {
		bound.Before, _ = readSearchInstant(req.GetBefore())
	}
	var last searchCursor
	if req.GetCursor() != "" {
		var err error
		if last, err = readSearchCursor(req.GetCursor()); err != nil {
			return nil, "", 400
		}
		filters := last
		filters.CreatedAt, filters.ID = time.Time{}, 0
		if filters != bound {
			return nil, "", 400
		}
	}
	var rows []searchCursor
	for id, m := range s.Messages {
		ch := s.Channels[m.Channel]
		body, ok := m.BodyFor[*caller]
		if !ok {
			body = m.Body
		}
		row := bound
		row.ID, _ = strconv.ParseInt(id, 10, 64)
		row.CreatedAt, _ = time.Parse(time.RFC3339Nano, m.CreatedAt)
		switch {
		case m.Deleted, m.Redacted, !s.canRead(*caller, m.Channel), !v.matches(req.GetQ(), body):
		case req.GetChannel() != "" && req.GetChannel() != ch.Name && req.GetChannel() != ch.UUID:
		case req.GetFrom() != "" && req.GetFrom() != s.Identities[m.From].Username:
		case !bound.After.IsZero() && !row.CreatedAt.After(bound.After):
		case !bound.Before.IsZero() && !row.CreatedAt.Before(bound.Before):
		case req.GetCursor() != "" && compareSearchRows(row, last) >= 0:
		default:
			rows = append(rows, row)
		}
	}
	slices.SortFunc(rows, func(a, b searchCursor) int { return compareSearchRows(b, a) })
	if limit := searchLimit(req.GetLimit()); len(rows) > limit {
		rows = rows[:limit]
		next = rows[limit-1].sign(searchKey)
	}
	ids = []string{}
	for _, row := range rows {
		ids = append(ids, strconv.FormatInt(row.ID, 10))
	}
	return ids, next, 200
}

func TestSearchMessagesStatuses(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Statuses {
		req, err := v.readSearchRequest(c.Query)
		if req == nil {
			t.Fatalf("%s: %v", c.ID, err)
		}
		if _, _, status := v.search(v.state(t), c.Caller, req); status != c.Status {
			t.Errorf("%s: status %d, want %d", c.ID, status, c.Status)
		}
	}
}

func searchRequest(t *testing.T, raw json.RawMessage) *sharkfinv1.SearchMessagesRequest {
	t.Helper()
	return decodeStrict(t, "workfort.sharkfin.v1.SearchMessagesRequest", raw).(*sharkfinv1.SearchMessagesRequest)
}

func TestSearchMessagesPages(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Searches {
		t.Run(c.ID, func(t *testing.T) {
			s, req := v.state(t), searchRequest(t, c.Request)
			limit := req.GetLimit()
			for i, p := range c.Pages {
				if i > 0 && req.GetCursor() == "" {
					t.Fatalf("no page %d", i+1)
				}
				s.apply(t, p.ChangeBefore)
				req.Limit = cmp.Or(p.Limit, limit)
				ids, next, status := v.search(s, &c.Caller, req)
				if status != 200 || !slices.Equal(ids, p.IDs) {
					t.Errorf("page %d: status %d and %v, want %v", i+1, status, ids, p.IDs)
				}
				req.Cursor = next
			}
			if req.GetCursor() != "" {
				t.Error("there is another page")
			}
		})
	}
}

func TestSearchMessagesCursors(t *testing.T) {
	v := loadSearchVectors(t)
	for _, c := range v.Cursors {
		t.Run(c.ID, func(t *testing.T) {
			s, req := v.state(t), searchRequest(t, c.Request)
			s.apply(t, c.ChangeFirst)
			req.Cursor = c.Cursor
			if c.IssuedTo != nil {
				_, next, status := v.search(s, &c.IssuedTo.Caller, searchRequest(t, c.IssuedTo.Request))
				if status != 200 || next == "" {
					t.Fatalf("status %d and the cursor %q on the first page", status, next)
				}
				req.Cursor = tamperSearchCursor(t, next, c.Tamper)
			}
			s.apply(t, c.ChangeBefore)
			if _, _, status := v.search(s, &c.Caller, req); status != c.Status {
				t.Errorf("status %d, want %d", status, c.Status)
			}
		})
	}
}
