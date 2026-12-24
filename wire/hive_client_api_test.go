package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

// hiveClientSamples are bodies of Hive's agent, team, project and task
// endpoints that only its web UI and CLI call.
func hiveClientSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	settings := func(key string, v *structpb.Value) *structpb.Struct {
		return &structpb.Struct{Fields: map[string]*structpb.Value{key: v}}
	}
	return map[string]proto.Message{
		"hive/v1/update_agent_request.json": &hivev1.UpdateAgentRequest{
			Name: "sample-dev", TeamId: "tm_1", Model: "model-a", Runtime: "claude",
			LeadId: proto.String(""), ToolSet: proto.String("go"),
		},
		"hive/v1/list_agent_replacements_response.json": &hivev1.ListAgentReplacementsResponse{
			Available: true,
			Lock: &hivev1.ReplacementLock{
				AgentId: "sample-dev", Holder: "alice/rollout-1", Reason: "image update",
				ExpiresAt: at, CreatedAt: at, UpdatedAt: at,
			},
			Replacements: []*hivev1.AgentReplacement{{
				Id: "rpl_1", AgentId: "sample-dev", NexusVmId: "vm_1", TargetRevision: 4, State: "applied",
				PrevImage: "agent:v1", TargetImage: "agent:v2", Actor: "alice", Source: "manual",
				Resize: &hivev1.VmResize{
					From: &hivev1.VmSize{Cores: 2, MemoryGib: 4}, To: &hivev1.VmSize{Cores: 4, MemoryGib: 8},
					ResizeFailed: "quota exceeded",
				},
				DrainStartedAt: at, DrainedAt: at, CreatedAt: at, UpdatedAt: at,
			}},
			VerifiedState: &hivev1.AgentVerifiedState{
				AgentId: "sample-dev", VerifiedImage: "agent:v2", LastManagedImage: "agent:v2",
				VerifiedProfile:      &hivev1.VerifiedProfile{Account: "main", Model: "model-a"},
				VerifiedProfileSaved: true, VerifiedProfileRevision: 4, VerifiedAt: at,
				VerifiedSource: "replacement", UpdatedAt: at,
			},
		},
		"hive/v1/agent_profile.json": &hivev1.AgentProfile{
			AgentId: "sample-dev", TeamId: "tm_1",
			Profile: &hivev1.ProfileSpec{
				Model: "model-a", Settings: settings("reasoning_effort", structpb.NewStringValue("high")),
				AllowOverflow: proto.Bool(false),
				AutoSwitch: &hivev1.AutoSwitchSetting{
					Enabled: proto.Bool(true), Accounts: []*hivev1.AutoSwitchAccount{{Account: "main"}, {Account: "spare", Model: "model-b"}},
				},
				UpdatedBy: "alice", UpdatedAt: at,
			},
			TeamDefault: &hivev1.ProfileSpec{Account: "main", Model: "model-b", UpdatedBy: "alice", UpdatedAt: at},
			Effective: &hivev1.EffectiveProfile{
				Account: "main", AccountKind: "claude-acp", Runtime: "claude", Harness: "claude", Provider: "anthropic", Model: "model-a",
				Settings:        settings("reasoning_effort", structpb.NewStringValue("high")),
				ProfileRevision: 4, RestartRequestedRevision: 3, AppliedProfileRevision: proto.Uint32(0), AppliedAt: at,
			},
			RuntimeSwitchable: true, ServedRuntimes: []string{"claude"},
		},
		"hive/v1/put_profile_request.json": &hivev1.PutProfileRequest{
			Account: "main", Model: "model-a", AvoidColdStart: proto.Bool(false),
			AutoSwitch: &hivev1.AutoSwitchSetting{Enabled: proto.Bool(false)}, ApplyImmediately: true,
		},
		"hive/v1/report_applied_profile_request.json": &hivev1.ReportAppliedProfileRequest{
			AppliedProfileRevision: proto.Uint32(4), Runtime: "claude", Harness: "claude", Model: "model-a",
			Runtimes: []string{"claude", "native"},
		},
		"hive/v1/team_record.json": &hivev1.TeamRecord{
			Id: "tm_1", Name: "Sample", Slug: "sample", DisplayName: "Sample team", SharkfinHandle: "sample",
			RolesLocked: true, Memory: "enabled", CreatedAt: at, UpdatedAt: at,
		},
		"hive/v1/project_record.json": &hivev1.ProjectRecord{
			Id: "prj_1", Name: "sample", TeamId: "tm_1", Memory: "disabled", CreatedAt: at, UpdatedAt: at,
		},
		"hive/v1/task_record.json": &hivev1.TaskRecord{
			Id: "tk_1", TeamId: "tm_1", AgentId: "sample-dev", Title: "Add a type", Description: "For tasks",
			Status: "in_progress", FlowTaskRef: "wi_1", CreatedAt: at, UpdatedAt: at,
		},
	}
}

