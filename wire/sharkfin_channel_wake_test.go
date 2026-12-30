package wire_test

import (
	"cmp"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"maps"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

const (
	wakeMention = "offline_mention"
	wakeChannel = "offline_channel_message"
)

type wakeIdentity struct {
	Username     string   `json:"username"`
	Type         string   `json:"type"`
	External     bool     `json:"external"`
	Deactivated  bool     `json:"deactivated"`
	Online       bool     `json:"online"`
	HoldTarget   string   `json:"hold_target"`
	Capabilities []string `json:"capabilities"`
	HiddenFrom   []string `json:"hidden_from"`
}

type wakeChannelState struct {
	Name     string   `json:"name"`
	Type     string   `json:"type"`
	Public   bool     `json:"public"`
	Members  []string `json:"members"`
	Denied   []string `json:"denied"`
	Archived bool     `json:"archived"`
}

type wakePolicy struct {
	Active      bool     `json:"active"`
	Callers     []string `json:"callers"`
	Targets     []string `json:"targets"`
	Subscribers []string `json:"subscribers"`
}

type wakeOptIn struct {
	Channel   string    `json:"channel"`
	Identity  string    `json:"identity"`
	CreatedAt time.Time `json:"created_at"`
	// generation is never used twice: opting out and in again makes a new one.
	generation int
}

type wakeChange struct {
	Identities map[string]map[string]json.RawMessage `json:"identities"`
	Channels   map[string]map[string]json.RawMessage `json:"channels"`
	Policy     json.RawMessage                       `json:"policy"`
}

type wakePost struct {
	MessageID int64  `json:"message_id,string"`
	Seq       int64  `json:"seq,string"`
	Channel   string `json:"channel"`
	From      string `json:"from"`
	FromType  string `json:"from_type"`
	Body      string `json:"body"`
	Direct    []struct {
		Target string `json:"target"`
		Handle string `json:"handle"`
	} `json:"direct"`
}

type wakeAudit struct {
	Actor    string `json:"actor"`
	Channel  string `json:"channel"`
	Identity string `json:"identity"`
	On       bool   `json:"on"`
}

type wakeEventWant struct {
	Event          string `json:"event"`
	TargetID       string `json:"target_id"`
	ResolvedHandle string `json:"resolved_handle"`
}

type wakeProofOf struct {
	Subscriber string `json:"subscriber"`
	TargetID   string `json:"target_id"`
	MessageID  int64  `json:"message_id,string"`
}

type wakeCheckStep struct {
	Do          string          `json:"do"`
	Change      wakeChange      `json:"change"`
	Post        wakePost        `json:"post"`
	Events      []wakeEventWant `json:"events"`
	MessageID   int64           `json:"message_id,string"`
	Unavailable bool            `json:"unavailable"`
	Caller      string          `json:"caller"`
	Method      string          `json:"method"`
	Path        string          `json:"path"`
	Request     json.RawMessage `json:"request"`
	ProofOf     *wakeProofOf    `json:"proof_of"`
	Status      int             `json:"status"`
	Body        json.RawMessage `json:"body"`
}

type wakeFrame struct {
	ID       string          `json:"id"`
	Event    string          `json:"event"`
	Data     json.RawMessage `json:"data"`
	Accepted bool            `json:"accepted"`
	Started  bool            `json:"started"`
}

type wakeStep struct {
	Change    wakeChange      `json:"change"`
	Caller    string          `json:"caller"`
	Method    string          `json:"method"`
	Path      string          `json:"path"`
	UseCursor bool            `json:"use_cursor"`
	Status    int             `json:"status"`
	Body      json.RawMessage `json:"body"`
	More      bool            `json:"more"`
	Audit     *wakeAudit      `json:"audit"`
}

type wakeVectors struct {
	CacheControl string          `json:"cache_control"`
	CheckCache   string          `json:"check_cache_control"`
	Now          time.Time       `json:"now"`
	Frames       []wakeFrame     `json:"frames"`
	State        json.RawMessage `json:"state"`
	Posts        []struct {
		ID     string          `json:"id"`
		Change wakeChange      `json:"change"`
		OptIns []wakeOptIn     `json:"opt_ins"`
		Post   wakePost        `json:"post"`
		Events []wakeEventWant `json:"events"`
	} `json:"posts"`
	Deduplication []struct {
		ID     string      `json:"id"`
		Frames []wakeFrame `json:"frames"`
	} `json:"deduplication"`
	Live []struct {
		ID    string `json:"id"`
		Steps []struct {
			Do          string `json:"do"`
			MessageID   string `json:"message_id"`
			LastEventID string `json:"last_event_id"`
			Received    bool   `json:"received"`
		} `json:"steps"`
	} `json:"live"`
	Scenarios []struct {
		ID     string      `json:"id"`
		OptIns []wakeOptIn `json:"opt_ins"`
		Steps  []wakeStep  `json:"steps"`
	} `json:"opt_in_scenarios"`
	CheckTarget []struct {
		ID     string          `json:"id"`
		OptIns []wakeOptIn     `json:"opt_ins"`
		Steps  []wakeCheckStep `json:"steps"`
	} `json:"check_target"`
}

func loadWakeVectors(t *testing.T) *wakeVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_channel_wake_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	v := &wakeVectors{}
	if err := json.Unmarshal(raw, v); err != nil {
		t.Fatal(err)
	}
	if len(v.Frames) == 0 || len(v.Posts) == 0 || len(v.Deduplication) == 0 || len(v.Live) == 0 ||
		len(v.Scenarios) == 0 || len(v.CheckTarget) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

// wakeServer is a small model of the rules in wake.proto and
// wake_channel_api.proto.
type wakeServer struct {
	Identities map[string]wakeIdentity     `json:"identities"`
	Channels   map[string]wakeChannelState `json:"channels"`
	Policy     wakePolicy                  `json:"policy"`
	OptIns     []wakeOptIn                 `json:"opt_ins"`
	now        time.Time
	// Stored, like the state above: the key of the proofs, the last generation of
	// an opt-in, and the generation by which a message woke a target.
	key        []byte
	generation int
	deliveries map[wakeDelivery]int
}

type wakeDelivery struct {
	message int64
	target  string
}

func (v *wakeVectors) server(t *testing.T, optIns []wakeOptIn) *wakeServer {
	t.Helper()
	s := &wakeServer{now: v.Now, key: []byte("synthetic key"), deliveries: map[wakeDelivery]int{}}
	if err := json.Unmarshal(v.State, s); err != nil {
		t.Fatal(err)
	}
	s.OptIns = slices.Clone(optIns)
	for i := range s.OptIns {
		s.generation++
		s.OptIns[i].generation = s.generation
	}
	return s
}

// restart returns a new server with what s has stored.
func (s *wakeServer) restart() *wakeServer {
	return &wakeServer{
		Identities: maps.Clone(s.Identities), Channels: maps.Clone(s.Channels), Policy: s.Policy, OptIns: slices.Clone(s.OptIns),
		now: s.now, key: slices.Clone(s.key), generation: s.generation, deliveries: maps.Clone(s.deliveries),
	}
}

func (s *wakeServer) apply(t *testing.T, c wakeChange) {
	t.Helper()
	patchEntries(t, s.Identities, c.Identities)
	patchEntries(t, s.Channels, c.Channels)
	if c.Policy != nil {
		if err := json.Unmarshal(c.Policy, &s.Policy); err != nil {
			t.Fatal(err)
		}
	}
}

func (s *wakeServer) canRead(id, channel string) bool {
	ch, ok := s.Channels[channel]
	return ok && !slices.Contains(ch.Denied, id) && (ch.Public || slices.Contains(ch.Members, id))
}

func isWorkerName(username string) bool {
	return strings.HasPrefix(username, "worker-wi-") || strings.HasPrefix(username, "local-worker-")
}

func (i wakeIdentity) internalAgent() bool { return i.Type == "agent" && !i.External && !i.Deactivated }

func (i wakeIdentity) worker() bool {
	return isWorkerName(i.Username) || strings.HasPrefix(i.HoldTarget, "worker:")
}

func (s *wakeServer) eligible(id, channel string) bool {
	i := s.Identities[id]
	return i.internalAgent() && !i.worker() && s.canRead(id, channel)
}

func (s *wakeServer) optIn(channel, id string) int {
	return slices.IndexFunc(s.OptIns, func(o wakeOptIn) bool { return o.Channel == channel && o.Identity == id })
}

// events returns what Sharkfin sends for a post, by target_id.
func (s *wakeServer) events(p wakePost) []*sharkfinv1.WakeEvent {
	sender, known := s.Identities[p.From]
	ch, ok := s.Channels[p.Channel]
	if !s.Policy.Active || !ok || ch.Archived || !slices.Contains(s.Policy.Callers, p.From) {
		return nil
	}
	out := map[string]*sharkfinv1.WakeEvent{}
	add := func(event, id, handle, body string) {
		t := s.Identities[id]
		if out[id] != nil || id == p.From || t.Deactivated || t.Online || !s.canRead(id, p.Channel) ||
			(len(s.Policy.Targets) > 0 && !slices.Contains(s.Policy.Targets, id)) {
			return
		}
		out[id] = &sharkfinv1.WakeEvent{
			Event: event, Target: t.Username, TargetId: id, TargetType: t.Type, From: sender.Username, FromType: p.FromType,
			Channel: ch.Name, ChannelUuid: p.Channel, ChannelType: ch.Type, Seq: p.Seq, MessageId: p.MessageID,
			Body: body, SentAt: s.now.Format(time.RFC3339),
		}
		if handle != "" {
			out[id].ResolvedHandle = &handle
		}
	}
	for _, m := range p.Direct {
		add(wakeMention, m.Target, m.Handle, p.Body)
	}
	if ch.Type == "dm" {
		for _, id := range ch.Members {
			add(wakeMention, id, "", p.Body)
		}
	} else if known && sender.Type == "user" && p.FromType == "user" && !sender.External && !sender.Deactivated {
		for _, o := range s.OptIns {
			if o.Channel == p.Channel && s.eligible(o.Identity, p.Channel) {
				add(wakeChannel, o.Identity, "", "")
			}
		}
	}
	var events []*sharkfinv1.WakeEvent
	for _, id := range slices.Sorted(maps.Keys(out)) {
		events = append(events, out[id])
	}
	return events
}

// proof is the target_proof of an offline_channel_message for one subscriber. The
// real format is Sharkfin's.
func (s *wakeServer) proof(t *testing.T, subscriber string, r *sharkfinv1.CheckWakeTargetRequest, generation int) string {
	t.Helper()
	bound, err := json.Marshal([]any{
		subscriber, wakeChannel, r.GetChannelUuid(), r.GetTargetId(), r.GetTarget(), r.GetMessageId(), generation,
	})
	if err != nil {
		t.Fatal(err)
	}
	mac := hmac.New(sha256.New, s.key)
	mac.Write(bound)
	return base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

// send records what a post wakes and returns the events for each subscriber.
func (s *wakeServer) send(t *testing.T, p wakePost) map[string][]*sharkfinv1.WakeEvent {
	t.Helper()
	sent := map[string][]*sharkfinv1.WakeEvent{}
	for _, e := range s.events(p) {
		generation := 0
		if e.GetEvent() == wakeChannel {
			generation = s.OptIns[s.optIn(p.Channel, e.GetTargetId())].generation
			s.deliveries[wakeDelivery{p.MessageID, e.GetTargetId()}] = generation
		}
		for _, subscriber := range s.Policy.Subscribers {
			own := proto.CloneOf(e)
			if e.GetEvent() == wakeChannel {
				own.TargetProof = s.proof(t, subscriber, checkRequest(e), generation)
			}
			sent[subscriber] = append(sent[subscriber], own)
		}
	}
	return sent
}

// checkRequest is what a subscriber sends before it acts on e.
func checkRequest(e *sharkfinv1.WakeEvent) *sharkfinv1.CheckWakeTargetRequest {
	return &sharkfinv1.CheckWakeTargetRequest{
		ChannelUuid: e.GetChannelUuid(), TargetId: e.GetTargetId(), Target: e.GetTarget(), MessageId: e.GetMessageId(),
		TargetProof: e.GetTargetProof(),
	}
}

// checkTarget answers POST /api/v1/wake/check-target.
func (s *wakeServer) checkTarget(t *testing.T, caller string, body []byte, unavailable bool) (int, *sharkfinv1.CheckWakeTargetResponse) {
	t.Helper()
	if _, signedIn := s.Identities[caller]; !signedIn {
		return 401, nil
	}
	if !slices.Contains(s.Policy.Subscribers, caller) {
		return 403, nil
	}
	r := &sharkfinv1.CheckWakeTargetRequest{}
	if wire.Unmarshal(body, r) != nil || r.GetChannelUuid() == "" || r.GetTargetId() == "" || r.GetTarget() == "" || r.GetMessageId() <= 0 {
		return 400, nil
	}
	if unavailable {
		return 503, nil
	}
	generation, delivered := s.deliveries[wakeDelivery{r.GetMessageId(), r.GetTargetId()}]
	optIn := s.optIn(r.GetChannelUuid(), r.GetTargetId())
	eligible := delivered && optIn >= 0 && s.OptIns[optIn].generation == generation &&
		hmac.Equal([]byte(r.GetTargetProof()), []byte(s.proof(t, caller, r, generation))) &&
		s.Identities[r.GetTargetId()].Username == r.GetTarget() &&
		s.eligible(r.GetTargetId(), r.GetChannelUuid()) &&
		!s.Channels[r.GetChannelUuid()].Archived &&
		s.Policy.Active && (len(s.Policy.Targets) == 0 || slices.Contains(s.Policy.Targets, r.GetTargetId()))
	return 200, &sharkfinv1.CheckWakeTargetResponse{Eligible: &eligible}
}

// acceptWakeFrame is what a subscriber checks before it acts on a frame. It
// returns nil for one that it drops or ignores.
func acceptWakeFrame(event string, data []byte) *sharkfinv1.WakeEvent {
	e := &sharkfinv1.WakeEvent{}
	if err := wire.Unmarshal(data, e); err != nil {
		return nil
	}
	if event != wakeChannel && e.GetEvent() != wakeChannel {
		if event != wakeMention {
			return nil
		}
		return e
	}
	if e.GetEvent() != event || e.GetMessageId() <= 0 || e.GetSeq() <= 0 ||
		e.GetTarget() == "" || e.GetTargetId() == "" || e.GetChannelUuid() == "" ||
		e.GetTargetType() != "agent" || e.GetFromType() != "user" || e.GetChannelType() != "channel" ||
		e.GetResolvedHandle() != "" || e.GetBody() != "" || e.GetTargetProof() == "" || isWorkerName(e.GetTarget()) {
		return nil
	}
	return e
}

func TestChannelWakeFrames(t *testing.T) {
	for _, f := range loadWakeVectors(t).Frames {
		t.Run(f.ID, func(t *testing.T) {
			e := acceptWakeFrame(f.Event, f.Data)
			if (e != nil) != f.Accepted {
				t.Fatalf("accepted %v, want %v", e != nil, f.Accepted)
			}
			if e == nil {
				return
			}
			checkBinary(t, e)
		})
	}
}

func TestChannelWakePosts(t *testing.T) {
	v := loadWakeVectors(t)
	for _, c := range v.Posts {
		t.Run(c.ID, func(t *testing.T) {
			s := v.server(t, c.OptIns)
			s.apply(t, c.Change)
			checkSent(t, s.send(t, c.Post)["id-flow"], c.Events)
		})
	}
}

// checkSent compares the events that one subscriber gets for a post.
func checkSent(t *testing.T, events []*sharkfinv1.WakeEvent, wants []wakeEventWant) {
	t.Helper()
	if len(events) != len(wants) {
		t.Fatalf("sends %v, want %v", events, wants)
	}
	for i, e := range events {
		want := wants[i]
		if e.GetEvent() != want.Event || e.GetTargetId() != want.TargetID || e.GetResolvedHandle() != want.ResolvedHandle {
			t.Errorf("sends %v, want %v", e, want)
		}
		if (e.GetBody() == "") != (want.Event == wakeChannel) {
			t.Errorf("%s with the body %q", want.Event, e.GetBody())
		}
		raw, err := wire.Marshal(e)
		if err != nil {
			t.Fatal(err)
		}
		if strings.Contains(string(raw), `"target_proof"`) != (want.Event == wakeChannel) {
			t.Errorf("only %s has a proof: %s", wakeChannel, raw)
		}
		if acceptWakeFrame(e.GetEvent(), raw) == nil {
			t.Errorf("a subscriber drops %s", raw)
		}
	}
}

// withProof sets target_proof in a request to the one that was sent.
func (o wakeProofOf) withProof(t *testing.T, request json.RawMessage, sent map[string][]*sharkfinv1.WakeEvent) json.RawMessage {
	t.Helper()
	i := slices.IndexFunc(sent[o.Subscriber], func(e *sharkfinv1.WakeEvent) bool {
		return e.GetTargetId() == o.TargetID && e.GetMessageId() == o.MessageID && e.GetTargetProof() != ""
	})
	if i < 0 {
		t.Fatalf("no proof was sent for %v", o)
	}
	fields := map[string]any{}
	if err := json.Unmarshal(request, &fields); err != nil {
		t.Fatal(err)
	}
	fields["target_proof"] = sent[o.Subscriber][i].GetTargetProof()
	raw, err := json.Marshal(fields)
	if err != nil {
		t.Fatal(err)
	}
	return raw
}

func TestCheckWakeTarget(t *testing.T) {
	v := loadWakeVectors(t)
	if v.CheckCache != "no-store" {
		t.Errorf("Cache-Control %q", v.CheckCache)
	}
	for _, c := range v.CheckTarget {
		t.Run(c.ID, func(t *testing.T) {
			s := v.server(t, c.OptIns)
			sent := map[string][]*sharkfinv1.WakeEvent{}
			for i, step := range c.Steps {
				s.apply(t, step.Change)
				switch step.Do {
				case "post":
					events := s.send(t, step.Post)
					for _, subscriber := range s.Policy.Subscribers {
						checkSent(t, events[subscriber], step.Events)
						sent[subscriber] = append(sent[subscriber], events[subscriber]...)
					}
				case "request":
					if status, _, _ := s.serve(t, step.Caller, step.Method, step.Path); status != step.Status {
						t.Fatalf("step %d: status %d, want %d", i+1, status, step.Status)
					}
				case "prune":
					maps.DeleteFunc(s.deliveries, func(d wakeDelivery, _ int) bool { return d.message == step.MessageID })
				case "restart":
					s = s.restart()
				case "check":
					request := step.Request
					if step.ProofOf != nil {
						request = step.ProofOf.withProof(t, request, sent)
					}
					before := s.restart()
					status, res := s.checkTarget(t, step.Caller, request, step.Unavailable)
					if status != step.Status || (res != nil) != (step.Body != nil) {
						t.Fatalf("step %d: answers %d %v, want %d %s", i+1, status, res, step.Status, step.Body)
					}
					if !reflect.DeepEqual(before, s) {
						t.Errorf("step %d: the check changed something", i+1)
					}
					if res != nil {
						checkBinary(t, res)
						checkWire(t, res, step.Body)
					}
				default:
					t.Fatalf("step %d: unknown %q", i+1, step.Do)
				}
			}
		})
	}
}

// Only an explicit true is a yes, and false is always written.
func TestCheckWakeTargetResponse(t *testing.T) {
	for _, eligible := range []bool{true, false} {
		checkWire(t, &sharkfinv1.CheckWakeTargetResponse{Eligible: &eligible}, json.RawMessage(`{"eligible":`+strconv.FormatBool(eligible)+`}`))
	}
	missing := &sharkfinv1.CheckWakeTargetResponse{}
	if err := wire.Unmarshal([]byte(`{}`), missing); err != nil {
		t.Fatal(err)
	}
	if missing.Eligible != nil || missing.GetEligible() {
		t.Errorf("a missing eligible reads as %v", missing)
	}
}

func TestChannelWakeDeduplication(t *testing.T) {
	type key struct {
		message int64
		target  string
	}
	for _, c := range loadWakeVectors(t).Deduplication {
		t.Run(c.ID, func(t *testing.T) {
			seen := map[key]bool{}
			for i, f := range c.Frames {
				e := acceptWakeFrame(f.Event, f.Data)
				k := key{e.GetMessageId(), e.GetTargetId()}
				started := e != nil && !seen[k]
				if e != nil {
					seen[k] = true
				}
				if started != f.Started {
					t.Errorf("frame %d: started %v, want %v", i+1, started, f.Started)
				}
			}
		})
	}
}

func TestChannelWakeIsLiveOnly(t *testing.T) {
	for _, c := range loadWakeVectors(t).Live {
		t.Run(c.ID, func(t *testing.T) {
			connected := false
			for i, step := range c.Steps {
				switch step.Do {
				case "connect": // last_event_id brings nothing back
					connected = true
				case "disconnect":
					connected = false
				case "post":
					if step.Received != connected {
						t.Errorf("step %d: message %s received %v, want %v", i+1, step.MessageID, connected, step.Received)
					}
				default:
					t.Fatalf("step %d: unknown %q", i+1, step.Do)
				}
			}
		})
	}
}

var uuidForm = regexp.MustCompile(`^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$`)

// channel resolves a path segment to a channel that the caller can read.
func (s *wakeServer) channel(caller, ref string) (string, bool) {
	for id, ch := range s.Channels {
		if (id == ref || (!uuidForm.MatchString(ref) && ch.Name == ref)) && s.canRead(caller, id) {
			return id, true
		}
	}
	return "", false
}

func (s *wakeServer) byName(username string) (string, bool) {
	for id, i := range s.Identities {
		if i.Username == username {
			return id, true
		}
	}
	return "", false
}

func (s *wakeServer) turnOn(actor, channel, id string) (wakeOptIn, *wakeAudit) {
	if i := s.optIn(channel, id); i >= 0 {
		return s.OptIns[i], nil
	}
	s.generation++
	o := wakeOptIn{channel, id, s.now, s.generation}
	s.OptIns = append(s.OptIns, o)
	return o, &wakeAudit{actor, channel, id, true}
}

func (s *wakeServer) turnOff(actor, channel, id string) *wakeAudit {
	i := s.optIn(channel, id)
	if i < 0 {
		return nil
	}
	s.OptIns = slices.Delete(s.OptIns, i, i+1)
	return &wakeAudit{actor, channel, id, false}
}

func (s *wakeServer) wakeChannel(o wakeOptIn) *sharkfinv1.WakeChannel {
	ch := s.Channels[o.Channel]
	return &sharkfinv1.WakeChannel{
		ChannelUuid: o.Channel, Channel: ch.Name, Archived: ch.Archived, CreatedAt: timestamppb.New(o.CreatedAt),
	}
}

func (s *wakeServer) wakeAgent(o wakeOptIn) *sharkfinv1.WakeAgent {
	return &sharkfinv1.WakeAgent{
		IdentityId: o.Identity, Username: s.Identities[o.Identity].Username,
		Eligible: s.eligible(o.Identity, o.Channel), CreatedAt: timestamppb.New(o.CreatedAt),
	}
}

// page returns one page of the opt-ins that show keeps. scope is what a cursor is
// bound to, and id breaks ties.
func (s *wakeServer) page(scope string, query url.Values, id func(wakeOptIn) string, show func(wakeOptIn) bool) (page []wakeOptIn, next string, ok bool) {
	limit := 0
	for name, values := range query {
		switch {
		case name == "limit":
			n, err := strconv.Atoi(values[0])
			if err != nil || n < 0 || n > 200 {
				return nil, "", false
			}
			limit = n
		case name != "cursor":
			return nil, "", false
		}
	}
	key := func(o wakeOptIn) string { return o.CreatedAt.Format(time.RFC3339) + " " + id(o) }
	after := ""
	if cursor := query.Get("cursor"); cursor != "" {
		if after, ok = strings.CutPrefix(cursor, scope+" "); !ok {
			return nil, "", false
		}
	}
	list := slices.DeleteFunc(slices.Clone(s.OptIns), func(o wakeOptIn) bool { return !show(o) || key(o) <= after })
	slices.SortFunc(list, func(a, b wakeOptIn) int { return strings.Compare(key(a), key(b)) })
	if limit = cmp.Or(limit, 50); len(list) > limit {
		list = list[:limit]
		next = scope + " " + key(list[limit-1])
	}
	return list, next, true
}

// serve answers one request, with nil for an answer without a message.
func (s *wakeServer) serve(t *testing.T, caller, method, target string) (int, proto.Message, *wakeAudit) {
	t.Helper()
	u, err := url.Parse(target)
	if err != nil {
		t.Fatal(err)
	}
	who, signedIn := s.Identities[caller]
	if !signedIn {
		return 401, nil, nil
	}
	parts := strings.Split(strings.TrimPrefix(u.Path, "/api/v1/"), "/")
	if parts[0] == "me" {
		if len(parts) == 2 {
			if !who.internalAgent() {
				return 403, nil, nil
			}
			list, next, ok := s.page("me "+caller, u.Query(), func(o wakeOptIn) string { return o.Channel },
				func(o wakeOptIn) bool { return o.Identity == caller && s.canRead(caller, o.Channel) })
			if !ok {
				return 400, nil, nil
			}
			res := &sharkfinv1.ListWakeChannelsResponse{NextCursor: next}
			for _, o := range list {
				res.Channels = append(res.Channels, s.wakeChannel(o))
			}
			return 200, res, nil
		}
		channel, readable := s.channel(caller, parts[2])
		if method == "DELETE" {
			if uuidForm.MatchString(parts[2]) {
				channel = parts[2]
			} else if !readable {
				return 404, nil, nil
			}
			return 204, nil, s.turnOff(caller, channel, caller)
		}
		switch ch := s.Channels[channel]; {
		case !who.internalAgent() || who.worker():
			return 403, nil, nil
		case !readable:
			return 404, nil, nil
		case ch.Type == "dm" || ch.Archived:
			return 400, nil, nil
		}
		o, audit := s.turnOn(caller, channel, caller)
		return 200, s.wakeChannel(o), audit
	}

	channel, readable := s.channel(caller, parts[1])
	if !readable {
		return 404, nil, nil
	}
	if !slices.Contains(who.Capabilities, "sharkfin:policy:delegate") && !slices.Contains(who.Capabilities, "manage_roles") {
		return 403, nil, nil
	}
	if len(parts) == 3 {
		list, next, ok := s.page("channel "+channel+" "+caller, u.Query(), func(o wakeOptIn) string { return o.Identity },
			func(o wakeOptIn) bool {
				return o.Channel == channel && !slices.Contains(s.Identities[o.Identity].HiddenFrom, caller)
			})
		if !ok {
			return 400, nil, nil
		}
		res := &sharkfinv1.ListWakeAgentsResponse{NextCursor: next}
		for _, o := range list {
			res.Agents = append(res.Agents, s.wakeAgent(o))
		}
		return 200, res, nil
	}
	id, known := s.byName(parts[3])
	if method == "DELETE" {
		return 204, nil, s.turnOff(caller, channel, id)
	}
	switch ch := s.Channels[channel]; {
	case ch.Type == "dm" || ch.Archived:
		return 400, nil, nil
	case !known || slices.Contains(s.Identities[id].HiddenFrom, caller):
		return 404, nil, nil
	case !s.eligible(id, channel):
		return 400, nil, nil
	}
	o, audit := s.turnOn(caller, channel, id)
	return 200, s.wakeAgent(o), audit
}

func TestChannelWakeOptIns(t *testing.T) {
	v := loadWakeVectors(t)
	if v.CacheControl != "private, no-store" {
		t.Errorf("Cache-Control %q", v.CacheControl)
	}
	for _, c := range v.Scenarios {
		t.Run(c.ID, func(t *testing.T) {
			s := v.server(t, c.OptIns)
			cursor := ""
			for i, step := range c.Steps {
				s.apply(t, step.Change)
				before := slices.Clone(s.OptIns)
				target := step.Path
				if step.UseCursor {
					sep := "?"
					if strings.Contains(target, "?") {
						sep = "&"
					}
					target += sep + "cursor=" + url.QueryEscape(cursor)
				}
				status, res, audit := s.serve(t, step.Caller, step.Method, target)
				if status != step.Status {
					t.Fatalf("step %d: status %d, want %d", i+1, status, step.Status)
				}
				if !reflect.DeepEqual(audit, step.Audit) {
					t.Errorf("step %d: records %v, want %v", i+1, audit, step.Audit)
				}
				if (audit == nil) != reflect.DeepEqual(before, s.OptIns) {
					t.Errorf("step %d: the audit log doesn't match the change", i+1)
				}
				if (res != nil) != (step.Body != nil) {
					t.Fatalf("step %d: answers %v, want %s", i+1, res, step.Body)
				}
				if res == nil {
					continue
				}
				checkBinary(t, res)
				next := ""
				switch m := res.(type) {
				case *sharkfinv1.ListWakeChannelsResponse:
					next, m.NextCursor = m.NextCursor, ""
				case *sharkfinv1.ListWakeAgentsResponse:
					next, m.NextCursor = m.NextCursor, ""
				}
				if (next != "") != step.More {
					t.Errorf("step %d: next_cursor %q, want one: %v", i+1, next, step.More)
				}
				if next != "" {
					cursor = next
				}
				checkWire(t, res, step.Body)
			}
		})
	}
}

func TestChannelWakeFields(t *testing.T) {
	checkFieldNames(t, &sharkfinv1.WakeEvent{}, "event", "target", "target_id", "target_type", "resolved_handle", "from",
		"from_type", "channel", "channel_uuid", "channel_type", "seq", "message_id", "body", "sent_at", "target_proof")
	checkFieldNames(t, &sharkfinv1.CheckWakeTargetRequest{}, "channel_uuid", "target_id", "target", "message_id", "target_proof")
	checkFieldNames(t, &sharkfinv1.CheckWakeTargetResponse{}, "eligible")
	for _, m := range []proto.Message{&sharkfinv1.WakeEvent{}, &sharkfinv1.CheckWakeTargetRequest{}} {
		f := m.ProtoReflect().Descriptor().Fields().ByName("target_proof")
		if !f.Options().(*descriptorpb.FieldOptions).GetDebugRedact() {
			t.Errorf("%s isn't marked debug_redact", f.FullName())
		}
	}
	checkFieldNames(t, &sharkfinv1.WakeChannel{}, "channel_uuid", "channel", "archived", "created_at")
	checkFieldNames(t, &sharkfinv1.WakeAgent{}, "identity_id", "username", "eligible", "created_at")
	for _, m := range []proto.Message{&sharkfinv1.ListWakeChannelsRequest{}, &sharkfinv1.ListWakeAgentsRequest{}} {
		checkFieldNames(t, m, "limit", "cursor")
	}
	checkFieldNames(t, &sharkfinv1.ListWakeChannelsResponse{}, "channels", "next_cursor")
	checkFieldNames(t, &sharkfinv1.ListWakeAgentsResponse{}, "agents", "next_cursor")
}
