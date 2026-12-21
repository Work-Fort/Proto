package wire_test

import (
	"testing"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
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

func TestManifestCapabilities(t *testing.T) {
	// A service advertises the policy contract in GET /ui/health; Pylon copies
	// it into its service list. Absent when empty.
	var m commonv1.ServiceManifest
	decodeReencode(t, `{"name":"combine","label":"Combine","route":"/combine","capabilities":["workfort.policy.v1"]}`, &m,
		`{"name":"combine","label":"Combine","route":"/combine","capabilities":["workfort.policy.v1"]}`)
	var bare commonv1.ServiceManifest
	decodeReencode(t, `{"name":"pylon","capabilities":[]}`, &bare, `{"name":"pylon"}`)

	var e pylonv1.ServiceEntry
	decodeReencode(t, `{"name":"combine","connected":true,"capabilities":["workfort.policy.v1","future.v9"]}`, &e,
		`{"name":"combine","connected":true,"capabilities":["workfort.policy.v1","future.v9"]}`)
}
