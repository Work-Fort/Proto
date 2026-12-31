package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// sharkfinAdminSamples are bodies of Sharkfin's admin, policy, API key, agent
// hold, presence, preference and health endpoints.
func sharkfinAdminSamples() map[string]proto.Message {
	const at = "2026-12-20T15:21:58Z"
	list := func(v ...any) *structpb.ListValue {
		l, err := structpb.NewList(v)
		if err != nil {
			panic(err)
		}
		return l
	}
	policy := &sharkfinv1.SharkfinPolicy{
		Groups:   map[string]*structpb.ListValue{"human": list("alice", "bob"), "nobody": list()},
		Channels: []*sharkfinv1.SharkfinPolicyChannelRule{{Channel: "design*", Read: []string{"*"}, Write: []string{"group:human", "team:design"}}},
		Wake:     &sharkfinv1.SharkfinPolicyWake{Callers: []string{"group:human"}},
	}
	return map[string]proto.Message{
		"sharkfin/v1/list_chat_identities_response.json": &sharkfinv1.ListChatIdentitiesResponse{Identities: []*sharkfinv1.ChatIdentity{
			{Id: "idn_1", Username: "alice", DisplayName: "Alice", Type: "user", Role: "admin"},
			{Id: "idn_2", Username: "helper", Type: "agent", Role: "agent", Deactivated: true, DeactivatedAt: at},
		}},
		"sharkfin/v1/message_seq_map.json": &sharkfinv1.MessageSeqMap{CutoffMaxId: 4821, Channels: map[string]*structpb.Struct{
			"design": {Fields: map[string]*structpb.Value{"4821": structpb.NewNumberValue(12)}},
		}},
		"sharkfin/v1/rewrite_message_refs_request.json": &sharkfinv1.RewriteMessageRefsRequest{CutoffMaxId: 4821, DryRun: proto.Bool(false)},
		"sharkfin/v1/get_sharkfin_policy_response.json": &sharkfinv1.GetSharkfinPolicyResponse{
			Source: "db", Version: 7, PolicyRaw: "{\"groups\": {}} // empty", Policy: policy, UpdatedBy: "alice", Note: "Open design", CreatedAt: at,
		},
		"sharkfin/v1/validate_sharkfin_policy_request.json": &sharkfinv1.ValidateSharkfinPolicyRequest{
			Policy: "{}", Tests: []*sharkfinv1.SharkfinPolicyTest{{Name: "bob can't write", Username: "bob", Channel: "design", Action: "write", Expect: "deny"}},
		},
		"sharkfin/v1/validate_sharkfin_policy_response.json": &sharkfinv1.ValidateSharkfinPolicyResponse{
			Policy: policy, Results: []*sharkfinv1.SharkfinPolicyTestResult{{Name: "bob can't write", Got: "allow", Want: "deny"}}, TestsPassed: proto.Bool(false),
		},
		"sharkfin/v1/create_sharkfin_api_key_request.json": &sharkfinv1.CreateSharkfinApiKeyRequest{
			Name: "build", Principal: "helper", Scopes: []string{"agent-build"}, ExpiresAt: timestamppb.New(firedAt),
		},
		"sharkfin/v1/release_message_sender_hold_request.json": &sharkfinv1.ReleaseMessageSenderHoldRequest{MessageId: 4821, Generation: 3},
		"sharkfin/v1/user_presence.json": &sharkfinv1.UserPresence{
			Username: "helper", Type: "agent", Online: true, State: "working", WorkItem: "wi_1", LastSeen: timestamppb.New(firedAt),
			Connections: &sharkfinv1.PresenceConnections{Ws: 1, Watch: 2}, ResolvedHandle: "design",
		},
		"sharkfin/v1/my_metadata_response.json": &sharkfinv1.MyMetadataResponse{
			Username: "helper", Metadata: &sharkfinv1.PublishedMetadata{Model: proto.String("example-model"), HoldTarget: proto.String("agent:helper"), Label: proto.String("")},
		},
		"sharkfin/v1/reaction_wake_modes.json": &sharkfinv1.ReactionWakeModes{Mode: "opted_in", Channels: map[string]string{"design": "all"}},
		"sharkfin/v1/list_channel_watches_response.json": &sharkfinv1.ListChannelWatchesResponse{Watches: []*sharkfinv1.ChannelWatch{
			{Channel: "design", ChannelUuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10", NotifyLevel: "all", NotifyCritical: true, ExpiresAt: at, RemainingSeconds: 90},
			{Channel: "general", NotifyLevel: "mentions"},
		}},
		"sharkfin/v1/sharkfin_health.json": &sharkfinv1.SharkfinHealth{Status: "degraded", Version: "v1.2.3", Checks: map[string]*sharkfinv1.SharkfinHealthCheck{
			"database":      {Status: "ok", LatencyMs: proto.Float64(0.25)},
			"notifications": {Status: "degraded", Error: "delivery failed at " + at},
		}},
	}
}

// Every field of the bodies as Sharkfin's handlers read and write them
// (pkg/daemon, pkg/policy and pkg/seqrewrite at d7fc007).
func TestSharkfinAdminBodies(t *testing.T) {
	const (
		at       = `"2026-12-20T15:21:58Z"`
		revision = `"version":7,"updated_by":"u","note":"n","created_at":` + at
		policy   = `{"groups":{"g":["a"],"empty":[]},"channels":[{"channel":"c","read":["r"],"write":["w"],"share":["s"],"manage":["m"]}],` +
			`"public_channels":{"read":["r"],"write":["w"]},"handles":[{"handle":"h","claim":["c"]}],` +
			`"autocomplete":{"hide_handle_holders":true,"hide":["type:agent"]},"wake":{"subscribers":["s"],"callers":["c"],"targets":["t"]},` +
			`"prompts":{"resolvers":["r"]},"dms":[{"from":["f"],"to":["t"]}],"directory":{"read":["r"]}}`
		key      = `{"id":"k","name":"n","principal":"p","key_prefix":"x","scopes":["s"],"expires_at":` + at + `,"revoked_at":` + at + `,"last_used_at":` + at + `,"created_at":` + at + `,"key":"example"}`
		presence = `{"username":"u","type":"agent","online":true,"state":"idle","work_item":"w","last_seen":` + at + `,"connections":{"ws":1,"watch":2,"presence":true},"resolved_handle":"h","avatar_ref":"v","status":{"text":"t","emoji":"e","expires_at":` + at + `}}`
		metadata = `{"model":"","requested_model":"b","resolved_model":"c","provider":"d","account":"e","profile_revision":"6","harness":"g","harness_version":"h","runtime":"i","adjutant_version":"j","hold_target":"agent:k","label":"l"}`
	)
	for _, c := range []struct {
		body    string
		msg     proto.Message
		without string
	}{
		// admin_api.proto
		{`{"identities":[{"id":"i","username":"u","display_name":"d","type":"user","role":"r","deactivated":true,"deactivated_at":` + at + `}]}`, &sharkfinv1.ListChatIdentitiesResponse{}, ""},
		{`{"role":"r"}`, &sharkfinv1.SetChatIdentityRoleRequest{}, ""},
		{`{"username":"u","role":"r"}`, &sharkfinv1.SetChatIdentityRoleResponse{}, ""},
		{`{"type":"agent"}`, &sharkfinv1.SetChatIdentityTypeRequest{}, ""},
		{`{"username":"u","type":"agent"}`, &sharkfinv1.SetChatIdentityTypeResponse{}, ""},
		{`{"username":"u","deactivated":true,"deactivated_at":` + at + `}`, &sharkfinv1.ChatIdentityActivation{}, ""},
		{`{"issuer":"https://id.example.com/","subject":"s"}`, &sharkfinv1.DeactivateExternalIdentityRequest{}, ""},
		{`{"roles":[{"name":"n","built_in":true,"permissions":["p"]}]}`, &sharkfinv1.ListChatRolesResponse{}, ""},
		{`{"key":"k","value":"v"}`, &sharkfinv1.SetServerSettingResponse{}, ""},
		{`{"cutoff_max_id":9,"channels":{"c":{"9":2,"8":1}}}`, &sharkfinv1.MessageSeqMap{}, ""},
		{`{"cutoff_max_id":9,"dry_run":false,"force":true}`, &sharkfinv1.RewriteMessageRefsRequest{}, ""},
		{`{"cutoff_max_id":9,"dry_run":true,"applied":true,"scanned":3,"changed_messages":2,"replacements":4,"samples":[{"id":8,"before":"b","after":"a"}],"previous_cutoff":"7"}`, &sharkfinv1.RewriteMessageRefsResponse{}, ""},

		// policy_api.proto
		{`{"source":"file","path":"p","policy_raw":"{}","policy":` + policy + `,` + revision + `}`, &sharkfinv1.GetSharkfinPolicyResponse{}, ""},
		{policy, &sharkfinv1.SharkfinPolicy{}, ""},
		{`{"policy":"{}","note":"n"}`, &sharkfinv1.SetSharkfinPolicyRequest{}, ""},
		{`{"source":"db",` + revision + `}`, &sharkfinv1.SetSharkfinPolicyResponse{}, ""},
		{`{"policy":"{}","tests":[{"name":"n","subject":"s","username":"u","groups":["g"],"channel_uuid":"i","channel":"c","public":true,"action":"dm","target":"t","expect":"deny"}]}`, &sharkfinv1.ValidateSharkfinPolicyRequest{}, ""},
		{`{"valid":true,"policy":` + policy + `,"tests_passed":true}`, &sharkfinv1.ValidateSharkfinPolicyResponse{}, "error results"},
		{`{"error":"e"}`, &sharkfinv1.ValidateSharkfinPolicyResponse{}, "valid policy results tests_passed"},
		{`{"policy":"{}","note":"n"}`, &sharkfinv1.ImportSharkfinPolicyRequest{}, ""},
		{`{"source":"db","active_in_memory":true,` + revision + `}`, &sharkfinv1.ImportSharkfinPolicyResponse{}, ""},
		{`{"revisions":[{` + revision + `}]}`, &sharkfinv1.ListSharkfinPolicyRevisionsResponse{}, ""},

		// api_key.proto and agent_hold.proto
		{key, &sharkfinv1.SharkfinApiKey{}, ""},
		{`{"keys":[` + key + `]}`, &sharkfinv1.ListSharkfinApiKeysResponse{}, ""},
		{`{"name":"n","principal":"p","scopes":["s"],"expires_at":` + at + `}`, &sharkfinv1.CreateSharkfinApiKeyRequest{}, ""},
		{`{"message_id":4821,"reason":"r"}`, &sharkfinv1.HoldMessageSenderRequest{}, ""},
		{`{"message_id":4821,"generation":3}`, &sharkfinv1.ReleaseMessageSenderHoldRequest{}, ""},

		// me_api.proto
		{presence, &sharkfinv1.UserPresence{}, ""},
		{`{"users":[` + presence + `]}`, &sharkfinv1.ListUserPresenceResponse{}, ""},
		{metadata, &sharkfinv1.PublishedMetadata{}, ""},
		{`{"username":"u","metadata":` + metadata + `}`, &sharkfinv1.MyMetadataResponse{}, ""},
		{`{"username":"u","metadata":{}}`, &sharkfinv1.MyMetadataResponse{}, ""},
		{`{"desktop_mode":"all","mobile_mode":"none","default_channel_notify_level":"mentions"}`, &sharkfinv1.NotificationModes{}, ""},
		{`{"mode":"all","channels":{"c":"none"}}`, &sharkfinv1.ReactionWakeModes{}, ""},
		{`{"mode":"default","channel":"c"}`, &sharkfinv1.SetReactionWakeModeRequest{}, ""},
		{`{"watches":[{"channel":"c","channel_uuid":"u","notify_level":"all","notify_critical":true,"expires_at":` + at + `,"remaining_seconds":90}]}`, &sharkfinv1.ListChannelWatchesResponse{}, ""},

		// health.proto
		{`{"status":"ok","version":"v","checks":{"database":{"status":"ok","latency_ms":0,"detail":"d","error":"e"}}}`, &sharkfinv1.SharkfinHealth{}, ""},
	} {
		checkFullBody(t, c.body, c.msg, c.without)
	}
}

// Bodies that Sharkfin writes otherwise than the wire helpers.
func TestSharkfinAdminTodaysBodies(t *testing.T) {
	// Go field names, and false where the helpers leave a field out.
	decodeReencode(t, `{"valid":false,"results":[{"Name":"n","Passed":true,"Got":"allow","Want":"allow"}],"tests_passed":false}`,
		&sharkfinv1.ValidateSharkfinPolicyResponse{}, `{"results":[{"name":"n","passed":true,"got":"allow","want":"allow"}],"tests_passed":false}`)
	// No policy.
	decodeReencode(t, `{"source":"none","version":0,"policy_raw":"","policy":null}`, &sharkfinv1.GetSharkfinPolicyResponse{}, `{"source":"none"}`)
	// A policy without channel rules.
	decodeReencode(t, `{"groups":{},"channels":null}`, &sharkfinv1.SharkfinPolicy{}, `{}`)
	// A role or key list that is null.
	decodeReencode(t, `{"roles":[{"name":"n","built_in":false,"permissions":null}]}`, &sharkfinv1.ListChatRolesResponse{}, `{"roles":[{"name":"n"}]}`)
}

func TestSharkfinAdminSampleRoundTrip(t *testing.T) {
	for name, want := range sharkfinAdminSamples() {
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
