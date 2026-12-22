package wire_test

import (
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// decodeReencode decodes today's JSON from a service into m, re-encodes it,
// compares the result with want and checks that want decodes back to m.
func decodeReencode(t *testing.T, today string, m proto.Message, want string) {
	t.Helper()
	if err := wire.Unmarshal([]byte(today), m); err != nil {
		t.Fatalf("decode today's JSON: %v", err)
	}
	got, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != want {
		t.Fatalf("Marshal:\n got %s\nwant %s", got, want)
	}
	back := m.ProtoReflect().New().Interface()
	if err := wire.Unmarshal(got, back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, back) {
		t.Fatalf("round trip mismatch:\n got %v\nwant %v", back, m)
	}
}

func TestHiveTeamDirectoryRoundTrip(t *testing.T) {
	// As Hive sends it today (rest_teams.go): null handle, empty members list.
	today := `{"etag":"ep1-42-0011223344556677","teams":[` +
		`{"id":"team_1","slug":"combine","display_name":"Combine","sharkfin_handle":"combine",` +
		`"members":[{"kind":"agent","principal":"combine-lead","username":"combine-lead","can_hold_handle":true},` +
		`{"kind":"user","principal":"sub-1","username":"kaz","can_hold_handle":false}]},` +
		`{"id":"team_2","slug":"empty","display_name":"Empty","sharkfin_handle":null,"members":[]}]}`
	var dir hivev1.TeamDirectory
	decodeReencode(t, today, &dir,
		`{"etag":"ep1-42-0011223344556677","teams":[`+
			`{"id":"team_1","slug":"combine","display_name":"Combine","sharkfin_handle":"combine",`+
			`"members":[{"kind":"agent","principal":"combine-lead","username":"combine-lead","can_hold_handle":true},`+
			`{"kind":"user","principal":"sub-1","username":"kaz"}]},`+
			`{"id":"team_2","slug":"empty","display_name":"Empty"}]}`)
	if dir.TeamCount != nil {
		t.Errorf("team_count should be absent: %v", dir.GetTeamCount())
	}
	if dir.Teams[1].SharkfinHandle != nil || len(dir.Teams[1].Members) != 0 {
		t.Errorf("team without handle and members: %v", dir.Teams[1])
	}

	// An empty directory with team_count keeps the count; a team without
	// members decodes.
	var empty hivev1.TeamDirectory
	decodeReencode(t, `{"etag":"e","teams":[],"team_count":0}`, &empty, `{"etag":"e","team_count":0}`)
	if empty.TeamCount == nil || empty.GetTeamCount() != 0 {
		t.Errorf("team_count 0 must be present")
	}
	var noMembers hivev1.TeamDirectory
	decodeReencode(t, `{"etag":"e","teams":[{"id":"t","slug":"s","display_name":"S"}],"team_count":1}`, &noMembers,
		`{"etag":"e","teams":[{"id":"t","slug":"s","display_name":"S"}],"team_count":1}`)
}

func TestHiveModelIssuesRoundTrip(t *testing.T) {
	// As Hive sends it today (model_issues.go); Go writes the zone offset.
	today := `{"issues":[{"id":"mi_0123456789abcdef","account":"claude-work","model":"claude-old",` +
		`"display_name":"Claude Old","reason":"unavailable","since":"2026-12-20T10:00:00.5+01:00",` +
		`"url":"https://hive.example/model-issues/mi_0123456789abcdef",` +
		`"teams":[{"id":"team_1","name":"Flow","inheriting_agents":3}],` +
		`"agents":[{"id":"agt_1","name":"flow-lead","team_id":"team_1"}]},` +
		`{"id":"mi_fedcba9876543210","account":"a","model":"m","reason":"hidden","since":"2026-12-20T09:00:00Z",` +
		`"teams":[{"id":"team_2","name":"Empty","inheriting_agents":0}],"agents":[]}]}`
	var got hivev1.ListModelIssuesResponse
	decodeReencode(t, today, &got,
		`{"issues":[{"id":"mi_0123456789abcdef","account":"claude-work","model":"claude-old",`+
			`"display_name":"Claude Old","reason":"unavailable","since":"2026-12-20T09:00:00.500Z",`+
			`"url":"https://hive.example/model-issues/mi_0123456789abcdef",`+
			`"teams":[{"id":"team_1","name":"Flow","inheriting_agents":3}],`+
			`"agents":[{"id":"agt_1","name":"flow-lead","team_id":"team_1"}]},`+
			`{"id":"mi_fedcba9876543210","account":"a","model":"m","reason":"hidden","since":"2026-12-20T09:00:00Z",`+
			`"teams":[{"id":"team_2","name":"Empty"}]}]}`)
	if got.Issues[0].Teams[0].GetInheritingAgents() != 3 {
		t.Errorf("inheriting_agents: %v", got.Issues[0].Teams[0])
	}
	var none hivev1.ListModelIssuesResponse
	decodeReencode(t, `{"issues":[]}`, &none, `{}`)
}

func TestFlowSearchWorkItemsRoundTrip(t *testing.T) {
	// As Flow sends it today (rest_search.go): status with spaces, free-form
	// due_at, is_terminal false sent, pr with an int64 number.
	today := `{"items":[{"id":"wi_6450fabc","title":"Add types","instance_id":"ins_1","instance_name":"proto-sdlc",` +
		`"template_id":"tpl_1","current_step_id":"stp_df_in_progress","status":"In progress","tone":"info",` +
		`"step_type":"task","is_terminal":false,"assigned_agent_id":"agt_1","action_kind":"","priority":"high",` +
		`"requester":"workfort-lead","due_at":"2026-12-24","action_urls_count":2,"url":"/flow/items/wi_6450fabc",` +
		`"created_at":"2026-12-20T10:00:00Z","updated_at":"2026-12-21T20:57:44.112368558Z",` +
		`"pr":{"forge":"github","repo":"Work-Fort/Proto","number":17,"url":"https://github.com/Work-Fort/Proto/pull/17",` +
		`"state":"open","combine_repo":"proto","combine_branch":"feat/x"}},` +
		`{"id":"wi_2","title":"Done","instance_id":"ins_1","instance_name":"proto-sdlc","current_step_id":"stp_done",` +
		`"is_terminal":true,"action_kind":"","priority":"normal","url":"/flow/items/wi_2","updated_at":"2026-12-21T00:00:00Z"}],` +
		`"total":40}`
	var got flowv1.SearchWorkItemsResponse
	decodeReencode(t, today, &got,
		`{"items":[{"id":"wi_6450fabc","title":"Add types","instance_id":"ins_1","instance_name":"proto-sdlc",`+
			`"template_id":"tpl_1","current_step_id":"stp_df_in_progress","status":"In progress","tone":"info",`+
			`"step_type":"task","is_terminal":false,"assigned_agent_id":"agt_1","priority":"high",`+
			`"requester":"workfort-lead","due_at":"2026-12-24","action_urls_count":2,"url":"/flow/items/wi_6450fabc",`+
			`"created_at":"2026-12-20T10:00:00Z","updated_at":"2026-12-21T20:57:44.112368558Z",`+
			`"pr":{"forge":"github","repo":"Work-Fort/Proto","number":17,"url":"https://github.com/Work-Fort/Proto/pull/17",`+
			`"state":"open","combine_repo":"proto","combine_branch":"feat/x"}},`+
			`{"id":"wi_2","title":"Done","instance_id":"ins_1","instance_name":"proto-sdlc","current_step_id":"stp_done",`+
			`"is_terminal":true,"priority":"normal","url":"/flow/items/wi_2","updated_at":"2026-12-21T00:00:00Z"}],`+
			`"total":40}`)
	if got.Items[0].IsTerminal == nil || got.Items[0].GetIsTerminal() {
		t.Errorf("is_terminal false must be present")
	}
	if got.Items[1].Pr != nil {
		t.Errorf("pr should be absent")
	}

	// No matches: empty items with total 0 keeps total.
	var empty flowv1.SearchWorkItemsResponse
	decodeReencode(t, `{"items":[],"total":0}`, &empty, `{"total":0}`)
	if empty.Total == nil || len(empty.Items) != 0 {
		t.Errorf("empty result: %v", &empty)
	}
}

func TestSharkfinWakeEventRoundTrip(t *testing.T) {
	// The data: line of an offline_mention event as Sharkfin sends it today
	// (wake_stream.go): seq and message_id are JSON numbers.
	today := `{"event":"offline_mention","target":"flow-dev","target_id":"idn_1","target_type":"agent",` +
		`"resolved_handle":"flow","from":"kaz","from_type":"user","channel":"flow","channel_uuid":"6f1c",` +
		`"channel_type":"public","seq":1234,"message_id":98765,"body":"@flow ping","sent_at":"2026-12-21T20:00:00Z"}`
	var got sharkfinv1.WakeEvent
	decodeReencode(t, today, &got,
		`{"event":"offline_mention","target":"flow-dev","target_id":"idn_1","target_type":"agent",`+
			`"resolved_handle":"flow","from":"kaz","from_type":"user","channel":"flow","channel_uuid":"6f1c",`+
			`"channel_type":"public","seq":"1234","message_id":"98765","body":"@flow ping","sent_at":"2026-12-21T20:00:00Z"}`)
	if got.GetSeq() != 1234 || got.GetMessageId() != 98765 {
		t.Errorf("seq/message_id: %v", &got)
	}

	// Direct mention: resolved_handle left out.
	var direct sharkfinv1.WakeEvent
	if err := wire.Unmarshal([]byte(`{"event":"offline_mention","target":"flow-dev","seq":"5","message_id":6}`), &direct); err != nil {
		t.Fatal(err)
	}
	if direct.ResolvedHandle != nil || direct.GetSeq() != 5 || direct.GetMessageId() != 6 {
		t.Errorf("direct mention: %v", &direct)
	}
	raw, err := wire.Marshal(&direct)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(raw), "resolved_handle") {
		t.Errorf("resolved_handle should be left out: %s", raw)
	}
}

