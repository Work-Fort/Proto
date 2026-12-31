package wire_test

import (
	"encoding/json"
	"math"
	"net/url"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protodesc"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/dynamicpb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

type completionVectors struct {
	Paths []struct {
		Path                string `json:"path"`
		CompletionsEndpoint bool   `json:"completions_endpoint"`
		Route               bool   `json:"route"`
	} `json:"paths"`
	Requests []struct {
		ID       string `json:"id"`
		Q        string `json:"q"`
		Repeat   int    `json:"repeat"`
		Limit    int    `json:"limit"`
		Accepted bool   `json:"accepted"`
	} `json:"requests"`
	Manifests []struct {
		ID         string          `json:"id"`
		Manifest   json.RawMessage `json:"manifest"`
		Kept       []string        `json:"kept"`
		Completing []string        `json:"completing"`
	} `json:"manifests"`
	Completions []struct {
		ID       string          `json:"id"`
		Response json.RawMessage `json:"response"`
		Written  json.RawMessage `json:"written"`
		Shown    []string        `json:"shown"`
		Tones    []string        `json:"tones"`
		Opens    *string         `json:"opens"`
	} `json:"completions"`
	Answers []struct {
		ID      string          `json:"id"`
		Answer  json.RawMessage `json:"answer"`
		Written json.RawMessage `json:"written"`
		Shows   string          `json:"shows"`
		Tones   []string        `json:"tones"`
	} `json:"answers"`
}

func loadCompletionVectors(t *testing.T) completionVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/command_completions_and_summary.json")
	if err != nil {
		t.Fatal(err)
	}
	var v completionVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Paths) == 0 || len(v.Requests) == 0 || len(v.Manifests) == 0 || len(v.Completions) == 0 || len(v.Answers) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// The functions below are a reader as command.proto documents it.

