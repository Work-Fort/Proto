package wire_test

import (
	"bytes"
	"encoding/json"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
)

type templateExportVectors struct {
	MaxBundleBytes int `json:"max_bundle_bytes"`
	MaxExcerpt     int `json:"max_excerpt_characters"`
	Fort           struct {
		IDs       []string
		Names     []string
		WorkItems []string `json:"work_items"`
	}
	Requests []struct {
		ID     string
		Body   json.RawMessage
		Status int
		Code   string
	}
	Responses []struct {
		ID   string
		Body json.RawMessage
	}
}

func loadTemplateExportVectors(t *testing.T) templateExportVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/flow_template_export_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v templateExportVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Responses) == 0 || len(v.Fort.IDs) == 0 || len(v.Fort.Names) == 0 || len(v.Fort.WorkItems) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func (v templateExportVectors) response(t *testing.T, id string) *flowv1.ExportTemplateResponse {
	t.Helper()
	for _, x := range v.Responses {
		if x.ID == id {
			return decodeStrict(t, "workfort.flow.v1.ExportTemplateResponse", x.Body).(*flowv1.ExportTemplateResponse)
		}
	}
	t.Fatalf("no response %s", id)
	return nil
}

var (
	locationPartRE = regexp.MustCompile(`[^.\[\]]+`)
	// fixedValueRE matches where a value has a fixed meaning, which no replacement changes.
	fixedValueRE = regexp.MustCompile(`(^|[._])(key|slot|step|kind|type|action|transition|on|mode|item|from|to|fields?|view)$|(_slots|views|fields|_columns|_steps)\[\d+\]$`)
)

func bundleDoc(t *testing.T, canonical string) any {
	t.Helper()
	dec := json.NewDecoder(strings.NewReader(canonical))
	dec.UseNumber()
	var doc any
	if err := dec.Decode(&doc); err != nil {
		t.Fatal(err)
	}
	return doc
}

// textAt is the string at a location such as "steps[0].timed_wake.prompt", with the path to
// it for setPath.
func textAt(doc any, location string) (string, []any, bool) {
	var path []any
	for _, part := range locationPartRE.FindAllString(location, -1) {
		switch at := doc.(type) {
		case map[string]any:
			doc = at[part]
			path = append(path, part)
		case []any:
			n := json.Number(part)
			i, err := n.Int64()
			if err != nil || i < 0 || int(i) >= len(at) {
				return "", nil, false
			}
			doc = at[i]
			path = append(path, n)
		default:
			return "", nil, false
		}
	}
	s, ok := doc.(string)
	return s, path, ok
}

// replaceTexts applies replacements as template_export.proto says. It returns false if one
// doesn't fit.
func replaceTexts(t *testing.T, canonical string, replacements []*flowv1.ExportTextReplacement, reserved []string) (string, bool) {
	t.Helper()
	doc := bundleDoc(t, canonical)
	for _, r := range replacements {
		text, path, ok := textAt(doc, r.Location)
		if !ok || r.MatchedText == "" || fixedValueRE.MatchString(r.Location) || !strings.Contains(text, r.MatchedText) {
			return "", false
		}
		doc = setPath(doc, path, strings.ReplaceAll(text, r.MatchedText, r.Replacement))
	}
	var out strings.Builder
	writeJCS(t, &out, doc)
	return out.String(), len(bundleProblems(decodeBundle(t, out.String()), reserved)) == 0
}

func TestExportTemplateRequests(t *testing.T) {
	v := loadTemplateExportVectors(t)
	reserved := loadTemplateImportVectors(t).ReservedFields
	for _, x := range v.Requests {
		t.Run(x.ID, func(t *testing.T) {
			var r flowv1.ExportTemplateRequest
			status, code := 200, ""
			if err := protojson.Unmarshal(x.Body, &r); err != nil { // refuses unknown keys
				status, code = 422, "invalid_request"
			} else {
				decodeStrict(t, "workfort.flow.v1.ExportTemplateRequest", x.Body)
				checkBinary(t, &r)
				source := "template-only"
				if r.GetIncludeStarterRules() {
					source = "with-rules"
				}
				_, fits := replaceTexts(t, v.response(t, source).CanonicalBundle, r.Replacements, reserved)
				switch {
				case r.InstanceId != nil && r.GetInstanceId() == "", r.GetIncludeStarterRules() && r.InstanceId == nil:
					status, code = 422, "invalid_request"
				case r.InstanceId != nil && r.GetInstanceId() != "ins_releases":
					status, code = 404, "instance_not_found"
				case !fits:
					status, code = 422, "invalid_request"
				}
			}
			if status != x.Status || code != x.Code {
				t.Errorf("%d %q, want %d %q", status, code, x.Status, x.Code)
			}
		})
	}
}

