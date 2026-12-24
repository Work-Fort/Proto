package wire_test

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/durationpb"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	adjutantv1 "github.com/Work-Fort/Proto/gen/go/workfort/adjutant/v1"
	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

var firedAt = time.Date(2026, 12, 17, 8, 30, 0, 0, time.UTC)

func mustStruct(t *testing.T, m map[string]any) *structpb.Struct {
	t.Helper()
	s, err := structpb.NewStruct(m)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

func TestMarshalSnakeCase(t *testing.T) {
	msg := &flowv1.ScheduleFired{
		Meta:       &commonv1.EventMeta{Source: "flow", Subject: "sch_1", TraceId: "tr_1"},
		ScheduleId: "sch_1",
		AgentId:    "agt_1",
		ProjectId:  "prj_1",
		FiredAt:    timestamppb.New(firedAt),
		Attempt:    2,
	}
	got, err := wire.Marshal(msg)
	if err != nil {
		t.Fatal(err)
	}
	want := `{"meta":{"source":"flow","subject":"sch_1","trace_id":"tr_1"},"schedule_id":"sch_1","agent_id":"agt_1","project_id":"prj_1","fired_at":"2026-12-17T08:30:00Z","attempt":2}`
	if string(got) != want {
		t.Fatalf("Marshal:\n got %s\nwant %s", got, want)
	}
	for _, camel := range []string{"scheduleId", "agentId", "traceId", "firedAt"} {
		if strings.Contains(string(got), camel) {
			t.Errorf("output contains camelCase key %q", camel)
		}
	}
}

func TestMarshalIsByteStable(t *testing.T) {
	msg := &commonv1.ServiceManifest{Name: "flow", Label: "Flow", WsPaths: []string{"/ws"}}
	first, err := wire.Marshal(msg)
	if err != nil {
		t.Fatal(err)
	}
	for range 50 {
		again, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(again) != string(first) {
			t.Fatalf("unstable output: %s vs %s", first, again)
		}
	}
}

func TestUnmarshalIgnoresUnknownAndAcceptsCamelCase(t *testing.T) {
	in := `{"schedule_id":"sch_1","agentId":"agt_1","brand_new_field":{"x":1},"attempt":3}`
	var got flowv1.ScheduleFired
	if err := wire.Unmarshal([]byte(in), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetScheduleId() != "sch_1" || got.GetAgentId() != "agt_1" || got.GetAttempt() != 3 {
		t.Fatalf("unexpected decode: %v", &got)
	}
}

func TestUnmarshalAcceptsOffsetTimestamps(t *testing.T) {
	// The Rust bindings (pbjson-types) write Timestamps with "+00:00".
	var got flowv1.ScheduleFired
	if err := wire.Unmarshal([]byte(`{"fired_at":"2026-12-17T08:30:00+00:00"}`), &got); err != nil {
		t.Fatal(err)
	}
	if !got.GetFiredAt().AsTime().Equal(firedAt) {
		t.Fatalf("fired_at: %v", got.GetFiredAt().AsTime())
	}
}

func TestStructListValueAndMapRoundTrip(t *testing.T) {
	attachments, err := structpb.NewList([]any{"a.png", map[string]any{"name": "b.txt", "size": 12.0}})
	if err != nil {
		t.Fatal(err)
	}
	msg := &flowv1.WorkItemTransitioned{
		WorkItemId:   "wi_1",
		FromStepId:   "stp_a",
		ToStepId:     "stp_b",
		Actor:        &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"},
		Labels:       map[string]string{"z": "last", "a": "first"},
		Fields:       mustStruct(t, map[string]any{"combine_branch": "feat/x", "nested": map[string]any{"ok": true}}),
		HookConfig:   mustStruct(t, map[string]any{"bot": "sdlc"}),
		Payload:      mustStruct(t, map[string]any{"count": 3.0, "tags": []any{"x", "y"}}),
		Attachments:  attachments,
		OccurredAt:   timestamppb.New(firedAt),
		TransitionId: "trn_1",
	}
	b, err := wire.Marshal(msg)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(b), `"labels":{"a":"first","z":"last"}`) {
		t.Errorf("map keys not sorted: %s", b)
	}
	if !strings.Contains(string(b), `"hook_config":{"bot":"sdlc"}`) {
		t.Errorf("hook_config not snake_case: %s", b)
	}
	var back flowv1.WorkItemTransitioned
	if err := wire.Unmarshal(b, &back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(msg, &back) {
		t.Fatalf("round trip mismatch:\n got %v\nwant %v", &back, msg)
	}
}

func TestStandardWebhookRoundTrip(t *testing.T) {
	ts := time.Date(2026, 12, 17, 8, 30, 0, 123_000_000, time.FixedZone("x", 3600))
	payload := &flowv1.AgentWake{
		Meta:    &commonv1.EventMeta{Source: "flow", Metadata: mustStruct(t, map[string]any{"k": "v"})},
		WakeId:  "wk_1",
		AgentId: "agt_1",
		Reason:  "schedule",
		Labels:  map[string]string{"team": "flow"},
		Context: mustStruct(t, map[string]any{"why": "heartbeat"}),
	}
	raw, err := wire.MarshalStandardWebhook("agent.wake", ts, payload)
	if err != nil {
		t.Fatal(err)
	}
	wantPrefix := `{"type":"agent.wake","timestamp":"2026-12-17T07:30:00.123Z","data":{"meta":{"source":"flow"`
	if !strings.HasPrefix(string(raw), wantPrefix) {
		t.Fatalf("envelope:\n got %s\nwant prefix %s", raw, wantPrefix)
	}

	// Generic routing through the untyped envelope message.
	var generic commonv1.WebhookEnvelope
	if err := wire.Unmarshal(raw, &generic); err != nil {
		t.Fatal(err)
	}
	if generic.GetType() != "agent.wake" || generic.GetData().GetFields()["wake_id"].GetStringValue() != "wk_1" {
		t.Fatalf("generic envelope decode: %v", &generic)
	}

	typ, peekTS, err := wire.PeekStandardWebhook(raw)
	if err != nil || typ != "agent.wake" || !peekTS.Equal(ts) {
		t.Fatalf("peek: %q %v %v", typ, peekTS, err)
	}

	var back flowv1.AgentWake
	typ, gotTS, err := wire.UnmarshalStandardWebhook(raw, &back)
	if err != nil {
		t.Fatal(err)
	}
	if typ != "agent.wake" || !gotTS.Equal(ts) {
		t.Fatalf("type/timestamp: %q %v", typ, gotTS)
	}
	if !proto.Equal(payload, &back) {
		t.Fatalf("payload mismatch:\n got %v\nwant %v", &back, payload)
	}
}

func TestStandardWebhookIgnoresUnknownEnvelopeAndDataFields(t *testing.T) {
	raw := `{"type":"schedule.fired","timestamp":"2026-12-17T08:30:00Z","extra":1,"data":{"schedule_id":"s","future":[1,2]}}`
	var got flowv1.ScheduleFired
	typ, ts, err := wire.UnmarshalStandardWebhook([]byte(raw), &got)
	if err != nil {
		t.Fatal(err)
	}
	if typ != "schedule.fired" || !ts.Equal(firedAt) || got.GetScheduleId() != "s" {
		t.Fatalf("decode: %q %v %v", typ, ts, &got)
	}
}

func TestStandardWebhookErrors(t *testing.T) {
	if _, err := wire.MarshalStandardWebhook("", firedAt, &flowv1.AgentWake{}); err == nil {
		t.Error("empty type accepted")
	}
	cases := []string{
		`not json`,
		`{"timestamp":"2026-12-17T08:30:00Z","data":{}}`,
		`{"type":"x","timestamp":"yesterday","data":{}}`,
		`{"type":"x","timestamp":"2026-12-17T08:30:00Z"}`,
	}
	for _, c := range cases {
		var dst flowv1.AgentWake
		if _, _, err := wire.UnmarshalStandardWebhook([]byte(c), &dst); err == nil {
			t.Errorf("accepted %s", c)
		}
	}
}

func TestManifestOptionalFields(t *testing.T) {
	status := "ok"
	b, err := wire.Marshal(&commonv1.ServiceManifest{Name: "sharkfin", Status: &status, SetupMode: false})
	if err != nil {
		t.Fatal(err)
	}
	var m map[string]any
	if err := json.Unmarshal(b, &m); err != nil {
		t.Fatal(err)
	}
	if m["status"] != "ok" {
		t.Errorf("status missing: %s", b)
	}
	for _, k := range []string{"metadata", "version", "setup_mode"} {
		if _, ok := m[k]; ok {
			t.Errorf("unset field %q emitted: %s", k, b)
		}
	}
}

func TestManifestCommandsPath(t *testing.T) {
	commands := "/ui/commands.json"
	for _, tc := range []struct {
		msg  *commonv1.ServiceManifest
		want string
	}{
		{&commonv1.ServiceManifest{Name: "flow", CommandsPath: &commands}, `{"name":"flow","commands_path":"/ui/commands.json"}`},
		{&commonv1.ServiceManifest{Name: "flow"}, `{"name":"flow"}`},
	} {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("Marshal:\n got %s\nwant %s", raw, tc.want)
		}
		if strings.Contains(string(raw), "commandsPath") {
			t.Errorf("camelCase key emitted: %s", raw)
		}
		var back commonv1.ServiceManifest
		if err := wire.Unmarshal(raw, &back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, &back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", &back, tc.msg)
		}
	}
	var camel commonv1.ServiceManifest
	if err := wire.Unmarshal([]byte(`{"name":"flow","commandsPath":"/v1/commands"}`), &camel); err != nil {
		t.Fatal(err)
	}
	if camel.GetCommandsPath() != "/v1/commands" {
		t.Fatalf("camelCase decode: %v", &camel)
	}
}

func TestManifestNotificationSounds(t *testing.T) {
	for _, tc := range []struct {
		msg  *commonv1.ServiceManifest
		want string
	}{
		{&commonv1.ServiceManifest{Name: "sharkfin", NotificationSounds: map[string]string{"urgent": "/ui/sounds/urgent.wav", "default": "/ui/sounds/default.wav"}}, `{"name":"sharkfin","notification_sounds":{"default":"/ui/sounds/default.wav","urgent":"/ui/sounds/urgent.wav"}}`},
		{&commonv1.ServiceManifest{Name: "sharkfin"}, `{"name":"sharkfin"}`},
		{&commonv1.ServiceManifest{Name: "sharkfin", NotificationSounds: map[string]string{}}, `{"name":"sharkfin"}`},
	} {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("Marshal:\n got %s\nwant %s", raw, tc.want)
		}
		if strings.Contains(string(raw), "notificationSounds") {
			t.Errorf("camelCase key emitted: %s", raw)
		}
		var back commonv1.ServiceManifest
		if err := wire.Unmarshal(raw, &back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, &back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", &back, tc.msg)
		}
	}
	var camel commonv1.ServiceManifest
	if err := wire.Unmarshal([]byte(`{"name":"sharkfin","notificationSounds":{"ping":"/ping.wav"}}`), &camel); err != nil {
		t.Fatal(err)
	}
	if camel.GetNotificationSounds()["ping"] != "/ping.wav" {
		t.Fatalf("camelCase decode: %v", &camel)
	}
}

