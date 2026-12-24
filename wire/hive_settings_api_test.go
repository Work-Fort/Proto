package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	"github.com/Work-Fort/Proto/wire"
)

// hiveSettingsSamples are bodies of Hive's catalog, rollout, tool set, policy
// and settings endpoints.
func hiveSettingsSamples() map[string]proto.Message {
	object := func(m map[string]any) *structpb.Struct {
		s, err := structpb.NewStruct(m)
		if err != nil {
			panic(err)
		}
		return s
	}
	at := timestamppb.New(firedAt)
	return map[string]proto.Message{
		"hive/v1/update_provider_account_request.json": &hivev1.UpdateProviderAccountRequest{
			Description: proto.String("Sample account"), Routable: proto.Bool(false), Keeper: proto.String(""),
		},
		"hive/v1/put_credential_refs_request.json": &hivev1.PutCredentialRefsRequest{
			Source: "secret", Refs: []string{"sample-a", "sample-b"},
		},
		"hive/v1/model_preset.json": &hivev1.ModelPreset{
			Name: "sample", ProviderPattern: "a|b", ModelPattern: "model-*", Priority: 10,
			Settings:    object(map[string]any{"context_window": 200000, "extra_body": map[string]any{"reasoning": true}}),
			Description: "Sample preset", Hidden: true, Tier: "frontier", CreatedAt: at, UpdatedAt: at,
		},
		"hive/v1/create_account_rollout_response.json": &hivev1.CreateAccountRolloutResponse{
			Preview: &hivev1.AccountRolloutPreview{
				Account: "sample", AccountKind: "claude-acp", Runtime: "adjutant-acp", Harness: "claude-code", DefaultModel: "model-1",
				Agents: []*hivev1.AccountRolloutPreviewAgent{{
					AgentId: "agt_1", AgentName: "dev", TeamId: "tm_1", TeamName: "flow", Action: "update", Reason: "no VM of its own",
					FromAccount: "old", FromModel: "model-0", ToModel: "model-1", FromRuntime: "adjutant", ToRuntime: "adjutant-acp",
				}},
				Update: 1, Danger: "No agent stays on another account", RequiresConfirmation: true, FallbackCandidates: []string{"agt_1"},
			},
			Rollout: &hivev1.AccountRollout{
				Id: "rol_1", State: "running", Account: "sample", Scope: "team", TeamId: "tm_1", Actor: "alice", ConfirmedAllAgents: true, Total: 1,
				Agents: []*hivev1.RolloutAgentEntry{{
					AgentId: "agt_1", AgentName: "dev", TeamId: "tm_1", Action: "update", Status: "pending",
					ToModel: "model-1", UpdatedAt: at, ToRevision: 4, PendingSince: at,
				}},
				CreatedAt: at, UpdatedAt: at,
			},
		},
		"hive/v1/tool_set.json": &hivev1.ToolSet{
			Name: "dev", Description: "Sample tools",
			Packages: []*hivev1.ToolPackage{{Name: "jq"}, {Name: "gh", Source: "sample"}},
			Binaries: []*hivev1.ToolBinary{{Name: "tool", Version: "1.2.3", Arch: map[string]*hivev1.ToolDownload{
				"amd64": {Url: "https://example.com/tool.tar.gz", Sha256: "00ff", Path: "bin/tool"},
			}}},
			Env:      map[string]string{"SAMPLE": "1"},
			Checks:   []*hivev1.ToolCheck{{Name: "jq", Script: "jq --version"}},
			Revision: 3,
			Images:   []*hivev1.ToolSetImage{{Runtime: "adjutant-acp", NodeId: "node-1", Image: "example.com/dev:3", SetRevision: 3, ReportedBy: "builder", ReportedAt: at}},

			CreatedAt: at, UpdatedAt: at,
		},
		"hive/v1/hive_policy.json": &hivev1.HivePolicy{
			Source: "db", Revision: 7, BootstrapAdmins: []string{"alice"},
			Groups: []*hivev1.HivePolicyGroup{{Name: "leads", Description: "Team leads", Protected: true, Members: []string{"sample-lead"}, CreatedAt: at, UpdatedAt: at}},
			Rules:  []*hivev1.HivePolicyRule{{Id: "rule_1", Team: "self", Principals: []string{"group:leads"}, Capabilities: []string{"agent:manage"}, CreatedAt: at, UpdatedAt: at}},
		},
		"hive/v1/evaluate_hive_policy_request.json": &hivev1.EvaluateHivePolicyRequest{
			Subject: "sub-1", Username: proto.String(""), AuthMethod: "oidc", Capability: "team:manage", Team: "flow",
		},
		"hive/v1/policy_bundles_snapshot.json": &hivev1.PolicyBundlesSnapshot{
			Revision:    &policyv1.PolicyRevision{Revision: 5, Sha256: "00ff", CreatedBy: "alice", CreatedAt: at, RolledBackFrom: proto.Int64(2)},
			Bundles:     []*policyv1.Bundle{{Name: "reader", Label: "Reader", Grants: []*policyv1.Grant{{Permission: "*:*:read"}}}},
			Assignments: []*policyv1.BundleAssignment{{Id: "asg_1", Bundle: "reader", Principals: []string{"*"}}},
		},
		"hive/v1/list_preferences_response.json": &hivev1.ListPreferencesResponse{Preferences: map[string]*hivev1.PreferenceDocument{
			"scope": {Namespace: "scope", Value: object(map[string]any{"theme": "dark", "zoom": 1.5, "last": nil}), Revision: 3, UpdatedAt: at},
			"flow":  {Namespace: "flow", Value: object(nil), Revision: 2, UpdatedAt: at},
		}},
		"hive/v1/device_grants.json": &hivev1.DeviceGrants{
			Owner: "sub-1", Kind: "android", Serial: "SAMPLE1",
			Grants: []*hivev1.DeviceGrant{
				{Kind: "agent", Id: "agt_1", CreatedBy: "alice", CreatedAt: at},
				{Kind: "team", Id: "tm_1", CreatedBy: "alice", CreatedAt: at},
			},
		},
	}
}