func TestExportTemplateResponses(t *testing.T) {
	v := loadTemplateExportVectors(t)
	reserved := loadTemplateImportVectors(t).ReservedFields
	kinds := map[flowv1.ExportTextFindingKind]bool{}
	for _, x := range v.Responses {
		t.Run(x.ID, func(t *testing.T) {
			r := v.response(t, x.ID)
			checkBinary(t, r)
			b := decodeBundle(t, r.CanonicalBundle) // only the one form
			if !proto.Equal(b, r.Bundle) {
				t.Error("bundle isn't what canonical_bundle has")
			}
			if len(r.CanonicalBundle) > v.MaxBundleBytes {
				t.Errorf("%d bytes", len(r.CanonicalBundle))
			}
			if p := bundleProblems(b, reserved); len(p) > 0 {
				t.Errorf("problems: %q", p)
			}
			if want := importSummary(b); !proto.Equal(r.Summary, want) {
				t.Errorf("summary:\n got %v\nwant %v", r.Summary, want)
			}
			if len(b.PreviewScreens) == 0 {
				t.Error("no preview screens")
			}
			for _, private := range slices.Concat(v.Fort.IDs, v.Fort.WorkItems) {
				if bytes.Contains(x.Body, []byte(private)) {
					t.Errorf("has %s", private)
				}
			}
			for _, l := range r.LeftOut {
				if l.Part == "" || l.Why == "" {
					t.Errorf("incomplete: %v", l)
				}
				for _, private := range v.Fort.Names {
					if strings.Contains(l.Part+"\n"+l.Why, private) {
						t.Errorf("left_out has %s", private)
					}
				}
			}
			slots := map[string]string{}
			for _, s := range b.Slots {
				slots[s.Key] = s.Kind
			}
			doc, found := bundleDoc(t, r.CanonicalBundle), map[string]bool{}
			for _, f := range r.Findings {
				kinds[f.Kind] = true
				found[f.MatchedText] = true
				text, _, ok := textAt(doc, f.Location)
				if !ok || f.MatchedText == "" || !strings.Contains(text, f.MatchedText) {
					t.Errorf("%s doesn't have %q", f.Location, f.MatchedText)
				}
				if !strings.Contains(f.Excerpt, f.MatchedText) || len([]rune(f.Excerpt)) > v.MaxExcerpt {
					t.Errorf("excerpt %q of %q", f.Excerpt, f.MatchedText)
				}
				if f.Kind == flowv1.ExportTextFindingKind_EXPORT_TEXT_FINDING_KIND_UNSPECIFIED {
					t.Errorf("%q has no kind", f.MatchedText)
				}
				if f.SuggestedSlotKey != "" && slots[f.SuggestedSlotKey] == "" {
					t.Errorf("no slot %s", f.SuggestedSlotKey)
				}
			}
			for _, name := range v.Fort.Names {
				if strings.Contains(r.CanonicalBundle, name) != found[name] {
					t.Errorf("%s: in the bundle and the findings, or in neither", name)
				}
			}
		})
	}
	if want := flowv1.ExportTextFindingKind(0).Descriptor().Values().Len() - 1; len(kinds) != want {
		t.Errorf("%d kinds of findings, want %d", len(kinds), want)
	}
}

// The replacements of a second call change exactly the text of the first answer.
func TestExportTemplateReplacements(t *testing.T) {
	v := loadTemplateExportVectors(t)
	for _, x := range v.Requests {
		if x.ID != "replaced" {
			continue
		}
		r := decodeStrict(t, "workfort.flow.v1.ExportTemplateRequest", x.Body).(*flowv1.ExportTemplateRequest)
		got, ok := replaceTexts(t, v.response(t, "with-rules").CanonicalBundle, r.Replacements, nil)
		after := v.response(t, "replaced")
		if !ok || got != after.CanonicalBundle {
			t.Errorf("got %s\nwant %s", got, after.CanonicalBundle)
		}
		if len(after.Findings) != 0 {
			t.Errorf("findings: %v", after.Findings)
		}
		return
	}
	t.Fatal("no request")
}

var credentialFieldRE = regexp.MustCompile(`(^|_)(token|secret|password|passphrase|credentials?|cookie|session|authorization|bearer|private_key|api_key|access_key|email)(_|$)`)

// No message of an export or a handoff, and nothing in one, has a field for a credential or
// one that could hold anything. Only the token of the handoff itself is there, where it is
// made and where it is used.
func TestExportAndHandoffHaveNoCredentials(t *testing.T) {
	visited, tokens := map[protoreflect.FullName]bool{}, []string{}
	var walk func(protoreflect.MessageDescriptor)
	walk = func(md protoreflect.MessageDescriptor) {
		if visited[md.FullName()] {
			return
		}
		visited[md.FullName()] = true
		if !strings.HasPrefix(string(md.FullName()), "workfort.flow.v1.") && !strings.HasPrefix(string(md.FullName()), "workfort.armory.v1.") {
			t.Errorf("%s is open", md.FullName())
		}
		for i := range md.Fields().Len() {
			f := md.Fields().Get(i)
			if credentialFieldRE.MatchString(string(f.Name())) {
				tokens = append(tokens, string(f.FullName()))
			}
			if f.Kind() == protoreflect.BytesKind {
				t.Errorf("%s is bytes", f.FullName())
			}
			if f.Message() != nil {
				walk(f.Message())
			}
		}
	}
	for _, m := range []proto.Message{
		&flowv1.ExportTemplateRequest{}, &flowv1.ExportTemplateResponse{},
		&armoryv1.CreateWorkflowHandoffRequest{}, &armoryv1.CreateWorkflowHandoffResponse{},
		&armoryv1.ClaimWorkflowHandoffRequest{}, &armoryv1.ClaimWorkflowHandoffResponse{},
	} {
		walk(m.ProtoReflect().Descriptor())
	}
	want := []string{
		"workfort.armory.v1.CreateWorkflowHandoffResponse.handoff_token",
		"workfort.armory.v1.ClaimWorkflowHandoffRequest.handoff_token",
	}
	if !slices.Equal(tokens, want) {
		t.Errorf("credentials in %q, want only %q", tokens, want)
	}
}