func TestNotificationSound(t *testing.T) {
	sound, critical := "urgent", "critical"
	for _, tc := range []struct {
		msg  *commonv1.Notification
		want string
	}{
		{&commonv1.Notification{Id: "n_1", Urgency: "active", Sound: &sound}, `{"id":"n_1","urgency":"active","sound":"urgent"}`},
		{&commonv1.Notification{Id: "n_1", Urgency: "critical", Sound: &critical}, `{"id":"n_1","urgency":"critical","sound":"critical"}`},
		{&commonv1.Notification{Id: "n_1", Urgency: "critical"}, `{"id":"n_1","urgency":"critical"}`},
		{&commonv1.Notification{Id: "n_1", Urgency: "passive"}, `{"id":"n_1","urgency":"passive"}`},
	} {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("Marshal:\n got %s\nwant %s", raw, tc.want)
		}
		var back commonv1.Notification
		if err := wire.Unmarshal(raw, &back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, &back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", &back, tc.msg)
		}
	}
	var unset commonv1.Notification
	if err := wire.Unmarshal([]byte(`{"id":"n_1"}`), &unset); err != nil {
		t.Fatal(err)
	}
	if unset.Sound != nil {
		t.Fatalf("sound should be unset: %v", &unset)
	}
}

func TestCombineUpstreamEventRoundTrip(t *testing.T) {
	ev := &combinev1.UpstreamEvent{
		Meta:         &commonv1.EventMeta{Source: "combine", Subject: "proto", TraceId: "tr_1"},
		Id:           "github:pr:42:merged",
		Seq:          9007199254740993, // > 2^53: must travel as a JSON string
		Source:       "github",
		Repo:         "proto",
		UpstreamRepo: "Work-Fort/Proto",
		Type:         "pull_request",
		Action:       "merged",
		Result:       "success",
		OccurredAt:   timestamppb.New(firedAt),
		RecordedAt:   timestamppb.New(firedAt.Add(time.Second)),
		Backfill:     true,
		Actor:        "kaz",
		CommitSha:    "abc123",
		Branch:       "feat/combine-v1",
		TargetBranch: "master",
		HeadRepo:     "Work-Fort/Proto",
		Number:       42,
		RunId:        "18446744073709551615",
		RunAttempt:   2,
		Labels:       map[string]string{"z": "last", "a": "first"},
		ForgeExtra:   mustStruct(t, map[string]any{"node_id": "PR_kw", "draft": false}),
	}
	b, err := wire.Marshal(ev)
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`"meta":{"source":"combine","subject":"proto","trace_id":"tr_1"}`,
		`"seq":"9007199254740993"`,
		`"upstream_repo":"Work-Fort/Proto"`,
		`"occurred_at":"2026-12-17T08:30:00Z"`,
		`"commit_sha":"abc123"`,
		`"number":42`,
		`"run_id":"18446744073709551615"`,
		`"run_attempt":2`,
		`"target_branch":"master"`,
		`"labels":{"a":"first","z":"last"}`,
		`"forge_extra":{"draft":false,"node_id":"PR_kw"}`,
	} {
		if !strings.Contains(string(b), want) {
			t.Errorf("missing %s in %s", want, b)
		}
	}
	for _, camel := range []string{"upstreamRepo", "forgeExtra", "runAttempt", "commitSha", "targetBranch"} {
		if strings.Contains(string(b), camel) {
			t.Errorf("output contains camelCase key %q", camel)
		}
	}
	var back combinev1.UpstreamEvent
	if err := wire.Unmarshal(b, &back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(ev, &back) {
		t.Fatalf("round trip mismatch:\n got %v\nwant %v", &back, ev)
	}

	// Standard Webhooks envelope.
	raw, err := wire.MarshalStandardWebhook("upstream.pull_request.merged", firedAt, ev)
	if err != nil {
		t.Fatal(err)
	}
	var fromHook combinev1.UpstreamEvent
	typ, _, err := wire.UnmarshalStandardWebhook(raw, &fromHook)
	if err != nil || typ != "upstream.pull_request.merged" {
		t.Fatalf("webhook: %q %v", typ, err)
	}
	if !proto.Equal(ev, &fromHook) {
		t.Fatalf("webhook payload mismatch:\n got %v\nwant %v", &fromHook, ev)
	}

	// Unknown fields are ignored; seq accepts a JSON string or number.
	var page combinev1.UpstreamEventPage
	in := `{"events":[{"id":"e1","seq":"7","future":1}],"feed_id":"f","next_after":7,"oldest_seq":"1","latest_seq":"7","has_more":true,"new_field":[1]}`
	if err := wire.Unmarshal([]byte(in), &page); err != nil {
		t.Fatal(err)
	}
	if len(page.GetEvents()) != 1 || page.GetEvents()[0].GetSeq() != 7 || page.GetNextAfter() != 7 || !page.GetHasMore() {
		t.Fatalf("page decode: %v", &page)
	}
	pb, err := wire.Marshal(&page)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(pb), `"next_after":"7","oldest_seq":"1","latest_seq":"7"`) {
		t.Errorf("page int64 fields not JSON strings: %s", pb)
	}
}

