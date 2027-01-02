package wire_test

import (
	"encoding/base64"
	"encoding/json"
	"net/url"
	"os"
	"regexp"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/descriptorpb"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	"github.com/Work-Fort/Proto/wire"
)

type workflowHandoffVectors struct {
	BaseURL        string `json:"base_url"`
	MaxBundleBytes int    `json:"max_bundle_bytes"`
	TTLSec         int    `json:"ttl_sec"`
	Token          string
	OtherToken     string `json:"other_token"`
	Bodies         []catalogEntryBody
	Requests       []struct {
		ID     string
		Body   json.RawMessage
		Status int
		Code   string
	}
	HandoffURLs []struct {
		ID, URL string
		Valid   bool
	} `json:"handoff_urls"`
	Claims []struct {
		AtSec    int  `json:"at_sec"`
		SignedIn bool `json:"signed_in"`
		Origin   string
		Body     json.RawMessage
		Status   int
		Code     string
	}
}

func loadWorkflowHandoffVectors(t *testing.T) workflowHandoffVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_workflow_handoffs_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v workflowHandoffVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Bodies) == 0 || len(v.Requests) == 0 || len(v.HandoffURLs) == 0 || len(v.Claims) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

var handoffTokenRE = regexp.MustCompile(`^[A-Za-z0-9_-]{43}$`)

// validHandoffURL is the rule of CreateWorkflowHandoffResponse.handoff_url.
func validHandoffURL(raw, base, token string) bool {
	return handoffTokenRE.MatchString(token) && raw == base+"/submit-workflow#handoff="+token
}

func TestArmoryWorkflowHandoffBodies(t *testing.T) {
	v := loadWorkflowHandoffVectors(t)
	parse := func(s string) time.Time {
		at, err := time.Parse(time.RFC3339, s)
		if err != nil || !strings.HasSuffix(s, "Z") {
			t.Errorf("%q is no RFC 3339 time in UTC", s)
		}
		return at
	}
	types, bundles := map[string]bool{}, map[string]string{}
	for _, c := range v.Bodies {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, c.Type, c.Body)
			checkBinary(t, m)
			types[c.Type] = true
			hasToken := strings.Contains(string(c.Body), v.Token)
			switch m := m.(type) {
			case *armoryv1.CreateWorkflowHandoffRequest:
				bundles[c.ID] = m.Bundle
				if hasToken {
					t.Error("has the token")
				}
			case *armoryv1.CreateWorkflowHandoffResponse:
				if !validHandoffURL(m.HandoffUrl, v.BaseURL, m.HandoffToken) {
					t.Errorf("handoff_url %q", m.HandoffUrl)
				}
				parse(m.ExpiresAt)
			case *armoryv1.ClaimWorkflowHandoffRequest:
				if !handoffTokenRE.MatchString(m.HandoffToken) {
					t.Errorf("token %q", m.HandoffToken)
				}
			case *armoryv1.ClaimWorkflowHandoffResponse:
				if hasToken {
					t.Error("has the token")
				}
				// The text comes out byte for byte.
				if want := bundles[strings.Replace(c.ID, "claimed", "create", 1)]; want == "" || m.Bundle != want {
					t.Error("not the bundle that was left")
				}
				if got := parse(m.ExpiresAt).Sub(parse(m.CreatedAt)); got != time.Duration(v.TTLSec)*time.Second {
					t.Errorf("lasts %s", got)
				}
			default:
				t.Errorf("unexpected type %s", c.Type)
			}
		})
	}
	if len(types) != 4 {
		t.Errorf("only types %v", types)
	}
	for _, token := range []string{v.Token, v.OtherToken} {
		if raw, err := base64.RawURLEncoding.Strict().DecodeString(token); err != nil || len(raw) != 32 {
			t.Errorf("%s: %d bytes, %v", token, len(raw), err)
		}
	}
}

// What gives access to a handoff stays out of logs that print messages.
func TestArmoryWorkflowHandoffRedaction(t *testing.T) {
	for _, m := range []proto.Message{&armoryv1.CreateWorkflowHandoffResponse{}, &armoryv1.ClaimWorkflowHandoffRequest{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			f := fields.Get(i)
			if got := f.Options().(*descriptorpb.FieldOptions).GetDebugRedact(); got != strings.HasPrefix(string(f.Name()), "handoff_") {
				t.Errorf("%s: debug_redact is %t", f.FullName(), got)
			}
		}
	}
}

