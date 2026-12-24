package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	"github.com/Work-Fort/Proto/wire"
)

// combinePolicySamples are bodies of Combine's policy, key, user, network and
// health endpoints. The keys in them are placeholders.
func combinePolicySamples() map[string]proto.Message {
	members := func(names ...string) *structpb.ListValue {
		l := &structpb.ListValue{Values: []*structpb.Value{}}
		for _, n := range names {
			l.Values = append(l.Values, structpb.NewStringValue(n))
		}
		return l
	}
	at := timestamppb.New(firedAt)
	return map[string]proto.Message{
		"combine/v1/combine_policy.json": &combinev1.CombinePolicy{
			Source: "database", Revision: 4,
			Policy: &combinev1.CombinePolicyDocument{
				Groups: map[string]*structpb.ListValue{"leads": members("alice", "bob"), "empty": members()},
				Combine: []*combinev1.CombinePolicyRule{
					{Id: "leads", Description: "Leads push to release branches", Repo: "*", Principals: []string{"group:leads"}, Capabilities: []string{"repo:read", "repo:write"}, Branches: []string{"release/*"}},
					{Principals: []string{"team:docs"}, Grants: []*policyv1.Grant{{Permission: "combine:repo:write", Scope: map[string]string{"repo": "docs"}}}},
				},
				BundleAssignments: []*policyv1.BundleAssignment{{Id: "readers", Bundle: "reader", Principals: []string{"*"}}},
				Tests:             []*policyv1.AssertionTest{{Name: "Bob reads", Principal: "bob", Resource: map[string]string{"repo": "docs"}, Allow: []string{"repo:read"}, Deny: []string{"policy:admin"}}},
			},
			Warnings: []string{"team \"docs\" is unknown"},
		},
		"combine/v1/list_combine_policy_rules_response.json": &combinev1.ListCombinePolicyRulesResponse{
			Source: "database", Revision: 4,
			Rules: []*combinev1.CombinePolicyRuleEntry{
				{Index: proto.Int32(0), Id: "leads", Repo: "*", Principals: []string{"group:leads"}, Capabilities: []string{"repo:write"}},
				{Index: proto.Int32(1), Principals: []string{"team:docs"}, Grants: []*policyv1.Grant{{Permission: "combine:repo:write", Scope: map[string]string{"repo": "docs"}}}},
			},
		},
		"combine/v1/check_combine_policy_response_denied.json": &combinev1.CheckCombinePolicyResponse{
			Allowed: proto.Bool(false), Teams: []string{"docs"}, Subject: "usr_1", Username: "alice", Source: "database", Revision: 4,
			BootstrapAdmin: proto.Bool(false), AllowedByRules: proto.Bool(false),
		},
		"combine/v1/combine_policy_team_sync.json": &combinev1.CombinePolicyTeamSync{
			State: "active", GrantsActive: true, Etag: "\"7\"", LastSuccess: at, AgeSeconds: proto.Int32(0), LastAttempt: at,
			Interval: "1m0s", StaleAfter: "1h0m0s", Teams: []*combinev1.CombinePolicyTeam{{Slug: "docs", DisplayName: "Docs", Members: 3}},
		},
		"combine/v1/create_combine_api_key_response.json": &combinev1.CreateCombineApiKeyResponse{
			Id: "12", Name: "worker", Principal: "worker-1", KeyPrefix: "example", Scopes: []string{"repo:read", "repo:write"}, ExpiresAt: at, CreatedAt: at,
			Key: "example-not-a-real-key",
		},
		"combine/v1/create_user_token_request.json": &combinev1.CreateUserTokenRequest{Name: "laptop", Scopes: []string{"repo:read"}, ExpiresInDays: proto.Int32(30)},
		"combine/v1/list_user_tokens_response.json": &combinev1.ListUserTokensResponse{Tokens: []*combinev1.UserToken{
			{Id: 12, Name: "laptop", KeyPrefix: "example", Scopes: []string{"repo:read"}, ExpiresAt: at, LastUsedAt: at, CreatedAt: at},
			{Id: 13, Name: "old", KeyPrefix: "example", RevokedAt: at, CreatedAt: at},
		}},
		"combine/v1/current_user.json": &combinev1.CurrentUser{
			Subject: "usr_1", Username: "alice", Type: "user", AuthMethod: "oidc", PolicyAdmin: true, Teams: []string{"docs"},
		},
		"combine/v1/upstream_network_settings.json": &combinev1.UpstreamNetworkSettings{
			HttpProxy: "http://proxy.example:3128", HttpProxyHasCredentials: true, NoProxy: "corp.example,10.0.0.0/8",
		},
		"combine/v1/combine_health.json": &combinev1.CombineHealth{Status: "degraded", Checks: []*combinev1.CombineHealthCheck{
			{Name: "db", Severity: "ok"},
			{Name: "hive-sync", Severity: "warning", Message: "no successful run in 10m0s"},
		}},
	}
}