func TestCombineRepoWebhooksRoundTrip(t *testing.T) {
	repo := &combinev1.RepositoryInfo{
		Id:            "repo_1",
		Name:          "proto",
		ProjectName:   "workfort",
		DefaultBranch: "master",
		Private:       true,
		Owner:         &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"},
		HttpUrl:       "https://example.invalid/proto.git",
		Upstream:      "Work-Fort/Proto",
		CreatedAt:     timestamppb.New(firedAt),
	}
	sender := &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"}
	method := "squash"
	pr := &combinev1.PullRequestEvent{
		Meta:       &commonv1.EventMeta{Source: "combine", Subject: "proto"},
		Action:     "merged",
		Repository: repo,
		Sender:     sender,
		PullRequest: &combinev1.PullRequestInfo{
			Number:       7,
			Title:        "feat: x",
			SourceBranch: "feat/x",
			TargetBranch: "master",
			Status:       "merged",
			MergeMethod:  &method,
			MergedBy:     sender,
			HeadSha:      "abc",
			MergedAt:     timestamppb.New(firedAt),
		},
		ForgeExtra: mustStruct(t, map[string]any{"ci": "green"}),
	}
	push := &combinev1.RepoPushed{
		Meta:       &commonv1.EventMeta{Source: "combine"},
		Repository: repo,
		Sender:     sender,
		Ref:        "refs/heads/master",
		BeforeSha:  "000",
		AfterSha:   "abc",
		Commits: []*combinev1.CommitInfo{{
			Sha:    "abc",
			Title:  "feat: x",
			Author: &combinev1.CommitAuthor{Name: "Kaz", Email: "k@example.invalid", Date: timestamppb.New(firedAt)},
		}},
		ForgeExtra: mustStruct(t, map[string]any{"forced": false}),
	}
	for typ, msg := range map[string]proto.Message{"pull_request.merged": pr, "repo.pushed": push} {
		raw, err := wire.MarshalStandardWebhook(typ, firedAt, msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"combine"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range []string{`"repository":{"id":"repo_1"`, `"default_branch":"master"`, `"http_url":`, `"sender":{"id":"u_1"`, `"forge_extra":{`} {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", typ, want, raw)
			}
		}
		back := msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != typ {
			t.Fatalf("%s: %q %v", typ, gotTyp, err)
		}
		if !proto.Equal(msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", typ, back, msg)
		}
	}
	raw, _ := wire.MarshalStandardWebhook("pull_request.merged", firedAt, pr)
	for _, want := range []string{`"pull_request":{"number":7`, `"source_branch":"feat/x"`, `"merge_method":"squash"`, `"merged_by":{`} {
		if !strings.Contains(string(raw), want) {
			t.Errorf("missing %s in %s", want, raw)
		}
	}

	// Unknown envelope and data fields are tolerated.
	unknown := `{"type":"repo.pushed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"ref":"refs/heads/main","repository":{"name":"proto","new":true},"commits":[{"sha":"a","future":{}}],"later":[1]}}`
	var got combinev1.RepoPushed
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(unknown), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetRef() != "refs/heads/main" || got.GetRepository().GetName() != "proto" || got.GetCommits()[0].GetSha() != "a" {
		t.Fatalf("decode: %v", &got)
	}
}

