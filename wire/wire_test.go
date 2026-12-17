package wire_test

import (
	"encoding/json"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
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