// Every body as Combine's hand-written structs write or read it today. Unknown
// keys fail, so a misspelled field cannot pass.
func TestCombinePolicyBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	const rule = `"id":"i","description":"d","repo":"*","principals":["group:g"],"capabilities":["repo:read"],"branches":["main"]`
	const grants = `"principals":["team:t"],"grants":[{"permission":"combine:repo:read","scope":{"repo":"r"}}]`
	const doc = `{"groups":{"a":["b"],"empty":[]},"combine":[{` + rule + `},{` + grants + `}],"bundle_assignments":[{"id":"i","bundle":"b","principals":["*"],"scope":{"repo":"r"},"description":"d"}],"tests":[{"name":"n","principal":"p","resource":{"repo":"r"},"allow":["repo:read"],"deny":["repo:write"]}]}`
	const revision = `"sha256":"00ff","created_by":"alice","note":"n","created_at":` + at
	const key = `"id":"12","name":"n","principal":"p","key_prefix":"example","scopes":["repo:read"],"expires_at":` + at + `,"created_at":` + at
	const token = `"name":"n","key_prefix":"example","scopes":["repo:read"],"expires_at":` + at + `,"last_used_at":` + at + `,"revoked_at":` + at + `,"created_at":` + at

	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string // Empty: as today.
	}{
		{"policy", `{"source":"database","revision":3,"policy":` + doc + `,"warnings":["w"]}`, &combinev1.CombinePolicy{}, `{"source":"database","revision":"3","policy":` + doc + `,"warnings":["w"]}`},
		{"policy from a file, nothing in it", `{"source":"file","revision":0,"policy":{"groups":{},"combine":[]}}`, &combinev1.CombinePolicy{}, `{"source":"file","policy":{}}`},
		{"policy replace", doc, &combinev1.CombinePolicyDocument{}, ""},
		{"policy replace, null parts", `{"groups":null,"combine":null,"bundle_assignments":null,"tests":null}`, &combinev1.CombinePolicyDocument{}, `{}`},
		{"revision", `{"revision":3,` + revision + `,"policy":` + doc + `,"warnings":["w"]}`, &combinev1.CombinePolicyRevision{}, `{"revision":"3",` + revision + `,"policy":` + doc + `,"warnings":["w"]}`},
		{"revision in the list", `{"revision":3,"sha256":"00ff","created_by":"alice","note":"","created_at":` + at + `}`, &combinev1.CombinePolicyRevision{}, `{"revision":"3","sha256":"00ff","created_by":"alice","created_at":` + at + `}`},
		{"rollback", `{"revision":3}`, &combinev1.RollbackCombinePolicyRequest{}, `{"revision":"3"}`},
		{"audit", `{"id":"i","actor_id":"a","actor_name":"n","auth_method":"oidc","action":"PUT /api/v1/policy","result":"refused","detail":"d","policy_revision":3,"created_at":` + at + `}`, &combinev1.CombinePolicyAuditRecord{},
			`{"id":"i","actor_id":"a","actor_name":"n","auth_method":"oidc","action":"PUT /api/v1/policy","result":"refused","detail":"d","policy_revision":"3","created_at":` + at + `}`},
		{"check", `{"subject":"s","username":"u","groups":["g"],"scopes":["repo:read"],"human":true,"kind":"user","capability":"repo:read","repo":"r","branch":"main"}`, &combinev1.CheckCombinePolicyRequest{}, ""},
		{"check from the CLI", `{"subject":"","username":"u","groups":null,"scopes":null,"human":false,"capability":"repo:read","repo":"","branch":""}`, &combinev1.CheckCombinePolicyRequest{}, `{"username":"u","capability":"repo:read"}`},
		{"check answer", `{"allowed":true,"super_admin":true,"teams":["t"],"subject":"s","username":"u","source":"database","revision":3,"note":"n","bootstrap_admin":true,"allowed_by_rules":false}`, &combinev1.CheckCombinePolicyResponse{},
			`{"allowed":true,"super_admin":true,"teams":["t"],"subject":"s","username":"u","source":"database","revision":"3","note":"n","bootstrap_admin":true,"allowed_by_rules":false}`},
		{"check answer, denied", `{"allowed":false,"super_admin":false,"teams":[],"subject":"s","username":"u","source":"file","revision":0}`, &combinev1.CheckCombinePolicyResponse{}, `{"allowed":false,"subject":"s","username":"u","source":"file"}`},
		{"teams", `{"state":"stale","grants_active":true,"etag":"e","last_success":` + at + `,"age_seconds":9,"last_attempt":` + at + `,"last_error":"l","interval":"1m0s","stale_after":"1h0m0s","teams":[{"slug":"s","display_name":"d","members":2}],"warnings":["w"]}`, &combinev1.CombinePolicyTeamSync{}, ""},
		{"teams, never synced", `{"state":"never_synced","grants_active":false,"etag":"","last_success":null,"age_seconds":null,"last_attempt":null,"last_error":"","interval":"1m0s","stale_after":"1h0m0s","teams":[],"warnings":[]}`, &combinev1.CombinePolicyTeamSync{}, `{"state":"never_synced","interval":"1m0s","stale_after":"1h0m0s"}`},
		{"groups", `{"source":"database","revision":3,"groups":{"a":["b"],"empty":[]}}`, &combinev1.ListCombinePolicyGroupsResponse{}, `{"source":"database","revision":"3","groups":{"a":["b"],"empty":[]}}`},
		{"group create", `{"name":"n","members":["a"]}`, &combinev1.CreateCombinePolicyGroupRequest{}, ""},
		{"rules", `{"source":"database","revision":3,"rules":[{"index":0,` + rule + `},{"index":1,` + grants + `}],"warnings":["w"]}`, &combinev1.ListCombinePolicyRulesResponse{},
			`{"source":"database","revision":"3","rules":[{"index":0,` + rule + `},{"index":1,` + grants + `}],"warnings":["w"]}`},
		{"rule write", `{` + rule + `}`, &combinev1.CombinePolicyRule{}, ""},
		{"rule write, grants", `{` + grants + `}`, &combinev1.CombinePolicyRule{}, ""},

		{"api key", `{` + key + `,"revoked_at":` + at + `}`, &combinev1.CombineApiKey{}, ""},
		{"api key, no end", `{"id":"12","name":"n","principal":"p","key_prefix":"example","scopes":null,"expires_at":null,"created_at":` + at + `}`, &combinev1.CombineApiKey{}, `{"id":"12","name":"n","principal":"p","key_prefix":"example","created_at":` + at + `}`},
		{"api key create", `{"name":"n","principal":"p","scopes":["repo:read"],"expires_at":` + at + `}`, &combinev1.CreateCombineApiKeyRequest{}, ""},
		{"api key create answer", `{` + key + `,"key":"example"}`, &combinev1.CreateCombineApiKeyResponse{}, ""},
		{"ssh key", `{"id":5,"key":"ssh-ed25519 example","created_at":` + at + `}`, &combinev1.UserSshKey{}, `{"id":"5","key":"ssh-ed25519 example","created_at":` + at + `}`},
		{"ssh key add", `{"key":"ssh-ed25519 example"}`, &combinev1.AddUserSshKeyRequest{}, ""},
		{"token", `{"id":12,` + token + `}`, &combinev1.UserToken{}, `{"id":"12",` + token + `}`},
		{"token create", `{"name":"n","scopes":["repo:read"],"expires_in_days":30}`, &combinev1.CreateUserTokenRequest{}, ""},
		{"token create, refused end", `{"name":"n","expires_in_days":0}`, &combinev1.CreateUserTokenRequest{}, ""},
		{"token create answer", `{"id":12,` + token + `,"token":"example"}`, &combinev1.CreateUserTokenResponse{}, `{"id":"12",` + token + `,"token":"example"}`},

		{"user", `{"subject":"s","username":"u","type":"user","auth_method":"oidc","scopes":["repo:read"],"super_admin":true,"policy_admin":true,"teams":["t"],"super_admin_note":"n"}`, &combinev1.CurrentUser{}, ""},
		{"network", `{"http_proxy":"http://proxy.example","http_proxy_has_credentials":true,"https_proxy":"http://proxy.example","https_proxy_has_credentials":true,"no_proxy":"n","ca_bundle":"c"}`, &combinev1.UpstreamNetworkSettings{}, ""},
		{"health", `{"status":"unhealthy","checks":[{"name":"db","severity":"error","message":"m"}]}`, &combinev1.CombineHealth{}, ""},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			if c.want == "" {
				c.want = c.today
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}

// Combine answers this when it can't read a saved SSH key back.
func TestUserSshKeyNotReadBack(t *testing.T) {
	got := &combinev1.UserSshKey{}
	if err := wire.Unmarshal([]byte(`{"status":"created"}`), got); err != nil || !proto.Equal(got, &combinev1.UserSshKey{}) {
		t.Errorf("err %v, got %v", err, got)
	}
}

func TestCombinePolicySampleRoundTrip(t *testing.T) {
	for name, want := range combinePolicySamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}