func safeRoute(route string) bool {
	path, _, _ := strings.Cut(route, "#")
	path, _, _ = strings.Cut(path, "?")
	decoded, err := url.PathUnescape(path)
	if err != nil || !strings.HasPrefix(path, "/") || strings.Contains(route, `\`) || strings.Contains(route, "{arg}") {
		return false
	}
	if strings.Contains(decoded, "//") || strings.Contains(decoded, `\`) {
		return false
	}
	segments := strings.Split(decoded, "/")
	return !slices.Contains(segments, ".") && !slices.Contains(segments, "..")
}

func safeCompletionsEndpoint(path string) bool {
	return safeRoute(path) && !strings.ContainsAny(path, "?#")
}

func shownTone(tone string) string {
	if slices.Contains([]string{"info", "success", "warning", "danger"}, tone) {
		return tone
	}
	return "neutral"
}

func usableCompletions(r *commonv1.SlashCommandCompletionsResponse) []*commonv1.SlashCommandCompletion {
	items := r.GetItems()
	if len(items) > 15 {
		items = items[:15]
	}
	var out []*commonv1.SlashCommandCompletion
	for _, it := range items {
		if it.GetId() != "" && (it.GetRoute() == "" || safeRoute(it.GetRoute())) {
			out = append(out, it)
		}
	}
	return out
}

func validPercent(p *float64) bool {
	return p == nil || !math.IsNaN(*p) && *p >= 0 && *p <= 100
}

func validSummary(s *commonv1.SlashCommandSummary) bool {
	if len(s.GetGroups()) == 0 || s.GetRoute() != "" && !safeRoute(s.GetRoute()) {
		return false
	}
	for _, g := range s.GetGroups() {
		for _, m := range g.GetMeters() {
			if !validPercent(m.Percent) || !validPercent(m.TargetPercent) {
				return false
			}
		}
	}
	return true
}

// readAnswer decodes an answer, without its summary if that is what doesn't
// decode.
func readAnswer(raw []byte) (*commonv1.SlashCommandAnswer, error) {
	a := &commonv1.SlashCommandAnswer{}
	if wire.Unmarshal(raw, a) == nil {
		return a, nil
	}
	var fields map[string]json.RawMessage
	if err := json.Unmarshal(raw, &fields); err != nil {
		return nil, err
	}
	delete(fields, "summary")
	raw, err := json.Marshal(fields)
	if err != nil {
		return nil, err
	}
	a = &commonv1.SlashCommandAnswer{}
	return a, wire.Unmarshal(raw, a)
}

// checkWritten checks that msg is written as want, and survives a binary trip.
func checkWritten(t *testing.T, msg proto.Message, want json.RawMessage) {
	t.Helper()
	if m := decodeStrict(t, string(msg.ProtoReflect().Descriptor().FullName()), want); !hasNaN(want) && !proto.Equal(m, msg) {
		t.Errorf("got %v, want %v", msg, m)
	}
	checkBinary(t, msg)
}

// hasNaN reports whether raw has a NaN, which some comparisons treat as
// different from itself.
func hasNaN(raw json.RawMessage) bool { return strings.Contains(string(raw), `"NaN"`) }

// withoutFields is an empty message of msg's type as it was before it had the
// named fields.
func withoutFields(t *testing.T, msg proto.Message, names ...string) proto.Message {
	t.Helper()
	desc := msg.ProtoReflect().Descriptor()
	file := protodesc.ToFileDescriptorProto(desc.ParentFile())
	for _, m := range file.GetMessageType() {
		if m.GetName() != string(desc.Name()) {
			continue
		}
		before := len(m.Field)
		m.Field = slices.DeleteFunc(m.Field, func(f *descriptorpb.FieldDescriptorProto) bool {
			return slices.Contains(names, f.GetName())
		})
		if before-len(m.Field) != len(names) {
			t.Fatalf("%s lacks some of %v", desc.FullName(), names)
		}
		// Explicit presence is a synthetic oneof per field, the last ones first
		// to go: every field removed here is the last of its message.
		used := 0
		for _, f := range m.Field {
			if f.OneofIndex != nil {
				used = max(used, int(f.GetOneofIndex())+1)
			}
		}
		m.OneofDecl = m.OneofDecl[:used]
	}
	old, err := protodesc.NewFile(file, protoregistry.GlobalFiles)
	if err != nil {
		t.Fatal(err)
	}
	return dynamicpb.NewMessage(old.Messages().ByName(desc.Name()))
}

func TestCompletionPaths(t *testing.T) {
	for _, v := range loadCompletionVectors(t).Paths {
		if got := safeCompletionsEndpoint(v.Path); got != v.CompletionsEndpoint {
			t.Errorf("completions_endpoint %q: %v", v.Path, got)
		}
		if got := safeRoute(v.Path); got != v.Route {
			t.Errorf("route %q: %v", v.Path, got)
		}
	}
}

func TestCompletionRequests(t *testing.T) {
	for _, v := range loadCompletionVectors(t).Requests {
		q := strings.Repeat(v.Q, v.Repeat)
		if got := len(q) <= 256 && v.Limit >= 1 && v.Limit <= 15; got != v.Accepted {
			t.Errorf("%s: accepted %v", v.ID, got)
		}
	}
}

func TestCompletionManifests(t *testing.T) {
	for _, v := range loadCompletionVectors(t).Manifests {
		t.Run(v.ID, func(t *testing.T) {
			m := &commonv1.SlashCommandManifest{}
			if err := wire.Unmarshal(v.Manifest, m); err != nil {
				t.Fatal(err)
			}
			checkWritten(t, m, v.Manifest)
			kept, completing := []string{}, []string{}
			for _, c := range m.GetCommands() {
				if c.CompletionsEndpoint != nil && !safeCompletionsEndpoint(c.GetCompletionsEndpoint()) {
					continue
				}
				kept = append(kept, c.GetName())
				if c.CompletionsEndpoint != nil {
					completing = append(completing, c.GetName())
				}
			}
			if !slices.Equal(kept, v.Kept) || !slices.Equal(completing, v.Completing) {
				t.Errorf("kept %v, completing %v", kept, completing)
			}
		})
	}
}

func TestCompletions(t *testing.T) {
	for _, v := range loadCompletionVectors(t).Completions {
		t.Run(v.ID, func(t *testing.T) {
			r := &commonv1.SlashCommandCompletionsResponse{}
			if err := wire.Unmarshal(v.Response, r); err != nil {
				t.Fatal(err)
			}
			written := v.Written
			if written == nil {
				written = v.Response
			}
			checkWritten(t, r, written)
			ids, tones := []string{}, []string{}
			var opens *string
			for i, it := range usableCompletions(r) {
				ids = append(ids, it.GetId())
				tones = append(tones, shownTone(it.GetTone()))
				if i == 0 {
					route := it.GetRoute()
					if route == "" {
						route = "/prs/" + url.PathEscape(it.GetId())
					}
					opens = &route
				}
			}
			if !slices.Equal(ids, v.Shown) || !slices.Equal(tones, v.Tones) {
				t.Errorf("shows %v with tones %v", ids, tones)
			}
			if !reflect.DeepEqual(opens, v.Opens) {
				t.Errorf("opens %v, want %v", opens, v.Opens)
			}
		})
	}
}

func TestCommandSummaries(t *testing.T) {
	for _, v := range loadCompletionVectors(t).Answers {
		t.Run(v.ID, func(t *testing.T) {
			a, err := readAnswer(v.Answer)
			if err != nil {
				t.Fatal(err)
			}
			written := v.Written
			if written == nil {
				written = v.Answer
			}
			checkWritten(t, a, written)
			shows := "markdown"
			var tones []string
			switch {
			case a.Body == nil:
				shows = "nothing"
			case validSummary(a.GetSummary()):
				shows = "summary"
				for _, g := range a.GetSummary().GetGroups() {
					for _, m := range g.GetMeters() {
						tones = append(tones, shownTone(m.GetTone()))
					}
				}
			}
			if shows != v.Shows || !slices.Equal(tones, v.Tones) {
				t.Errorf("shows %s with tones %v", shows, tones)
			}
		})
	}
}

// TestCommandMeterKeepsZero checks that a writer's 0 differs from no value.
func TestCommandMeterKeepsZero(t *testing.T) {
	for _, tc := range []struct {
		percent *float64
		want    string
	}{
		{proto.Float64(0), `{"label":"Weekly","percent":0}`},
		{nil, `{"label":"Weekly"}`},
	} {
		out, err := wire.Marshal(&commonv1.SlashCommandMeter{Label: "Weekly", Percent: tc.percent})
		if err != nil || string(out) != tc.want {
			t.Errorf("got %s, %v, want %s", out, err, tc.want)
		}
	}
}

// TestCommandMeterState checks that state and target_hint are written when set
// and left out otherwise, each on its own.
func TestCommandMeterState(t *testing.T) {
	for _, tc := range []struct {
		meter *commonv1.SlashCommandMeter
		want  string
	}{
		{
			&commonv1.SlashCommandMeter{Label: "Weekly", State: "Over pace", TargetHint: "14 points over pace"},
			`{"label":"Weekly","state":"Over pace","target_hint":"14 points over pace"}`,
		},
		{&commonv1.SlashCommandMeter{Label: "Weekly", State: "On pace"}, `{"label":"Weekly","state":"On pace"}`},
		{&commonv1.SlashCommandMeter{Label: "Weekly", TargetHint: "On target"}, `{"label":"Weekly","target_hint":"On target"}`},
		{&commonv1.SlashCommandMeter{Label: "Weekly"}, `{"label":"Weekly"}`},
	} {
		out, err := wire.Marshal(tc.meter)
		if err != nil || string(out) != tc.want {
			t.Errorf("got %s, %v, want %s", out, err, tc.want)
		}
		checkWritten(t, tc.meter, json.RawMessage(tc.want))
	}
}

// TestCommandsOldReader reads new messages with the types from before the
// fields: the command and the Markdown answer still work.
func TestCommandsOldReader(t *testing.T) {
	for _, tc := range []struct {
		msg        proto.Message
		fields     []string
		body, want string
	}{
		{
			&commonv1.SlashCommand{}, []string{"completions_endpoint"},
			`{"name":"pr","completions_endpoint":"/v1/completions/prs","action":{"kind":"navigate","route":"/prs/{arg}"}}`,
			`{"name":"pr","action":{"kind":"navigate","route":"/prs/{arg}"}}`,
		},
		{
			&commonv1.SlashCommandAnswer{}, []string{"summary"},
			`{"body":"42%","shareable":false,"summary":{"groups":[{"title":"Plan"}]}}`,
			`{"body":"42%","shareable":false}`,
		},
		{
			&commonv1.SlashCommandMeter{}, []string{"state", "target_hint"},
			`{"label":"Weekly","percent":74,"tone":"warning","state":"Over pace","target_hint":"14 points over pace"}`,
			`{"label":"Weekly","percent":74,"tone":"warning"}`,
		},
	} {
		old := withoutFields(t, tc.msg, tc.fields...)
		if err := wire.Unmarshal([]byte(tc.body), old); err != nil {
			t.Fatal(err)
		}
		if out, err := wire.Marshal(old); err != nil || string(out) != tc.want {
			t.Errorf("got %s, %v, want %s", out, err, tc.want)
		}
	}
}
