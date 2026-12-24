package wire_test

import (
	"os"
	"path/filepath"
	"slices"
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

func TestPolicyEvalPaging(t *testing.T) {
	var req policyv1.EvalPolicyRequest
	decodeReencode(t, `{"permission":"repo:write","limit":"50","pageToken":"t1","principalQuery":"lead"}`, &req,
		`{"permission":"repo:write","limit":50,"page_token":"t1","principal_query":"lead"}`)
	if req.GetLimit() != 50 || req.Principal != nil || req.GetAnywhere() {
		t.Fatalf("request: %v", &req)
	}
	var page policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_who_may_page.json", &page)
	if page.GetTotal() != 5 || len(page.GetDecisions()) != 2 || page.GetNextPageToken() == "" {
		t.Fatalf("page: %v", &page)
	}
	// No match: total is an explicit 0, and there is no next page.
	var none policyv1.EvalPolicyResponse
	decodeReencode(t, `{"permission":"combine:repo:write","decisions":[],"total":0}`, &none,
		`{"permission":"combine:repo:write","total":0}`)
	if none.Total == nil || none.NextPageToken != nil {
		t.Fatalf("empty page: %v", &none)
	}
}

func TestPolicyEvalPerson(t *testing.T) {
	// One decision for every capability, in canonical form, denied included.
	var caps policyv1.ListCapabilitiesResponse
	readSample(t, "policy/v1/capabilities.json", &caps)
	var req policyv1.EvalPolicyRequest
	readSample(t, "policy/v1/eval_request_person.json", &req)
	if req.GetPrincipal() == "" || req.GetPermission() != "" {
		t.Fatalf("request: %v", &req)
	}
	var resp policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_person.json", &resp)
	if resp.GetPermission() != "" || resp.Total != nil {
		t.Fatalf("response: %v", &resp)
	}
	got := map[string]bool{}
	for _, d := range resp.GetDecisions() {
		got[d.GetPermission()] = d.GetAllowed()
	}
	if len(got) != len(caps.GetCapabilities()) || len(got) != len(resp.GetDecisions()) {
		t.Fatalf("decisions: %v", got)
	}
	for _, c := range caps.GetCapabilities() {
		allowed, ok := got[c.GetName()]
		if !ok {
			t.Errorf("no decision for %s", c.GetName())
		}
		if c.GetPrivileged() && allowed {
			t.Errorf("%s is privileged and only wildcard-resource grants apply", c.GetName())
		}
	}
}

func TestPolicyEvalAnywhere(t *testing.T) {
	var req policyv1.EvalPolicyRequest
	readSample(t, "policy/v1/eval_request_anywhere.json", &req)
	if !req.GetAnywhere() || len(req.GetResource()) != 0 {
		t.Fatalf("request: %v", &req)
	}
	var resp policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_anywhere.json", &resp)
	src := resp.GetDecisions()[0].GetSources()
	if src[0].GetGrant().GetScope()["branch"] != "release/*" || len(src[0].GetAssignmentScope()) != 0 {
		t.Fatalf("rule source: %v", src[0])
	}
	if src[1].GetAssignmentScope()["repo"] != "flow*" || len(src[1].GetGrant().GetScope()) != 0 {
		t.Fatalf("bundle source: %v", src[1])
	}
}

func TestPolicyBareWildcard(t *testing.T) {
	// "*" survives a structured get and the save that follows.
	var got policyv1.GetPolicyResponse
	readSample(t, "policy/v1/get_policy_response_bare_wildcard.json", &got)
	save := &policyv1.ReplacePolicyRequest{Draft: &policyv1.PolicyDraft{
		Source: &policyv1.PolicyDraft_Policy{Policy: got.GetSnapshot().GetPolicy()}}}
	raw, err := wire.Marshal(save)
	if err != nil {
		t.Fatal(err)
	}
	var back policyv1.ReplacePolicyRequest
	if err := wire.Unmarshal(raw, &back); err != nil {
		t.Fatal(err)
	}
	grant := back.GetDraft().GetPolicy().GetRules()[0].GetGrants()[0]
	if grant.GetPermission() != "*" || len(grant.GetScope()) != 0 {
		t.Fatalf("grant: %v", grant)
	}
	// Never in bundles.
	var bundles policyv1.ListBundlesResponse
	readSample(t, "policy/v1/list_bundles_response.json", &bundles)
	for _, b := range bundles.GetBundles() {
		for _, g := range b.GetGrants() {
			if g.GetPermission() == "*" {
				t.Errorf("bundle %s grants the bare *", b.GetName())
			}
		}
	}
}

func TestPolicyScopedPrivilegedAndExplicitOnly(t *testing.T) {
	var caps policyv1.ListCapabilitiesResponse
	readSample(t, "policy/v1/capabilities.json", &caps)
	byName := map[string]*policyv1.Capability{}
	explicit := ""
	for _, c := range caps.GetCapabilities() {
		byName[c.GetName()] = c
		if c.GetExplicitOnly() {
			explicit = c.GetName()
			if !c.GetPrivileged() {
				t.Errorf("%s is explicit_only but not privileged", c.GetName())
			}
		}
	}
	if explicit == "" {
		t.Fatal("no explicit_only capability in the sample")
	}

	// A rule scopes a privileged permission only by keys that it declares.
	var got policyv1.GetPolicyResponse
	readSample(t, "policy/v1/get_policy_response_privileged_rules.json", &got)
	scoped := false
	for _, r := range got.GetSnapshot().GetPolicy().GetRules() {
		for _, g := range r.GetGrants() {
			c := byName[g.GetPermission()]
			if !c.GetPrivileged() {
				t.Errorf("rule %s: %s is not a privileged capability", r.GetId(), g.GetPermission())
			}
			for key := range g.GetScope() {
				scoped = true
				if !slices.Contains(c.GetScopeKeys(), key) {
					t.Errorf("rule %s: %s doesn't declare scope key %s", r.GetId(), g.GetPermission(), key)
				}
			}
		}
	}
	if !scoped {
		t.Error("no scoped privileged grant in the sample")
	}

	// Who may do an explicit-only permission: only rules that name it.
	var who policyv1.EvalPolicyResponse
	readSample(t, "policy/v1/eval_response_who_may_explicit_only.json", &who)
	if who.GetPermission() != explicit || len(who.GetDecisions()) == 0 {
		t.Fatalf("who may: %v", &who)
	}
	for _, d := range who.GetDecisions() {
		for _, s := range d.GetSources() {
			if s.GetKind() != "rule" || s.GetGrant().GetPermission() != explicit {
				t.Errorf("source: %v", s)
			}
		}
	}

	// false is omitted, so services that don't use the flag send nothing new.
	var c policyv1.Capability
	decodeReencode(t, `{"name":"a:b:c","explicitOnly":false}`, &c, `{"name":"a:b:c"}`)
	decodeReencode(t, `{"name":"a:b:c","privileged":true,"explicitOnly":true}`, &c,
		`{"name":"a:b:c","privileged":true,"explicit_only":true}`)
}

// The write bodies are flat, so a Bundle or BundleAssignment body from before
// base_revision still decodes, with no revision check.
func TestPolicyBundleBaseRevision(t *testing.T) {
	const bundle = `{"name":"writer","grants":[{"permission":"*:repo:write"}]}`
	var u policyv1.UpdateBundleRequest
	decodeReencode(t, bundle, &u, bundle)
	if u.BaseRevision != nil {
		t.Errorf("base_revision = %d, want unset", u.GetBaseRevision())
	}
	var c policyv1.CreateBundleAssignmentRequest
	const assignment = `{"id":"a1","bundle":"writer","principals":["team:flow"]}`
	decodeReencode(t, assignment, &c, assignment)
	if c.BaseRevision != nil {
		t.Errorf("base_revision = %d, want unset", c.GetBaseRevision())
	}

	// A bundle that was read can be saved back: the read-only fields are
	// ignored, and its revision is not the check.
	raw, err := os.ReadFile(filepath.Join("..", "samples", "policy", "v1", "get_bundle_response.json"))
	if err != nil {
		t.Fatal(err)
	}
	var back policyv1.UpdateBundleRequest
	if err := wire.Unmarshal(raw, &back); err != nil {
		t.Fatal(err)
	}
	if back.Name != "writer" || len(back.Grants) != 2 || back.BaseRevision != nil {
		t.Errorf("saved back: %v", &back)
	}

	// 0 is kept apart from absent, and a JSON number is accepted.
	var d policyv1.CreateBundleRequest
	decodeReencode(t, `{"name":"x","base_revision":0}`, &d, `{"name":"x","base_revision":"0"}`)
	decodeReencode(t, `{"name":"x","base_revision":12}`, &d, `{"name":"x","base_revision":"12"}`)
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

func TestPolicyBundlesSupported(t *testing.T) {
	var no policyv1.ListCapabilitiesResponse
	readSample(t, "policy/v1/capabilities_bundles_unsupported.json", &no)
	if no.BundlesSupported == nil || no.GetBundlesSupported() {
		t.Fatalf("want an explicit false: %v", no.BundlesSupported)
	}
	var yes policyv1.ListCapabilitiesResponse
	decodeReencode(t, `{"service":"combine","bundlesSupported":true}`, &yes, `{"service":"combine","bundles_supported":true}`)
	if !yes.GetBundlesSupported() {
		t.Fatal("want true")
	}
	// An older service doesn't say: absent, not false.
	var older policyv1.ListCapabilitiesResponse
	readSample(t, "policy/v1/capabilities.json", &older)
	if older.BundlesSupported != nil {
		t.Fatalf("want absent: %v", older.GetBundlesSupported())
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