func TestSharkfinChannelTeamRoundTrip(t *testing.T) {
	const team = `{"id":"tm_1","slug":"core","name":"Core Team"}`
	for name, tc := range map[string]struct {
		msg  proto.Message
		json string
	}{
		"set":     {&sharkfinv1.SetChannelTeamRequest{}, `{"channel":"ops","team":"core"}`},
		"clear":   {&sharkfinv1.SetChannelTeamRequest{}, `{"team":""}`},
		"result":  {&sharkfinv1.SetChannelTeamResponse{}, `{"uuid":"6f1c","name":"ops","team":` + team + `}`},
		"cleared": {&sharkfinv1.SetChannelTeamResponse{}, `{"uuid":"6f1c","name":"ops"}`},
		"event":   {&sharkfinv1.ChannelUpdated{}, `{"uuid":"6f1c","name":"ops","public":false,"team":` + team + `}`},
		"caps":    {&sharkfinv1.ClientCapabilities{}, `{"permissions":["history"],"teams":[` + team + `]}`},
	} {
		t.Run(name, func(t *testing.T) { decodeReencode(t, tc.json, tc.msg, tc.json) })
	}

	// Leaving team out is not the same as clearing it.
	var req sharkfinv1.SetChannelTeamRequest
	if err := wire.Unmarshal([]byte(`{"channel":"ops"}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.Team != nil {
		t.Errorf("team should be absent: %v", &req)
	}
}

func TestSharkfinChannelDefaultRoundTrip(t *testing.T) {
	for name, tc := range map[string]struct {
		msg  proto.Message
		json string
	}{
		"on":     {&sharkfinv1.SetChannelDefaultRequest{}, `{"channel":"ops","default":true}`},
		"off":    {&sharkfinv1.SetChannelDefaultRequest{}, `{"default":false}`},
		"result": {&sharkfinv1.SetChannelDefaultResponse{}, `{"uuid":"6f1c","name":"ops","default":false}`},
		"event":  {&sharkfinv1.ChannelUpdated{}, `{"uuid":"6f1c","name":"ops","public":true,"default":false}`},
	} {
		t.Run(name, func(t *testing.T) { decodeReencode(t, tc.json, tc.msg, tc.json) })
	}

	// Leaving default out is not the same as false.
	var req sharkfinv1.SetChannelDefaultRequest
	if err := wire.Unmarshal([]byte(`{"channel":"ops"}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.Default != nil {
		t.Errorf("default should be absent: %v", &req)
	}
}

func TestResolveRefsRoundTrip(t *testing.T) {
	// Flow leaves empty fields out; Hive sends "". Both decode the same.
	flow := `{"refs":{"wi_1":{"id":"wi_1","kind":"work_item","title":"Add types","status":"In progress",` +
		`"tone":"info","url":"/flow/items/wi_1","diagram":"graph TD; a-->b"},` +
		`"stp_1":{"id":"stp_1","kind":"step","title":"Review"}}}`
	hive := `{"refs":{"doc_0011223344556677":{"id":"doc_0011223344556677","kind":"memory_doc","title":"Rule",` +
		`"subtitle":"","status":"team","tone":"","url":"/hive/memory/doc_0011223344556677"}}}`
	var f commonv1.ResolveRefsResponse
	decodeReencode(t, flow, &f,
		`{"refs":{"stp_1":{"id":"stp_1","kind":"step","title":"Review"},`+
			`"wi_1":{"id":"wi_1","kind":"work_item","title":"Add types","url":"/flow/items/wi_1","status":"In progress",`+
			`"tone":"info","diagram":"graph TD; a-->b"}}}`)
	var h commonv1.ResolveRefsResponse
	decodeReencode(t, hive, &h,
		`{"refs":{"doc_0011223344556677":{"id":"doc_0011223344556677","kind":"memory_doc","title":"Rule",`+
			`"url":"/hive/memory/doc_0011223344556677","status":"team"}}}`)
	if h.Refs["doc_0011223344556677"].GetSubtitle() != "" {
		t.Errorf("subtitle")
	}
	var none commonv1.ResolveRefsResponse
	decodeReencode(t, `{"refs":{}}`, &none, `{}`)

	var req commonv1.ResolveRefsRequest
	decodeReencode(t, `{"ids":["wi_1","nope"]}`, &req, `{"ids":["wi_1","nope"]}`)
}