// Every body as Hive's hand-written structs write it today. Unknown keys fail,
// so a misspelled field cannot pass.
func TestHiveSettingsBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	const times = `"created_at":` + at + `,"updated_at":` + at
	const spec = `"base_url":"https://example.com","credential_ref":"sample","runtime":"r","harness":"h","provider":"p","description":"d","tier":"overflow","routable":false,"allot_provider":"ap","allot_account":"aa","keeper":"k"`
	const content = `"packages":[{"name":"jq","source":"s"}],"binaries":[{"name":"b","version":"1","arch":{"arm64":{"url":"https://example.com/b","sha256":"00","path":"p"}}}],"env":{"A":"1"},"checks":[{"name":"c","script":"s"}]`
	const image = `{"runtime":"r","node_id":"n","image":"i","set_revision":2,"reported_by":"b","reported_at":` + at + `}`
	const rule = `"team":"*","principals":["*"],"capabilities":["team:read"],"description":"d"`
	const revision = `{"revision":"5","sha256":"00","created_by":"a","note":"n","created_at":` + at + `,"rolled_back_from":"2"}`
	const revisionToday = `{"revision":5,"sha256":"00","created_by":"a","note":"n","created_at":` + at + `,"rolled_back_from":2}`
	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string // Empty: as today.
	}{
		{"account create", `{"name":"n","kind":"openai-compatible",` + spec + `}`, &hivev1.CreateProviderAccountRequest{}, ""},
		{"account update", `{"kind":"k",` + spec + `}`, &hivev1.UpdateProviderAccountRequest{}, ""},
		{"account update, nothing", `{}`, &hivev1.UpdateProviderAccountRequest{}, ""},
		{"account update, cleared", `{"base_url":"","credential_ref":"","allot_provider":"","allot_account":"","keeper":""}`, &hivev1.UpdateProviderAccountRequest{}, ""},
		{"credentials", `{"credentials":[{"source":"secret","ref":"sample","last_seen_at":` + at + `}]}`, &hivev1.ListCredentialRefsResponse{}, ""},
		{"credentials put", `{"source":"auth_share","refs":["sample"]}`, &hivev1.PutCredentialRefsRequest{}, ""},
		{"credentials put answer", `{"source":"secret","credentials":[{"source":"secret","ref":"sample","last_seen_at":` + at + `}]}`, &hivev1.PutCredentialRefsResponse{}, ""},
		{"preset", `{"name":"n","provider_pattern":"p","model_pattern":"m","priority":0,"settings":{},"description":"d","hidden":false,"tier":"basic",` + times + `}`, &hivev1.ModelPreset{},
			`{"name":"n","provider_pattern":"p","model_pattern":"m","settings":{},"description":"d","tier":"basic",` + times + `}`},
		{"preset create, first", `{"name":"n","provider_pattern":"p","model_pattern":"m","priority":0,"settings":{"top_p":0.5},"description":"d","hidden":true,"tier":"basic"}`, &hivev1.CreateModelPresetRequest{}, ""},
		{"preset update, nothing", `{}`, &hivev1.UpdateModelPresetRequest{}, ""},
		{"preset update, cleared", `{"provider_pattern":"","model_pattern":"","priority":0,"settings":{},"description":"","hidden":false,"tier":""}`, &hivev1.UpdateModelPresetRequest{}, ""},
		{"sign-in settings", `{"default_keeper":"a","default_login_keeper":"b","local_worker_team_id":"tm_1"}`, &hivev1.SignInSettings{}, ""},

		{"rollout create", `{"agents":["a"],"team_id":"tm_1","all":true,"exclude":["b"],"account":"c","model":"m","preset":"p","dry_run":true,"confirm_all_agents":true}`, &hivev1.CreateAccountRolloutRequest{}, ""},
		{"rollout answer", `{"preview":{"account":"a","account_kind":"k","runtime":"r","harness":"h","model":"m","preset":"p","default_model":"d","agents":[{"agent_id":"agt_1","agent_name":"n","team_id":"tm_1","team_name":"t","action":"switch","reason":"r","from_account":"a","from_model":"b","to_model":"c","from_runtime":"d","to_runtime":"e","warnings":["w"]}],"switch":1,"update":2,"skip":3,"warnings":["w"],"danger":"d","requires_confirmation":true,"fallback_candidates":["f"]},` +
			`"rollout":{"id":"r","state":"running","account":"a","scope":"all","switched":1,"total":2,"agents":[{"agent_id":"agt_1","agent_name":"n","action":"update","status":"pending","updated_at":` + at + `,"to_revision":4,"pending_since":` + at + `}],` + times + `}}`,
			&hivev1.CreateAccountRolloutResponse{}, ""},

		{"tool set", `{"name":"n","description":"d",` + content + `,"revision":2,"images":[` + image + `],` + times + `}`, &hivev1.ToolSet{}, ""},
		{"tool set put", `{"description":"d",` + content + `}`, &hivev1.PutToolSetRequest{}, ""},
		{"image report", `{"runtime":"r","node_id":"n","image":"i","set_revision":2}`, &hivev1.ReportToolSetImageRequest{}, ""},
		{"image report answer", `{"image":` + image + `,"queued":[{"agent_id":"a","replacement_id":"r"}],"skipped":[{"agent_id":"b","reason":"off"}]}`, &hivev1.ReportToolSetImageResponse{}, ""},

		{"policy from a file", `{"source":"file","revision":0,"bootstrap_admins":[],"groups":[{"name":"g","description":"","protected":false,"members":[]}],"rules":[{` + rule + `}]}`, &hivev1.HivePolicy{},
			`{"source":"file","groups":[{"name":"g"}],"rules":[{` + rule + `}]}`},
		{"policy group", `{"name":"g","description":"d","protected":true,"members":["m"],` + times + `}`, &hivev1.HivePolicyGroup{}, ""},
		{"policy group create", `{"name":"g","description":"d","protected":true,"members":["m"]}`, &hivev1.CreateHivePolicyGroupRequest{}, ""},
		{"policy group update, cleared", `{"description":"","protected":false}`, &hivev1.UpdateHivePolicyGroupRequest{}, ""},
		{"policy group update, nothing", `{}`, &hivev1.UpdateHivePolicyGroupRequest{}, ""},
		{"policy group member", `{"principal":"p"}`, &hivev1.AddHivePolicyGroupMemberRequest{}, ""},
		{"policy rule", `{"id":"r",` + rule + `,` + times + `}`, &hivev1.HivePolicyRule{}, ""},
		{"policy rule write", `{` + rule + `}`, &hivev1.WriteHivePolicyRuleRequest{}, ""},
		{"evaluate", `{"subject":"s","username":"u","groups":["g"],"auth_method":"mtls","capability":"c","team":"t","caller_team":"o"}`, &hivev1.EvaluateHivePolicyRequest{}, ""},
		{"evaluate answer", `{"allowed":true,"reason":"r","source":"hive:asg_1","bundle":"b","permission":"*:*:read"}`, &hivev1.EvaluateHivePolicyResponse{}, ""},
		{"import", `{"document":"{}","tests":"{}","replace":true,"dry_run":true}`, &hivev1.ImportHivePolicyRequest{}, ""},
		{"import answer", `{"applied":true,"dry_run":true,"revision":5,"groups":1,"rules":2,"cases_checked":3,"mismatches":[{"case":{"name":"n","subject":"s","username":"u","groups":["g"],"auth_method":"oidc","capability":"c","team":"t","caller_team":"o"},"want":true,"got":false}],"test_failures":["f"],"structural_diff":["d"]}`, &hivev1.ImportHivePolicyResponse{},
			`{"applied":true,"dry_run":true,"revision":"5","groups":1,"rules":2,"cases_checked":3,"mismatches":[{"case":{"name":"n","subject":"s","username":"u","groups":["g"],"auth_method":"oidc","capability":"c","team":"t","caller_team":"o"},"want":true}],"test_failures":["f"],"structural_diff":["d"]}`},
		{"bundle revisions", `{"revisions":[` + revisionToday + `],"next_before":5}`, &policyv1.ListPolicyRevisionsResponse{}, `{"revisions":[` + revision + `],"next_before":"5"}`},
		{"bundle revision", `{"revision":` + revisionToday + `,"bundles":[{"name":"b","grants":[{"permission":"*:*:read"}]}],"assignments":[{"id":"a","bundle":"b","principals":["p"]}]}`, &hivev1.PolicyBundlesSnapshot{},
			`{"revision":` + revision + `,"bundles":[{"name":"b","grants":[{"permission":"*:*:read"}]}],"assignments":[{"id":"a","bundle":"b","principals":["p"]}]}`},
		{"bundle rollback", `{"revision":2,"base_revision":5,"note":"n"}`, &policyv1.RollbackPolicyRequest{}, `{"revision":"2","base_revision":"5","note":"n"}`},
		{"bundle rollback answer", `{"saved":true,"revision":` + revisionToday + `}`, &policyv1.RollbackPolicyResponse{}, `{"saved":true,"revision":` + revision + `}`},

		{"permission", `{"ID":"perm_1","Name":"team:read"}`, &hivev1.PermissionRecord{}, `{"id":"perm_1","name":"team:read"}`},
		{"permission create", `{"name":"team:read"}`, &hivev1.CreatePermissionRequest{}, ""},
		{"preference, never written", `{"namespace":"scope","value":{},"revision":0,"updated_at":null}`, &hivev1.PreferenceDocument{}, `{"namespace":"scope","value":{}}`},
		{"preferences", `{"preferences":{"scope":{"namespace":"scope","value":{"a":[1,null]},"revision":3,"updated_at":` + at + `}}}`, &hivev1.ListPreferencesResponse{}, ""},
		{"preference patch", `{"theme":null}`, &structpb.Struct{}, ""},
		{"device grants", `{"owner":"o","kind":"android","serial":"s","grants":[{"kind":"team","id":"tm_1","created_by":"a","created_at":` + at + `}]}`, &hivev1.DeviceGrants{}, ""},
		{"device grants put", `{"grants":[{"kind":"agent","id":"agt_1"}]}`, &hivev1.PutDeviceGrantsRequest{}, ""},
		{"health", `{"status":"degraded","checks":[{"name":"db","severity":"warning","message":"m"}]}`, &hivev1.HiveHealth{}, ""},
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

func TestHiveSettingsSampleRoundTrip(t *testing.T) {
	for name, want := range hiveSettingsSamples() {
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