func TestHiveWebhooksRoundTrip(t *testing.T) {
	actor := &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"}
	ctxWindow, maxOut := uint32(200000), uint32(64000)
	disabled := &hivev1.AgentDisabled{
		Meta:       &commonv1.EventMeta{Source: "hive", Subject: "agt_1"},
		AgentId:    "agt_1",
		AgentName:  "flow-dev",
		TeamId:     "team_1",
		Project:    "flow",
		NexusVmId:  "vm_1",
		Step:       "draining",
		Now:        true,
		Actor:      actor,
		Reason:     "quota",
		OccurredAt: timestamppb.New(firedAt),
		Metadata:   mustStruct(t, map[string]any{"queue": "a"}),
	}
	provisioning := &hivev1.AgentProvisioningChanged{
		Meta:                     &commonv1.EventMeta{Source: "hive", Subject: "agt_1"},
		AgentId:                  "agt_1",
		AgentName:                "flow-dev",
		TeamId:                   "team_1",
		Project:                  "flow",
		ChangedSections:          []string{"profile", "tool_set"},
		ProfileRevision:          7,
		RestartRequestedRevision: 7,
		RestartRequested:         true,
		Profile: &hivev1.ProfileRef{
			Account:                  "acct_main",
			AccountKind:              "api",
			Runtime:                  "claude",
			Harness:                  "acp",
			Provider:                 "anthropic",
			Model:                    "claude-opus-5-5",
			Preset:                   "default",
			BaseUrl:                  "https://example.invalid/v1",
			CredentialRef:            "anthropic-main",
			ProfileRevision:          7,
			RestartRequestedRevision: 7,
			ContextWindow:            &ctxWindow,
			MaxOutputTokens:          &maxOut,
			Settings:                 mustStruct(t, map[string]any{"temperature": 0.2, "reasoning_effort": "high", "extra_body": map[string]any{"x": true}}),
		},
		ToolSet:    &hivev1.ToolSetRef{Name: "default", Revision: 3, Env: map[string]string{"TZ": "UTC", "LANG": "C.UTF-8"}},
		Actor:      actor,
		OccurredAt: timestamppb.New(firedAt),
	}
	memory := &hivev1.MemoryUpdated{
		Meta: &commonv1.EventMeta{Source: "hive", Subject: "doc_1"},
		Memory: &hivev1.MemoryRef{
			Id:        "doc_1",
			Scope:     "team",
			Title:     "Rules",
			OwnerId:   "team_1",
			AuthorId:  "u_1",
			UpdatedBy: "u_1",
			UpdatedAt: timestamppb.New(firedAt),
		},
		Action:       "updated",
		DocumentKind: "team_memory",
		Actor:        actor,
		OccurredAt:   timestamppb.New(firedAt),
	}
	replacement := &hivev1.ReplacementStatus{
		Meta:           &commonv1.EventMeta{Source: "hive", Subject: "rpl_1"},
		ReplacementId:  "rpl_1",
		AgentId:        "agt_1",
		AgentName:      "flow-dev",
		TeamId:         "team_1",
		NexusVmId:      "vm_1",
		TargetRevision: 7,
		TargetRuntime:  "claude",
		State:          "rolling_back",
		PrevImage:      "img:1",
		TargetImage:    "img:2",
		Source:         "profile",
		Error:          "verify failed",
		Actor:          actor,
		DrainStartedAt: timestamppb.New(firedAt),
		DrainedAt:      timestamppb.New(firedAt.Add(time.Second)),
		CreatedAt:      timestamppb.New(firedAt),
		UpdatedAt:      timestamppb.New(firedAt.Add(2 * time.Second)),
	}
	rollout := &hivev1.RolloutStatus{
		Meta:               &commonv1.EventMeta{Source: "hive", Subject: "rol_1"},
		RolloutId:          "rol_1",
		State:              "running",
		Account:            "acct_main",
		Model:              "claude-opus-5-5",
		Scope:              "team",
		TeamId:             "team_1",
		Actor:              actor,
		ConfirmedAllAgents: true,
		Switched:           1,
		Total:              2,
		Agents: []*hivev1.RolloutAgentEntry{
			{AgentId: "agt_1", AgentName: "flow-dev", TeamId: "team_1", Action: "switch", Status: "switched", FromAccount: "acct_old", FromModel: "m1", ToModel: "claude-opus-5-5", ReplacementId: "rpl_1", UpdatedAt: timestamppb.New(firedAt)},
			{AgentId: "agt_2", Action: "skip", Status: "skipped", Reason: "disabled"},
		},
		CreatedAt: timestamppb.New(firedAt),
		UpdatedAt: timestamppb.New(firedAt),
	}

	cases := []struct {
		typ   string
		msg   proto.Message
		wants []string
	}{
		{"agent.disabled", disabled, []string{`"agent_id":"agt_1"`, `"nexus_vm_id":"vm_1"`, `"step":"draining"`, `"now":true`, `"occurred_at":"2026-12-17T08:30:00Z"`, `"metadata":{"queue":"a"}`}},
		{"agent.provisioning_changed", provisioning, []string{
			`"changed_sections":["profile","tool_set"]`, `"profile_revision":7`, `"restart_requested_revision":7`, `"restart_requested":true`,
			`"account_kind":"api"`, `"base_url":"https://example.invalid/v1"`, `"credential_ref":"anthropic-main"`,
			`"context_window":200000`, `"max_output_tokens":64000`, `"reasoning_effort":"high"`, `"extra_body":{"x":true}`,
			`"tool_set":{"name":"default","revision":3,"env":{"LANG":"C.UTF-8","TZ":"UTC"}}`,
		}},
		{"memory.updated", memory, []string{`"memory":{"id":"doc_1","scope":"team"`, `"owner_id":"team_1"`, `"updated_by":"u_1"`, `"document_kind":"team_memory"`}},
		{"replacement.updated", replacement, []string{`"replacement_id":"rpl_1"`, `"target_revision":7`, `"state":"rolling_back"`, `"prev_image":"img:1"`, `"drain_started_at":`, `"drained_at":"2026-12-17T08:30:01Z"`}},
		{"rollout.progress", rollout, []string{`"rollout_id":"rol_1"`, `"confirmed_all_agents":true`, `"switched":1`, `"total":2`, `"agents":[{"agent_id":"agt_1"`, `"from_account":"acct_old"`, `"to_model":"claude-opus-5-5"`}},
	}
	for _, tc := range cases {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"hive"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, camel := range []string{"agentId", "credentialRef", "contextWindow", "toolSet", "documentKind", "replacementId", "rolloutId", "occurredAt"} {
			if strings.Contains(string(raw), camel) {
				t.Errorf("%s: camelCase key %q in %s", tc.typ, camel, raw)
			}
		}
		for _, secret := range []string{"prev_env", "api_key"} {
			if strings.Contains(string(raw), secret) {
				t.Errorf("%s: %q in %s", tc.typ, secret, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// Absent optional integers stay absent; unknown envelope and data fields
	// are tolerated (including an unexpected prev_env from a newer emitter).
	unknown := `{"type":"agent.provisioning_changed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agent_id":"agt_1","profile":{"model":"m","profile_revision":2,"future":{}},"tool_set":{"name":"t","env":{"A":"b"}},"prev_env":{"K":"v"},"later":[1]}}`
	var got hivev1.AgentProvisioningChanged
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(unknown), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetAgentId() != "agt_1" || got.GetProfile().GetModel() != "m" || got.GetProfile().GetProfileRevision() != 2 || got.GetToolSet().GetEnv()["A"] != "b" {
		t.Fatalf("decode: %v", &got)
	}
	if got.GetProfile().ContextWindow != nil || got.GetProfile().MaxOutputTokens != nil {
		t.Fatalf("optional integers should be unset: %v", got.GetProfile())
	}
	out, err := wire.Marshal(got.GetProfile())
	if err != nil {
		t.Fatal(err)
	}
	if string(out) != `{"model":"m","profile_revision":2}` {
		t.Fatalf("profile: %s", out)
	}
}

func TestSharkfinWebhooksRoundTrip(t *testing.T) {
	sender := &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user", Subject: "sub_1"}
	width, height := int32(640), int32(480)
	duration := int64(9007199254740993)
	thread := "msg_0"
	surfaces, err := structpb.NewList([]any{map[string]any{"surfaceUpdate": map[string]any{"surfaceId": "q1"}}})
	if err != nil {
		t.Fatal(err)
	}
	posted := &sharkfinv1.MessagePosted{
		Meta:               &commonv1.EventMeta{Source: "sharkfin", Subject: "msg_1"},
		MessageId:          "msg_1",
		Seq:                9007199254740993,
		Channel:            "workfort",
		ChannelUuid:        "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
		ChannelType:        "channel",
		ChannelPublic:      true,
		Sender:             sender,
		Body:               "hello @flow-dev",
		Mentions:           []string{"flow-dev"},
		MentionIdentityIds: []string{"idn_1"},
		MentionsExplicit:   true,
		ThreadId:           &thread,
		Attachments: []*sharkfinv1.AttachmentBrief{
			{Id: "att_1", Filename: "a.png", ContentType: "image/png", SizeBytes: 1024, Width: &width, Height: &height},
			{Id: "att_2", Filename: "b.ogg", ContentType: "audio/ogg", SizeBytes: 2048, DurationMs: &duration},
		},
		SentAt:       timestamppb.New(firedAt),
		Metadata:     mustStruct(t, map[string]any{"sender_metadata": map[string]any{"bot": true}}),
		A2UiSurfaces: surfaces,
		Labels:       map[string]string{"source": "cli"},
	}
	handle := &sharkfinv1.HandleChanged{
		Meta:           &commonv1.EventMeta{Source: "sharkfin", Subject: "sharkfin"},
		Slug:           "sharkfin",
		Mode:           "exclusive",
		Holder:         "sharkfin-lead",
		PreviousHolder: "old-lead",
		Changed:        true,
		Action:         "handed_off",
		Actor:          sender,
		OccurredAt:     timestamppb.New(firedAt),
		Metadata:       mustStruct(t, map[string]any{"reason": "rotation"}),
	}
	other, replyID, replySeq := "maybe", "msg_3", int64(43)
	responded := &sharkfinv1.A2UIResponded{
		Meta:           &commonv1.EventMeta{Source: "sharkfin", Subject: "msg_2"},
		Channel:        "workfort",
		ChannelUuid:    "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
		ChannelType:    "dm",
		MessageId:      "msg_2",
		Seq:            42,
		Responder:      sender,
		Choices:        []string{"A"},
		OtherText:      &other,
		Summary:        "A - Ship it",
		ReplyMessageId: &replyID,
		ReplySeq:       &replySeq,
		RespondedAt:    timestamppb.New(firedAt),
		A2UiSurfaces:   surfaces,
		Metadata:       mustStruct(t, map[string]any{"locked": true}),
	}

	cases := []struct {
		typ   string
		msg   proto.Message
		wants []string
	}{
		{"message.posted", posted, []string{
			`"message_id":"msg_1"`, `"seq":"9007199254740993"`, `"channel_uuid":"6f1c7a3e-`, `"channel_type":"channel"`, `"channel_public":true`,
			`"sender":{"id":"u_1","username":"kaz","kind":"user","subject":"sub_1"}`, `"mention_identity_ids":["idn_1"]`, `"mentions_explicit":true`, `"thread_id":"msg_0"`,
			`{"id":"att_1","filename":"a.png","content_type":"image/png","size_bytes":"1024","width":640,"height":480}`,
			`"duration_ms":"9007199254740993"`, `"sent_at":"2026-12-17T08:30:00Z"`, `"metadata":{"sender_metadata":{"bot":true}}`,
			`"a2ui_surfaces":[{"surfaceUpdate":{"surfaceId":"q1"}}]`, `"labels":{"source":"cli"}`,
		}},
		{"handle.changed", handle, []string{`"slug":"sharkfin"`, `"mode":"exclusive"`, `"holder":"sharkfin-lead"`, `"previous_holder":"old-lead"`, `"changed":true`, `"action":"handed_off"`, `"occurred_at":"2026-12-17T08:30:00Z"`}},
		{"a2ui.responded", responded, []string{`"channel_type":"dm"`, `"seq":"42"`, `"responder":{"id":"u_1"`, `"choices":["A"]`, `"other_text":"maybe"`, `"summary":"A - Ship it"`, `"reply_message_id":"msg_3"`, `"reply_seq":"43"`, `"responded_at":"2026-12-17T08:30:00Z"`, `"a2ui_surfaces":[`, `"metadata":{"locked":true}`}},
	}
	for _, tc := range cases {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"sharkfin"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, camel := range []string{"messageId", "channelUuid", "sizeBytes", "a2uiSurfaces", "previousHolder", "replySeq", "otherText", "sentAt", "respondedAt"} {
			if strings.Contains(string(raw), camel) {
				t.Errorf("%s: camelCase key %q in %s", tc.typ, camel, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// Unknown envelope and data fields are tolerated; absent optionals stay
	// unset; int64 accepts both JSON strings and numbers.
	unknown := `{"type":"message.posted","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"message_id":"msg_1","seq":7,"attachments":[{"id":"att_1","size_bytes":"5","signed_url":"https://example.invalid/x"}],"future":{"a":[1]}}}`
	var got sharkfinv1.MessagePosted
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(unknown), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetMessageId() != "msg_1" || got.GetSeq() != 7 || got.GetAttachments()[0].GetSizeBytes() != 5 {
		t.Fatalf("decode: %v", &got)
	}
	if got.ThreadId != nil || got.GetAttachments()[0].Width != nil || got.GetAttachments()[0].DurationMs != nil {
		t.Fatalf("optionals should be unset: %v", &got)
	}
	var gotA sharkfinv1.A2UIResponded
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"a2ui.responded","timestamp":"2026-12-17T08:30:00Z","data":{"messageId":"msg_2","choices":["B"],"extra":true}}`), &gotA); err != nil {
		t.Fatal(err)
	}
	if gotA.GetMessageId() != "msg_2" || gotA.GetChoices()[0] != "B" || gotA.OtherText != nil || gotA.ReplySeq != nil {
		t.Fatalf("decode: %v", &gotA)
	}
}

func TestA2UIRespondedSourceRoundTrip(t *testing.T) {
	flow := "flow"
	for _, tc := range []struct {
		name   string
		source *string
	}{
		{"resolved by a service", &flow},
		{"answered in Sharkfin", nil},
	} {
		t.Run(tc.name, func(t *testing.T) {
			msg := &sharkfinv1.A2UIResponded{
				Meta:      &commonv1.EventMeta{Source: "sharkfin", Subject: "msg_2"},
				MessageId: "msg_2",
				Choices:   []string{"A"},
				Source:    tc.source,
			}
			raw, err := wire.MarshalStandardWebhook("a2ui.responded", firedAt, msg)
			if err != nil {
				t.Fatal(err)
			}
			var env struct {
				Data map[string]json.RawMessage `json:"data"`
			}
			if err := json.Unmarshal(raw, &env); err != nil {
				t.Fatal(err)
			}
			got, present := env.Data["source"]
			if present != (tc.source != nil) {
				t.Fatalf("source present = %v in %s", present, raw)
			}
			if present && string(got) != `"flow"` {
				t.Fatalf("source = %s, want \"flow\"", got)
			}
			var back sharkfinv1.A2UIResponded
			if _, _, err := wire.UnmarshalStandardWebhook(raw, &back); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(msg, &back) {
				t.Fatalf("mismatch:\n got %v\nwant %v", &back, msg)
			}
		})
	}
}

func TestPylonWireRoundTrip(t *testing.T) {
	notif, version, uiHash, commands := "/api/notifications", "v1.2.3", "abc123", "/v1/commands"
	entry := &pylonv1.ServiceEntry{
		Name:               "flow",
		Label:              "Flow",
		Route:              "/flow",
		BaseUrl:            "http://flow:8080",
		Ui:                 true,
		Connected:          true,
		SetupMode:          false,
		AdminOnly:          true,
		Display:            "nav",
		WsPaths:            []string{"/ws"},
		NotificationPath:   &notif,
		Version:            &version,
		UiHash:             &uiHash,
		Metadata:           mustStruct(t, map[string]any{"icon": "flow"}),
		CommandsPath:       &commands,
		NotificationSounds: map[string]string{"default": "/ui/sounds/default.wav"},
	}
	list := &pylonv1.ServiceList{Services: []*pylonv1.ServiceEntry{entry, {Name: "hive", BaseUrl: "http://hive:8080"}}}
	fort := "home"
	discovery := &pylonv1.DiscoveryResponse{
		Fort: &fort,
		Oidc: &pylonv1.OidcDiscovery{IssuerUrl: "https://id.example.invalid", ClientId: "scope", Scopes: []string{"openid", "profile"}},
	}
	for _, tc := range []struct {
		msg   proto.Message
		wants []string
	}{
		{list, []string{
			`{"services":[{"name":"flow","label":"Flow","route":"/flow","base_url":"http://flow:8080","ui":true,"connected":true,"admin_only":true,"display":"nav","ws_paths":["/ws"],"notification_path":"/api/notifications","version":"v1.2.3","ui_hash":"abc123","metadata":{"icon":"flow"},"commands_path":"/v1/commands","notification_sounds":{"default":"/ui/sounds/default.wav"}}`,
			`{"name":"hive","base_url":"http://hive:8080"}]}`,
		}},
		{discovery, []string{`{"fort":"home","oidc":{"issuer_url":"https://id.example.invalid","client_id":"scope","scopes":["openid","profile"]}}`}},
	} {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("missing %s in %s", want, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", back, tc.msg)
		}
	}

	// Unknown fields are tolerated and absent optionals stay unset.
	var gotList pylonv1.ServiceList
	if err := wire.Unmarshal([]byte(`{"services":[{"name":"flow","baseUrl":"http://flow:8080","future":true}],"next":"x"}`), &gotList); err != nil {
		t.Fatal(err)
	}
	if s := gotList.GetServices()[0]; s.GetName() != "flow" || s.GetBaseUrl() != "http://flow:8080" || s.Version != nil || s.UiHash != nil || s.NotificationPath != nil || s.CommandsPath != nil || len(s.NotificationSounds) != 0 || s.GetDisplay() != "" {
		t.Fatalf("decode: %v", &gotList)
	}
	var gotDisc pylonv1.DiscoveryResponse
	if err := wire.Unmarshal([]byte(`{"oidc":{"issuer_url":"https://id.example.invalid","extra":1},"x":[1]}`), &gotDisc); err != nil {
		t.Fatal(err)
	}
	if gotDisc.Fort != nil || gotDisc.GetOidc().GetIssuerUrl() != "https://id.example.invalid" {
		t.Fatalf("decode: %v", &gotDisc)
	}
}

func TestPylonWebhooksRoundTrip(t *testing.T) {
	notif := "/api/notifications"
	entry := &pylonv1.ServiceEntry{Name: "flow", Label: "Flow", Route: "/flow", BaseUrl: "http://flow:8080", Ui: true, Connected: true, WsPaths: []string{"/ws"}, NotificationPath: &notif}
	okStatus, errStatus := uint32(267), uint32(502)
	connected := &pylonv1.ServiceConnected{
		Meta:       &commonv1.EventMeta{Source: "pylon", Subject: "svc_flow"},
		ServiceId:  "svc_flow",
		Service:    entry,
		HttpStatus: &okStatus,
		OccurredAt: timestamppb.New(firedAt),
		Labels:     map[string]string{"fort": "home"},
		Metadata:   mustStruct(t, map[string]any{"probe_ms": 12}),
	}
	disconnected := &pylonv1.ServiceDisconnected{
		Meta:       &commonv1.EventMeta{Source: "pylon", Subject: "svc_flow"},
		ServiceId:  "svc_flow",
		Name:       "flow",
		BaseUrl:    "http://flow:8080",
		Reason:     "http_error",
		HttpStatus: &errStatus,
		OccurredAt: timestamppb.New(firedAt),
		Labels:     map[string]string{"fort": "home"},
		Metadata:   mustStruct(t, map[string]any{"attempts": 3}),
	}
	fort, theme, skin := "home", "dark", "void"
	updated := &pylonv1.ThemeUpdated{
		Meta:       &commonv1.EventMeta{Source: "pylon", Subject: "home"},
		Fort:       &fort,
		Theme:      &commonv1.ThemePayload{Theme: &theme, Skin: &skin, Knobs: mustStruct(t, map[string]any{"accent": "#ff00aa"})},
		Actor:      &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"},
		OccurredAt: timestamppb.New(firedAt),
		Metadata:   mustStruct(t, map[string]any{"via": "api"}),
	}
	cleared := &pylonv1.ThemeUpdated{
		Meta:       &commonv1.EventMeta{Source: "pylon", Subject: "home"},
		Fort:       &fort,
		Cleared:    true,
		Actor:      &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"},
		OccurredAt: timestamppb.New(firedAt),
	}

	cases := []struct {
		typ   string
		msg   proto.Message
		wants []string
	}{
		{"service.connected", connected, []string{
			`"service_id":"svc_flow"`, `"service":{"name":"flow","label":"Flow","route":"/flow","base_url":"http://flow:8080","ui":true,"connected":true,"ws_paths":["/ws"],"notification_path":"/api/notifications"}`,
			`"http_status":267`, `"occurred_at":"2026-12-17T08:30:00Z"`, `"labels":{"fort":"home"}`, `"metadata":{"probe_ms":12}`,
		}},
		{"service.disconnected", disconnected, []string{`"service_id":"svc_flow"`, `"name":"flow"`, `"base_url":"http://flow:8080"`, `"reason":"http_error"`, `"http_status":502`, `"occurred_at":"2026-12-17T08:30:00Z"`, `"metadata":{"attempts":3}`}},
		{"theme.updated", updated, []string{`"fort":"home"`, `"theme":{"theme":"dark","skin":"void","knobs":{"accent":"#ff00aa"}}`, `"actor":{"id":"u_1","username":"kaz","kind":"user"}`, `"occurred_at":"2026-12-17T08:30:00Z"`, `"metadata":{"via":"api"}`}},
		{"theme.updated", cleared, []string{`"fort":"home","cleared":true,"actor":`}},
	}
	for _, tc := range cases {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"pylon"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, camel := range []string{"serviceId", "baseUrl", "httpStatus", "occurredAt", "wsPaths", "notificationPath", "setupMode", "adminOnly", "uiHash", "commandsPath", "notificationSounds"} {
			if strings.Contains(string(raw), camel) {
				t.Errorf("%s: camelCase key %q in %s", tc.typ, camel, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// Unknown envelope and data fields are tolerated; absent optionals stay unset.
	var got pylonv1.ServiceDisconnected
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"service.disconnected","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"serviceId":"svc_flow","reason":"timeout","future":{"a":[1]}}}`), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetServiceId() != "svc_flow" || got.GetReason() != "timeout" || got.HttpStatus != nil {
		t.Fatalf("decode: %v", &got)
	}
	var gotTheme pylonv1.ThemeUpdated
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"theme.updated","timestamp":"2026-12-17T08:30:00Z","data":{"cleared":true,"theme":{"palette":"x"},"extra":true}}`), &gotTheme); err != nil {
		t.Fatal(err)
	}
	if !gotTheme.GetCleared() || gotTheme.Fort != nil || gotTheme.GetTheme().Theme != nil {
		t.Fatalf("decode: %v", &gotTheme)
	}
}

var nexusCamels = []string{"jobId", "retryOf", "stepIndex", "exitCode", "skipWhen", "passWhen", "artifactBytes", "errorDetail", "labelFilter", "createdAt", "disabledReason", "vmId", "vmName", "nodeId", "runsAs", "drainDeadline", "webhookId", "attemptedAt", "statusCode", "nextRetryAt"}

func TestNexusWebhooksRoundTrip(t *testing.T) {
	meta := func(subject string) *commonv1.EventMeta {
		return &commonv1.EventMeta{Source: "nexus", Subject: subject}
	}
	links := &nexusv1.JobLinks{Api: "https://nexus.example.invalid/v1/jobs/job_1", Web: "https://nexus.example.invalid/jobs/job_1"}
	labels := map[string]string{"repo": "proto"}
	zero, one := int32(0), int32(1)
	submitted := &nexusv1.JobSubmitted{
		Meta: meta("job_1"), JobId: "job_1", Owner: "flow", Labels: labels, State: "queued", At: timestamppb.New(firedAt),
		Links: links, Priority: 5, Lane: "build", Attempt: 2, RetryOf: "job_0", Metadata: mustStruct(t, map[string]any{"trace": "x"}),
	}
	stepOK := &nexusv1.JobStepFinished{
		Meta: meta("job_1"), JobId: "job_1", Owner: "flow", State: "running", At: timestamppb.New(firedAt), Links: links,
		StepIndex: 0, Step: "build", Tool: "sh", Outcome: "ok", ExitCode: &zero, SkipWhen: "false", PassWhen: "true",
		Output: mustStruct(t, map[string]any{"stdout_tail": "ok", "files": []any{"a", "b"}}),
	}
	stepFailed := &nexusv1.JobStepFinished{
		Meta: meta("job_1"), JobId: "job_1", State: "running", At: timestamppb.New(firedAt),
		StepIndex: 1, Step: "test", Tool: "sh", Outcome: "failed", ExitCode: &one, Error: "exit status 1",
	}
	stepSkipped := &nexusv1.JobStepFinished{
		Meta: meta("job_1"), JobId: "job_1", State: "running", At: timestamppb.New(firedAt),
		StepIndex: 2, Step: "deploy", Tool: "sh", Outcome: "skipped", SkipWhen: "true",
	}
	ready := &nexusv1.JobArtifactsReady{
		Meta: meta("job_1"), JobId: "job_1", Owner: "flow", Labels: labels, State: "collecting", At: timestamppb.New(firedAt), Links: links,
		Commit: "0123abcd", ArtifactBytes: 9007199254740993,
		Artifacts: []*nexusv1.ArtifactRef{{Name: "app.tar", Bytes: 9007199254740992, Sha256: "deadbeef", Url: "https://nexus.example.invalid/a/app.tar"}, {Name: "log.txt", Bytes: 1}},
	}
	finished := &nexusv1.JobFinished{
		Meta: meta("job_1"), JobId: "job_1", Owner: "flow", Labels: labels, State: "failed", At: timestamppb.New(firedAt), Links: links,
		Error: "step test failed", ErrorDetail: "step 0 exited 3",
	}
	vmExited := &nexusv1.VmEvent{
		Meta: meta("vm_1"), Type: "exited", VmId: "vm_1", VmName: "worker-1", NodeId: "node_1", Owner: "adjutant", RunsAs: "flow-dev",
		State: "stopped", ExitCode: &zero, Reason: "exited", Timestamp: timestamppb.New(firedAt), Tags: []string{"worker"}, Labels: labels,
	}
	vmDraining := &nexusv1.VmEvent{
		Meta: meta("vm_1"), Type: "draining", VmId: "vm_1", State: "running", Timestamp: timestamppb.New(firedAt),
		DrainDeadline: timestamppb.New(firedAt.Add(time.Minute)), Metadata: mustStruct(t, map[string]any{"by": "admin"}),
	}

	cases := []struct {
		typ   string
		msg   proto.Message
		wants []string
		nots  []string
	}{
		{"job.submitted", submitted, []string{`"job_id":"job_1"`, `"owner":"flow"`, `"labels":{"repo":"proto"}`, `"state":"queued"`, `"at":"2026-12-17T08:30:00Z"`, `"links":{"api":"https://nexus.example.invalid/v1/jobs/job_1","web":"https://nexus.example.invalid/jobs/job_1"}`, `"priority":5`, `"lane":"build"`, `"attempt":2`, `"retry_of":"job_0"`, `"metadata":{"trace":"x"}`}, nil},
		{"job.step_finished", stepOK, []string{`"step":"build"`, `"outcome":"ok"`, `"exit_code":0`, `"skip_when":"false"`, `"pass_when":"true"`, `"output":{"files":["a","b"],"stdout_tail":"ok"}`}, []string{"step_index"}},
		{"job.step_finished", stepFailed, []string{`"step_index":1`, `"exit_code":1`, `"error":"exit status 1"`}, nil},
		{"job.step_finished", stepSkipped, []string{`"outcome":"skipped"`, `"skip_when":"true"`}, []string{"exit_code"}},
		{"job.artifacts_ready", ready, []string{`"commit":"0123abcd"`, `"artifacts":[{"name":"app.tar","bytes":"9007199254740992","sha256":"deadbeef","url":"https://nexus.example.invalid/a/app.tar"},{"name":"log.txt","bytes":"1"}]`, `"artifact_bytes":"9007199254740993"`}, nil},
		{"job.finished", finished, []string{`"state":"failed"`, `"error":"step test failed"`, `"error_detail":"step 0 exited 3"`}, nil},
		{"vm.exited", vmExited, []string{`"type":"exited","vm_id":"vm_1","vm_name":"worker-1","node_id":"node_1","owner":"adjutant","runs_as":"flow-dev","state":"stopped","exit_code":0,"reason":"exited","timestamp":"2026-12-17T08:30:00Z","tags":["worker"],"labels":{"repo":"proto"}`}, nil},
		{"vm.draining", vmDraining, []string{`"drain_deadline":"2026-12-17T08:31:00Z"`, `"metadata":{"by":"admin"}`}, []string{"exit_code"}},
	}
	for _, tc := range cases {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"nexus"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, not := range append(tc.nots, nexusCamels...) {
			if strings.Contains(string(raw), not) {
				t.Errorf("%s: unexpected %q in %s", tc.typ, not, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// exit_code 0 survives decoding and stays distinct from an absent exit code.
	var step nexusv1.JobStepFinished
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"job.step_finished","timestamp":"2026-12-17T08:30:00Z","data":{"job_id":"job_1","exit_code":0}}`), &step); err != nil {
		t.Fatal(err)
	}
	if step.ExitCode == nil || step.GetExitCode() != 0 {
		t.Fatalf("exit_code 0 lost: %v", &step)
	}
	var vm nexusv1.VmEvent
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"vm.stopped","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"type":"stopped","vmId":"vm_1","future":{"a":[1]}}}`), &vm); err != nil {
		t.Fatal(err)
	}
	if vm.ExitCode != nil || vm.GetVmId() != "vm_1" || vm.GetType() != "stopped" {
		t.Fatalf("decode: %v", &vm)
	}
	// int64 byte counts decode from both JSON strings and numbers.
	var gotReady nexusv1.JobArtifactsReady
	if err := wire.Unmarshal([]byte(`{"artifact_bytes":42,"artifacts":[{"name":"a","bytes":"7","extra":true}]}`), &gotReady); err != nil {
		t.Fatal(err)
	}
	if gotReady.GetArtifactBytes() != 42 || gotReady.GetArtifacts()[0].GetBytes() != 7 {
		t.Fatalf("decode: %v", &gotReady)
	}
}

func TestNexusWebhookAdminRoundTrip(t *testing.T) {
	sub := &nexusv1.WebhookSubscription{
		Id: "wh_1", Url: "https://hooks.example.invalid/nexus",
		LabelFilter: []*nexusv1.LabelSelector{{Key: "repo", Value: "proto", HasValue: true}, {Key: "ci"}},
		Events:      []string{"job.finished", "vm.exited"}, CreatedAt: timestamppb.New(firedAt),
		Disabled: true, DisabledReason: "too_many_failures", Owner: "flow", Metadata: mustStruct(t, map[string]any{"team": "flow"}),
	}
	delivery := &nexusv1.WebhookDelivery{
		WebhookId: "msg_01JFZ0000000000000000000", Type: "job.finished", AttemptedAt: timestamppb.New(firedAt), StatusCode: 503,
		Error: "service unavailable", NextRetryAt: timestamppb.New(firedAt.Add(time.Minute)), Replay: true,
	}
	for _, tc := range []struct {
		msg  proto.Message
		want string
	}{
		{sub, `{"id":"wh_1","url":"https://hooks.example.invalid/nexus","label_filter":[{"key":"repo","value":"proto","has_value":true},{"key":"ci"}],"events":["job.finished","vm.exited"],"created_at":"2026-12-17T08:30:00Z","disabled":true,"disabled_reason":"too_many_failures","owner":"flow","metadata":{"team":"flow"}}`},
		{delivery, `{"webhook_id":"msg_01JFZ0000000000000000000","type":"job.finished","attempted_at":"2026-12-17T08:30:00Z","status_code":503,"error":"service unavailable","next_retry_at":"2026-12-17T08:31:00Z","replay":true}`},
	} {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != tc.want {
			t.Errorf("got  %s\nwant %s", raw, tc.want)
		}
		back := tc.msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", back, tc.msg)
		}
	}
	var got nexusv1.WebhookSubscription
	if err := wire.Unmarshal([]byte(`{"id":"wh_1","labelFilter":[{"key":"repo"}],"secret":"write-only","future":1}`), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetId() != "wh_1" || got.GetLabelFilter()[0].GetKey() != "repo" || got.GetLabelFilter()[0].GetHasValue() {
		t.Fatalf("decode: %v", &got)
	}
}

var adjutantCamels = []string{"agentId", "agentName", "sessionId", "turnId", "finishedAt", "startedAt", "harnessVersion", "adjutantVersion", "inputTokens", "outputTokens", "totalTokens", "cachedInputTokens", "reasoningTokens", "previousState", "occurredAt", "unhealthyReason", "unhealthySince", "unhealthyDetail", "profileRevision", "awaitingSignIn", "bootError"}

func TestAdjutantWebhooksRoundTrip(t *testing.T) {
	meta := func(subject string) *commonv1.EventMeta {
		return &commonv1.EventMeta{Source: "adjutant", Subject: subject}
	}
	u := func(v uint32) *uint32 { return &v }
	turn := &adjutantv1.TurnFinished{
		Meta: meta("agt_1"), AgentId: "agt_1", AgentName: "adjutant-lead", Runtime: "adjutant-acp", Harness: "claude-agent-acp",
		Provider: "anthropic", Account: "claude-work", Model: "claude-opus-5-5", SessionId: "ses_1", TurnId: "turn_1", Status: "ok",
		Duration:  durationpb.New(12*time.Second + 500*time.Millisecond),
		Tokens:    &adjutantv1.TokenCounts{InputTokens: u(1200), OutputTokens: u(300), TotalTokens: u(1500), CachedInputTokens: u(0)},
		Usage:     mustStruct(t, map[string]any{"cache_creation": map[string]any{"ephemeral_5m": 10}}),
		StartedAt: timestamppb.New(firedAt.Add(-12*time.Second - 500*time.Millisecond)), FinishedAt: timestamppb.New(firedAt),
		Labels: map[string]string{"project": "proto"}, Metadata: mustStruct(t, map[string]any{"work_item": "wi_1"}),
		HarnessVersion: "1.2.3", AdjutantVersion: "0.9.0",
	}
	turnFailed := &adjutantv1.TurnFinished{
		Meta: meta("agt_1"), AgentName: "adjutant-lead", Runtime: "adjutant-openai", Harness: "openai", Provider: "openai",
		Status: "error", Error: "provider returned 429", Tokens: &adjutantv1.TokenCounts{}, FinishedAt: timestamppb.New(firedAt),
	}
	state := &adjutantv1.AgentStateChanged{
		Meta: meta("agt_1"), AgentId: "agt_1", AgentName: "adjutant-lead", Runtime: "adjutant-acp",
		PreviousState: "running", State: "draining", Since: timestamppb.New(firedAt), OccurredAt: timestamppb.New(firedAt),
		Ready: true, Healthy: false, UnhealthyReason: "provider_limit", UnhealthySince: timestamppb.New(firedAt.Add(-time.Minute)),
		UnhealthyDetail: "rate limited", ProfileRevision: 7, AwaitingSignIn: true, BootError: "",
		Labels: map[string]string{"project": "proto"}, Metadata: mustStruct(t, map[string]any{"by": "admin"}),
		AdjutantVersion: "0.9.0", Reason: "drain_requested",
	}
	boot := &adjutantv1.AgentStateChanged{
		Meta: meta("agt_1"), AgentName: "adjutant-lead", PreviousState: "starting", State: "stopped",
		OccurredAt: timestamppb.New(firedAt), Healthy: false, UnhealthyReason: "start_failed", BootError: "profile not found", Reason: "boot",
	}

	cases := []struct {
		typ   string
		msg   proto.Message
		wants []string
		nots  []string
	}{
		{"turn.finished", turn, []string{
			`"agent_id":"agt_1","agent_name":"adjutant-lead","runtime":"adjutant-acp","harness":"claude-agent-acp","provider":"anthropic","account":"claude-work","model":"claude-opus-5-5","session_id":"ses_1","turn_id":"turn_1","status":"ok"`,
			`"duration":"12.500s"`,
			`"tokens":{"input_tokens":1200,"output_tokens":300,"total_tokens":1500,"cached_input_tokens":0}`,
			`"usage":{"cache_creation":{"ephemeral_5m":10}}`, `"finished_at":"2026-12-17T08:30:00Z"`, `"labels":{"project":"proto"}`,
			`"metadata":{"work_item":"wi_1"}`, `"harness_version":"1.2.3"`, `"adjutant_version":"0.9.0"`, `"started_at":"2026-12-17T08:29:47.500Z"`,
		}, []string{"reasoning_tokens", `"error"`}},
		{"turn.finished", turnFailed, []string{`"status":"error"`, `"error":"provider returned 429"`, `"tokens":{}`}, []string{"input_tokens", "duration", "agent_id"}},
		{"agent.state_changed", state, []string{
			`"agent_id":"agt_1","agent_name":"adjutant-lead","runtime":"adjutant-acp","previous_state":"running","state":"draining","since":"2026-12-17T08:30:00Z","occurred_at":"2026-12-17T08:30:00Z","ready":true`,
			`"unhealthy_reason":"provider_limit","unhealthy_since":"2026-12-17T08:29:00Z","unhealthy_detail":"rate limited","profile_revision":7,"awaiting_sign_in":true`,
			`"labels":{"project":"proto"}`, `"metadata":{"by":"admin"}`, `"adjutant_version":"0.9.0","reason":"drain_requested"`,
		}, []string{`"healthy"`, "boot_error"}},
		{"agent.state_changed", boot, []string{`"previous_state":"starting","state":"stopped"`, `"unhealthy_reason":"start_failed"`, `"boot_error":"profile not found"`, `"reason":"boot"`}, []string{"profile_revision", "ready", `"healthy"`}},
	}
	for _, tc := range cases {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{"meta":{"source":"adjutant"`) {
			t.Errorf("envelope: %s", raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, not := range append(tc.nots, adjutantCamels...) {
			if strings.Contains(string(raw), not) {
				t.Errorf("%s: unexpected %q in %s", tc.typ, not, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// Token counts of 0 stay distinct from absent counts; camelCase and
	// unknown fields decode.
	var got adjutantv1.TurnFinished
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"turn.finished","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agentName":"a","duration":"1.5s","tokens":{"input_tokens":0,"outputTokens":"42"},"future":{"a":[1]}}}`), &got); err != nil {
		t.Fatal(err)
	}
	tok := got.GetTokens()
	if tok.InputTokens == nil || tok.GetInputTokens() != 0 || tok.GetOutputTokens() != 42 || tok.TotalTokens != nil || tok.ReasoningTokens != nil {
		t.Fatalf("tokens: %v", tok)
	}
	if got.GetAgentName() != "a" || got.GetDuration().AsDuration() != 1500*time.Millisecond {
		t.Fatalf("decode: %v", &got)
	}
	var st adjutantv1.AgentStateChanged
	if err := wire.Unmarshal([]byte(`{"profileRevision":3,"awaitingSignIn":true,"state":"running"}`), &st); err != nil {
		t.Fatal(err)
	}
	if st.GetProfileRevision() != 3 || !st.GetAwaitingSignIn() || st.GetState() != "running" {
		t.Fatalf("decode: %v", &st)
	}
}

var flowMilestoneCamels = []string{"milestoneId", "scopeType", "scopeId", "targetDate", "completedAt", "createdAt", "updatedAt", "occurredAt", "carryOverMilestoneId", "carriedCount", "promotedMilestoneId", "instanceId", "currentStepId"}

func TestFlowMilestonesRoundTrip(t *testing.T) {
	meta := &commonv1.EventMeta{Source: "flow", Subject: "ms_1"}
	actor := &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"}
	ref := &flowv1.WorkItemRef{
		Id: "wi_1", InstanceId: "ins_1", ProjectId: "prj_1", Title: "t", CurrentStepId: "stp_a", Priority: "high",
		MilestoneId: "ms_1", Bucket: "backlog", Rank: 9007199254740993,
	}
	ms := &flowv1.Milestone{
		Id: "ms_1", Key: "m1", Name: "Milestone 1", Description: "first", ScopeType: "project", ScopeId: "prj_1",
		Status: "active", Position: 1, TargetDate: timestamppb.New(firedAt.Add(24 * time.Hour)),
		CreatedAt: timestamppb.New(firedAt.Add(-time.Hour)), UpdatedAt: timestamppb.New(firedAt),
	}
	done := &flowv1.Milestone{
		Id: "ms_0", Key: "m0", Name: "Milestone 0", ScopeType: "org", ScopeId: "default", Status: "completed",
		CompletedAt: timestamppb.New(firedAt),
	}
	activated := &flowv1.MilestoneActivated{
		Meta: meta, MilestoneId: "ms_1", Key: "m1", ScopeType: "team", ScopeId: "tm_1", Position: 1,
		Actor: actor, OccurredAt: timestamppb.New(firedAt),
	}
	completed := &flowv1.MilestoneCompleted{
		Meta: meta, MilestoneId: "ms_1", Key: "m1", ScopeType: "project", ScopeId: "prj_1",
		CarryOverMilestoneId: "ms_2", CarriedCount: 3, PromotedMilestoneId: "ms_2",
		Actor: actor, OccurredAt: timestamppb.New(firedAt),
	}

	bodies := []struct {
		msg   proto.Message
		wants []string
		nots  []string
	}{
		{ref, []string{`"current_step_id":"stp_a","priority":"high","milestone_id":"ms_1","bucket":"backlog","rank":"9007199254740993"`}, nil},
		{&flowv1.WorkItemRef{Id: "wi_2"}, []string{`{"id":"wi_2"}`}, []string{"milestone_id", "bucket", "rank"}},
		{ms, []string{
			`"id":"ms_1","key":"m1","name":"Milestone 1","description":"first","scope_type":"project","scope_id":"prj_1","status":"active","position":1`,
			`"target_date":"2026-12-18T08:30:00Z"`, `"created_at":"2026-12-17T07:30:00Z","updated_at":"2026-12-17T08:30:00Z"`,
		}, []string{"completed_at"}},
		{done, []string{`"scope_type":"org","scope_id":"default","status":"completed","completed_at":"2026-12-17T08:30:00Z"`}, []string{"position", "target_date"}},
	}
	for _, tc := range bodies {
		raw, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("missing %s in %s", want, raw)
			}
		}
		for _, not := range append(tc.nots, flowMilestoneCamels...) {
			if strings.Contains(string(raw), not) {
				t.Errorf("unexpected %q in %s", not, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("mismatch:\n got %v\nwant %v", back, tc.msg)
		}
	}

	events := []struct {
		typ   string
		msg   proto.Message
		wants []string
	}{
		{"milestone.activated", activated, []string{
			`"data":{"meta":{"source":"flow","subject":"ms_1"},"milestone_id":"ms_1","key":"m1","scope_type":"team","scope_id":"tm_1","position":1,"actor":{"id":"u_1","username":"kaz","kind":"user"},"occurred_at":"2026-12-17T08:30:00Z"}`,
		}},
		{"milestone.completed", completed, []string{
			`"milestone_id":"ms_1","key":"m1","scope_type":"project","scope_id":"prj_1","carry_over_milestone_id":"ms_2","carried_count":3,"promoted_milestone_id":"ms_2"`,
			`"occurred_at":"2026-12-17T08:30:00Z"`,
		}},
	}
	for _, tc := range events {
		raw, err := wire.MarshalStandardWebhook(tc.typ, firedAt, tc.msg)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(raw), `{"type":"`+tc.typ+`","timestamp":"2026-12-17T08:30:00Z","data":{`) {
			t.Errorf("%s: envelope %s", tc.typ, raw)
		}
		for _, want := range tc.wants {
			if !strings.Contains(string(raw), want) {
				t.Errorf("%s: missing %s in %s", tc.typ, want, raw)
			}
		}
		for _, not := range flowMilestoneCamels {
			if strings.Contains(string(raw), not) {
				t.Errorf("%s: unexpected %q in %s", tc.typ, not, raw)
			}
		}
		back := tc.msg.ProtoReflect().New().Interface()
		gotTyp, _, err := wire.UnmarshalStandardWebhook(raw, back)
		if err != nil || gotTyp != tc.typ {
			t.Fatalf("%s: %q %v", tc.typ, gotTyp, err)
		}
		if !proto.Equal(tc.msg, back) {
			t.Fatalf("%s mismatch:\n got %v\nwant %v", tc.typ, back, tc.msg)
		}
	}

	// camelCase, numeric rank and unknown fields decode.
	var got flowv1.WorkItemRef
	if err := wire.Unmarshal([]byte(`{"milestoneId":"ms_1","bucket":"icebox","rank":5,"future":[1]}`), &got); err != nil {
		t.Fatal(err)
	}
	if got.GetMilestoneId() != "ms_1" || got.GetBucket() != "icebox" || got.GetRank() != 5 {
		t.Fatalf("decode: %v", &got)
	}
	var mc flowv1.MilestoneCompleted
	if _, _, err := wire.UnmarshalStandardWebhook([]byte(`{"type":"milestone.completed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"carryOverMilestoneId":"ms_2","carriedCount":"4","future":true}}`), &mc); err != nil {
		t.Fatal(err)
	}
	if mc.GetCarryOverMilestoneId() != "ms_2" || mc.GetCarriedCount() != 4 {
		t.Fatalf("decode: %v", &mc)
	}
}

func TestHiveModelContextRoundTrip(t *testing.T) {
	const limits = `"context_window":"500000","max_context_window":"872000","auto_compact_token_limit":"400000","effective_context_window_percent":95`
	const report = `{"models":[{"id":"a",` + limits + `}],"complete":true}`
	const catalog = `{"account":"demo","models":[{"id":"a",` + limits + `}]}`
	const resolved = `{"model":"a","context_window":400000,"model_context":{` + limits + `}}`
	for _, tc := range []struct {
		name        string
		msg         proto.Message
		input, want string
	}{
		{"legacy report", &hivev1.PutCatalogModelsRequest{}, `{"models":[{"id":"a","context_window":272000},{"id":"b"}]}`, `{"models":[{"id":"a","context_window":"272000"},{"id":"b"}]}`},
		{"legacy profile", &hivev1.ProfileRef{}, `{"context_window":272000}`, `{"context_window":272000}`},
		{"unknown", &hivev1.DiscoveredModel{}, `{"context_window":null,"max_context_window":null,"auto_compact_token_limit":null,"effective_context_window_percent":null}`, `{}`},
		{"present zero", &hivev1.ModelContextMetadata{}, `{"auto_compact_token_limit":0,"effective_context_window_percent":0}`, `{"auto_compact_token_limit":"0","effective_context_window_percent":0}`},
		{"report", &hivev1.PutCatalogModelsRequest{}, report, report},
		{"catalog", &hivev1.CatalogModelsResponse{}, catalog, catalog},
		{"resolved", &hivev1.ProfileRef{}, resolved, resolved},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if err := wire.Unmarshal([]byte(tc.input), tc.msg); err != nil {
				t.Fatal(err)
			}
			got, err := wire.Marshal(tc.msg)
			if err != nil {
				t.Fatal(err)
			}
			if string(got) != tc.want {
				t.Fatalf("got %s, want %s", got, tc.want)
			}
			back := tc.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(got, back); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(tc.msg, back) {
				t.Fatalf("round trip changed %v to %v", tc.msg, back)
			}
		})
	}
}

