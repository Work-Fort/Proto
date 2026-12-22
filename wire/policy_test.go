package wire_test

import (
	"os"
	"path/filepath"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

func TestPolicyDraftHujsonRoundTrip(t *testing.T) {
	// An import: the HuJSON source travels as a string, comments kept.
	var req policyv1.ReplacePolicyRequest
	decodeReencode(t, `{"draft":{"hujson":"{\n  // c\n  \"combine\": [],\n}"},"baseRevision":7,"note":"import","future":1}`, &req,
		`{"draft":{"hujson":"{\n  // c\n  \"combine\": [],\n}"},"base_revision":"7","note":"import"}`)
	if req.GetDraft().GetHujson() == "" || req.GetDraft().GetPolicy() != nil {
		t.Fatalf("draft source: %v", req.GetDraft())
	}
	if req.BaseRevision == nil || req.GetBaseRevision() != 7 {
		t.Fatalf("base_revision: %v", req.BaseRevision)
	}

	// Without base_revision the field stays absent (no concurrency check).
	var blind policyv1.ReplacePolicyRequest
	decodeReencode(t, `{"draft":{"policy":{}}}`, &blind, `{"draft":{"policy":{}}}`)
	if blind.BaseRevision != nil {
		t.Fatalf("base_revision should be absent")
	}
}

func TestPolicyEvalWhoMay(t *testing.T) {
	// No principal: "who may do X". Unscoped grants carry no scope object.
	var req policyv1.EvalPolicyRequest
	decodeReencode(t, `{"permission":"repo:write","resource":{"repo":"proto"}}`, &req,
		`{"permission":"repo:write","resource":{"repo":"proto"}}`)
	if req.Principal != nil {
		t.Fatalf("principal should be absent")
	}
	var resp policyv1.EvalPolicyResponse
	decodeReencode(t,
		`{"permission":"combine:repo:write","resource":{"repo":"proto"},"revision":"3","decisions":[`+
			`{"principal":"*","allowed":true,"sources":[{"kind":"super_admin","matched_principal":"*","grant":{"permission":"*","scope":{}}}]},`+
			`{"principal":"kaz","allowed":true,"sources":[{"kind":"bundle","bundle":"writer","bundle_assignment":"bundle_assignments[0]","matched_principal":"kaz","grant":{"permission":"*:repo:write"}}]}]}`,
		&resp,
		`{"permission":"combine:repo:write","resource":{"repo":"proto"},"revision":"3","decisions":[`+
			`{"principal":"*","allowed":true,"sources":[{"kind":"super_admin","matched_principal":"*","grant":{"permission":"*"}}]},`+
			`{"principal":"kaz","allowed":true,"sources":[{"kind":"bundle","bundle":"writer","bundle_assignment":"bundle_assignments[0]","matched_principal":"kaz","grant":{"permission":"*:repo:write"}}]}]}`)
}

func TestPolicyIssueLineColumn(t *testing.T) {
	// Line and column are optional uint32 JSON numbers.
	var resp policyv1.ValidatePolicyResponse
	decodeReencode(t,
		`{"report":{"valid":false,"issues":[{"severity":"error","code":"unknown_permission","path":"rules[0].grants[0].permission","message":"unknown permission","line":"12","column":7}]}}`,
		&resp,
		`{"report":{"issues":[{"severity":"error","code":"unknown_permission","path":"rules[0].grants[0].permission","message":"unknown permission","line":12,"column":7}]}}`)
	issue := resp.GetReport().GetIssues()[0]
	if issue.GetLine() != 12 || issue.GetColumn() != 7 {
		t.Fatalf("line/column: %v", issue)
	}
}

func TestPolicyServiceSettings(t *testing.T) {
	// service_settings carries any JSON the service keeps outside the grant
	// model, and is absent when the service has none.
	var p policyv1.Policy
	decodeReencode(t, `{"serviceSettings":{"limits":{"max_vms":4},"hide":["x"],"open":null}}`, &p,
		`{"service_settings":{"hide":["x"],"limits":{"max_vms":4},"open":null}}`)
	if got := p.GetServiceSettings().GetFields()["limits"].GetStructValue().GetFields()["max_vms"].GetNumberValue(); got != 4 {
		t.Fatalf("limits.max_vms: %v", got)
	}
	var bare policyv1.Policy
	decodeReencode(t, `{"rules":[]}`, &bare, `{}`)
	if bare.ServiceSettings != nil {
		t.Fatalf("service_settings should be absent")
	}
}

func TestPolicyCommentsDropped(t *testing.T) {
	// A JSON number on both validate and replace; 0 is omitted.
	var v policyv1.ValidatePolicyResponse
	decodeReencode(t, `{"report":{"valid":true,"commentsDropped":3}}`, &v, `{"report":{"valid":true,"comments_dropped":3}}`)
	var r policyv1.ReplacePolicyResponse
	decodeReencode(t, `{"saved":true,"report":{"valid":true,"comments_dropped":0}}`, &r, `{"saved":true,"report":{"valid":true}}`)
}

func TestPolicyEvalUnknownTeam(t *testing.T) {
	// Listing names the team; a concrete principal is not authorized by it.
	var who policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_who_may.json", &who)
	d := who.GetDecisions()[0]
	if !d.GetAllowed() || d.GetPrincipal() != "team:flow" || d.GetSources()[0].GetMatchedPrincipal() != "team:flow" {
		t.Fatalf("listing: %v", d)
	}
	var one policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_team_unknown.json", &one)
	d = one.GetDecisions()[0]
	if d.GetAllowed() || len(d.GetSources()) != 0 || d.GetDeniedReason() != "team_membership_unknown" {
		t.Fatalf("concrete principal: %v", d)
	}
}

func readSample(t *testing.T, name string, msg proto.Message) {
	t.Helper()
	raw, err := os.ReadFile(filepath.Join("..", "samples", filepath.FromSlash(name)))
	if err != nil {
		t.Fatal(err)
	}
	if err := wire.Unmarshal(raw, msg); err != nil {
		t.Fatal(err)
	}
}

func TestManifestCapabilities(t *testing.T) {
	// A service advertises the policy contract in GET /ui/health; Pylon copies
	// it into its service list, with the contract's base path. Absent when
	// empty.
	var m commonv1.ServiceManifest
	decodeReencode(t, `{"name":"combine","label":"Combine","route":"/combine","capabilities":["workfort.policy.v1"],"capabilityBasePaths":{"workfort.policy.v1":"/api/v1/policy/shared"}}`, &m,
		`{"name":"combine","label":"Combine","route":"/combine","capabilities":["workfort.policy.v1"],"capability_base_paths":{"workfort.policy.v1":"/api/v1/policy/shared"}}`)
	var bare commonv1.ServiceManifest
	decodeReencode(t, `{"name":"pylon","capabilities":[],"capability_base_paths":{}}`, &bare, `{"name":"pylon"}`)

	var e pylonv1.ServiceEntry
	decodeReencode(t, `{"name":"combine","connected":true,"capabilities":["workfort.policy.v1","future.v9"],"capability_base_paths":{"workfort.policy.v1":"/v1/policy/shared"}}`, &e,
		`{"name":"combine","connected":true,"capabilities":["workfort.policy.v1","future.v9"],"capability_base_paths":{"workfort.policy.v1":"/v1/policy/shared"}}`)
}