func validHandoffMetadata(m *armoryv1.WorkflowHandoffMetadata) bool {
	text := func(s string, limit int, multiline bool) bool {
		return strings.TrimSpace(s) != "" && len([]rune(s)) <= limit && !hiddenCharacter(s, multiline)
	}
	if !text(m.Name, 120, false) || !text(m.Summary, 240, false) || !text(m.Description, 4000, true) || !text(m.Category, 64, false) ||
		len(m.Tags) > 32 || m.Version != nil && !text(m.GetVersion(), 64, false) ||
		m.License != nil && !text(m.GetLicense(), 64, false) {
		return false
	}
	for _, tag := range m.Tags {
		if !text(tag, 64, false) {
			return false
		}
	}
	if m.SourceRepo == nil {
		return true
	}
	u, err := url.Parse(m.GetSourceRepo())
	return err == nil && len(m.GetSourceRepo()) <= 2048 && u.Scheme == "https" && u.Host != "" && u.User == nil &&
		!strings.ContainsAny(m.GetSourceRepo(), "?#")
}

// takeHandoff checks a request as Armory does before it stores anything.
func takeHandoff(t *testing.T, body []byte, maxBundleBytes int) (int, string) {
	t.Helper()
	var r armoryv1.CreateWorkflowHandoffRequest
	if err := protojson.Unmarshal(body, &r); err != nil || r.Bundle == "" || r.Metadata != nil && !validHandoffMetadata(r.Metadata) {
		return 422, "invalid_request"
	}
	if len(r.Bundle) > maxBundleBytes {
		return 422, "invalid_bundle"
	}
	b, err := readBundle(t, r.Bundle)
	if err != nil || len(bundleProblems(b, loadTemplateImportVectors(t).ReservedFields)) > 0 {
		return 422, "invalid_bundle"
	}
	return 201, ""
}

func TestArmoryWorkflowHandoffRequests(t *testing.T) {
	v := loadWorkflowHandoffVectors(t)
	for _, x := range v.Requests {
		t.Run(x.ID, func(t *testing.T) {
			if status, code := takeHandoff(t, x.Body, v.MaxBundleBytes); status != x.Status || code != x.Code {
				t.Errorf("%d %q, want %d %q", status, code, x.Status, x.Code)
			}
		})
	}
	// One byte more than a bundle can have is too much, and not before.
	small := loadTemplateImportVectors(t).Bundles[0].Canonical
	sized := func(n int) []byte {
		const name = `"name":"To do"`
		fill := strings.Repeat("x", n-len(small))
		raw, err := wire.Marshal(&armoryv1.CreateWorkflowHandoffRequest{Bundle: strings.Replace(small, name, name[:len(name)-1]+fill+`"`, 1)})
		if err != nil {
			t.Fatal(err)
		}
		return raw
	}
	if status, _ := takeHandoff(t, sized(v.MaxBundleBytes), v.MaxBundleBytes); status != 201 {
		t.Errorf("%d for the largest bundle", status)
	}
	if status, code := takeHandoff(t, sized(v.MaxBundleBytes+1), v.MaxBundleBytes); status != 422 || code != "invalid_bundle" {
		t.Errorf("%d %q for a larger bundle", status, code)
	}
}

// The token is only in the fragment, which no server gets.
func TestArmoryWorkflowHandoffURLs(t *testing.T) {
	v := loadWorkflowHandoffVectors(t)
	for _, x := range v.HandoffURLs {
		t.Run(x.ID, func(t *testing.T) {
			if got := validHandoffURL(x.URL, v.BaseURL, v.Token); got != x.Valid {
				t.Errorf("valid is %t, want %t", got, x.Valid)
			}
			if !x.Valid {
				return
			}
			u, err := url.Parse(x.URL)
			if err != nil {
				t.Fatal(err)
			}
			if u.Fragment != "handoff="+v.Token || u.RawQuery != "" || strings.Contains(u.RequestURI(), v.Token) {
				t.Errorf("a server would get the token: %s", u.RequestURI())
			}
		})
	}
}

// A handoff is taken once, in time, and a refused call doesn't use it up.
func TestArmoryWorkflowHandoffClaims(t *testing.T) {
	v := loadWorkflowHandoffVectors(t)
	open := map[string]bool{v.Token: true, v.OtherToken: true}
	for i, x := range v.Claims {
		var r armoryv1.ClaimWorkflowHandoffRequest
		err := protojson.Unmarshal(x.Body, &r)
		status, code := 200, ""
		switch {
		case !x.SignedIn:
			status = 401
		case x.Origin != v.BaseURL:
			status, code = 403, "origin_refused"
		case err != nil || !handoffTokenRE.MatchString(r.HandoffToken):
			status, code = 422, "invalid_request"
		case !open[r.HandoffToken] || x.AtSec >= v.TTLSec:
			status, code = 404, "handoff_not_found"
		default:
			delete(open, r.HandoffToken)
		}
		if status != x.Status || code != x.Code {
			t.Errorf("claim %d: %d %q, want %d %q", i, status, code, x.Status, x.Code)
		}
	}
}