func TestWorkerTraceGoldenRoundTrip(t *testing.T) {
	raw, err := os.ReadFile("testdata/worker_trace_v1_fail_fix_pass.jsonl")
	if err != nil {
		t.Fatal(err)
	}
	var events []*adjutantv1.WorkerTraceEvent
	for i, line := range strings.Split(strings.TrimSpace(string(raw)), "\n") {
		ev := &adjutantv1.WorkerTraceEvent{}
		if err := wire.Unmarshal([]byte(line), ev); err != nil {
			t.Fatalf("line %d: %v", i+1, err)
		}
		if ev.GetSeq() != int64(i+1) || ev.GetVersion() != 1 {
			t.Fatalf("line %d: seq=%d version=%d", i+1, ev.GetSeq(), ev.GetVersion())
		}
		got, err := wire.Marshal(ev)
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != line {
			t.Fatalf("line %d:\n got %s\nwant %s", i+1, got, line)
		}
		events = append(events, ev)
	}
	if events[3].GetToolResult().GetExitCode() != 1 || events[5].GetToolResult().ExitCode == nil {
		t.Fatal("exit codes lost (zero must stay present)")
	}
	if events[len(events)-1].GetEnd().GetStatus() != adjutantv1.WorkerTraceEndStatus_WORKER_TRACE_END_STATUS_COMPLETE {
		t.Fatal("missing complete end")
	}

	req := &flowv1.AppendWorkerTraceRequest{AttemptId: "att_golden", Events: events}
	list := &flowv1.ListWorkerTraceResponse{Events: events, NextPageToken: "p2", Complete: true}
	resp := &flowv1.AppendWorkerTraceResponse{AcceptedThroughSeq: 10}
	cfg := &adjutantv1.WorkerTraceConfig{}
	if err := wire.Unmarshal([]byte(`{"enabled":true,"attempt_id":"att_golden","max_bytes":16777216}`), cfg); err != nil {
		t.Fatal(err)
	}
	if !cfg.GetEnabled() || cfg.GetMaxBytes() != 16<<20 {
		t.Fatalf("config: %v", cfg)
	}
	for _, m := range []proto.Message{req, list, resp, cfg, &flowv1.WorkerTraceAppendError{Code: flowv1.WorkerTraceErrorCode_WORKER_TRACE_ERROR_CODE_GAP, Message: "gap", AcceptedThroughSeq: 4}, &flowv1.ListWorkerTraceRequest{AttemptId: "a", PageToken: "t", PageSize: 50}} {
		b, err := wire.Marshal(m)
		if err != nil {
			t.Fatal(err)
		}
		back := m.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(b, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(m, back) {
			t.Fatalf("round trip changed %v to %v", m, back)
		}
	}
	if err := wire.Unmarshal([]byte(`{"enabled":"yes"}`), &adjutantv1.WorkerTraceConfig{}); err == nil {
		t.Fatal("invalid config must fail to parse")
	}
}