func TestHiveClientSamplesRoundTrip(t *testing.T) {
	for name, want := range hiveClientSamples() {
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

// Bodies as Hive's hand-written structs write them, some with Go field names.
func TestHiveClientReadsTodaysBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	for _, c := range []struct {
		today string
		msg   proto.Message
		want  string
	}{
		{`{"ID":"tm_1","Name":"Sample","Slug":"sample","DisplayName":"S","SharkfinHandle":"","roles_locked":true,"memory":"enabled","CreatedAt":` + at + `,"UpdatedAt":` + at + `}`,
			&hivev1.TeamRecord{},
			`{"id":"tm_1","name":"Sample","slug":"sample","display_name":"S","roles_locked":true,"memory":"enabled","created_at":` + at + `,"updated_at":` + at + `}`},
		{`{"ID":"prj_1","Name":"sample","TeamID":"tm_1","memory":"enabled","CreatedAt":` + at + `,"UpdatedAt":` + at + `}`,
			&hivev1.ProjectRecord{},
			`{"id":"prj_1","name":"sample","team_id":"tm_1","memory":"enabled","created_at":` + at + `,"updated_at":` + at + `}`},
		{`{"ID":"tk_1","TeamID":"tm_1","AgentID":"a","Title":"T","Description":"D","Status":"pending","FlowTaskRef":"wi_1","CreatedAt":` + at + `,"UpdatedAt":` + at + `}`,
			&hivev1.TaskRecord{},
			`{"id":"tk_1","team_id":"tm_1","agent_id":"a","title":"T","description":"D","status":"pending","flow_task_ref":"wi_1","created_at":` + at + `,"updated_at":` + at + `}`},
		{`{"AgentID":"a","PermissionID":"agent:read","ScopeTeamID":"tm_1"}`, &hivev1.AgentPermission{},
			`{"agent_id":"a","permission_id":"agent:read","scope_team_id":"tm_1"}`},
		{`{"$schema":"x","title":"Conflict","status":409,"detail":"locked","holder":"alice","expires_at":` + at + `}`,
			&hivev1.ReplacementLockConflict{},
			`{"title":"Conflict","status":409,"detail":"locked","holder":"alice","expires_at":` + at + `}`},
	} {
		decodeReencode(t, c.today, c.msg, c.want)
	}
}

// A value that means something when it is empty or false stays apart from a
// missing one.
func TestHiveClientPresence(t *testing.T) {
	for _, c := range []struct {
		body string
		msg  proto.Message
	}{
		{`{}`, &hivev1.SwitchAgentRequest{}},
		{`{"enabled":false,"now":true}`, &hivev1.SwitchAgentRequest{}},
		{`{"agent_id":""}`, &hivev1.UpdateTaskRequest{}},
		{`{"lead_id":"","nexus_vm_id":"","tool_set":"","project":""}`, &hivev1.UpdateAgentRequest{}},
		{`{"display_name":"","sharkfin_handle":""}`, &hivev1.UpdateTeamRequest{}},
		{`{"roles_locked":false}`, &hivev1.PatchTeamRequest{}},
		{`{"auto_switch":{"enabled":false}}`, &hivev1.PutProfileRequest{}},
		{`{"settings":{"temperature":null}}`, &hivev1.PutProfileRequest{}},
		{`{"applied_profile_revision":0,"runtime":"claude"}`, &hivev1.ReportAppliedProfileRequest{}},
	} {
		decodeReencode(t, c.body, c.msg, c.body)
	}
}
