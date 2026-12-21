package wire_test

import (
	"os"
	"path/filepath"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Samples in ../samples are JSON generated from the Proto types with wire, for
// readers without generated bindings (Scope's Android parser tests,
// #workfort#1996). Regenerate them with:
//
//	UPDATE_SAMPLES=1 go test ./wire -run TestSamples
func sampleMessages(t *testing.T) map[string]proto.Message {
	t.Helper()
	sound := "urgent"
	diagram := "graph TD; dev-->review"
	meta, err := structpb.NewStruct(map[string]any{"seq": "1234"})
	if err != nil {
		t.Fatal(err)
	}
	return map[string]proto.Message{
		"common/v1/notification.json": &commonv1.Notification{
			Id:          "98765",
			Channel:     "flow",
			ChannelUuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10",
			ChannelType: "public",
			From:        "flow-lead",
			FromType:    "agent",
			Title:       "#flow",
			Body:        "@kaz the release is out",
			Urgency:     "active",
			Route:       "/sharkfin?channel=flow&seq=1234",
			SentAt:      timestamppb.New(firedAt),
			Metadata:    meta,
			Sound:       &sound,
		},
		"common/v1/notification_minimal.json": &commonv1.Notification{
			Id:      "98766",
			Channel: "general",
			From:    "kaz",
			Body:    "hello",
			Urgency: "passive",
			SentAt:  timestamppb.New(firedAt),
		},
		"common/v1/notification_dismissed.json": &commonv1.NotificationDismissed{
			Type:    "dismiss",
			Channel: "flow",
			UpToId:  "98765",
		},
		"common/v1/resolve_refs_response.json": &commonv1.ResolveRefsResponse{
			Refs: map[string]*commonv1.EntityRef{
				"wi_6450fabc": {
					Id: "wi_6450fabc", Kind: "work_item", Title: "Add the missing shared types",
					Url: "/flow/items/wi_6450fabc", Status: "In progress", Subtitle: "proto-sdlc",
					Tone: "info", Diagram: &diagram,
				},
				"doc_0011223344556677": {
					Id: "doc_0011223344556677", Kind: "memory_doc", Title: "Bounded execution",
					Url: "/hive/memory/doc_0011223344556677", Status: "team",
				},
			},
		},
		"common/v1/resolve_refs_response_empty.json": &commonv1.ResolveRefsResponse{},
	}
}

func TestSamplesUpToDate(t *testing.T) {
	update := os.Getenv("UPDATE_SAMPLES") != ""
	for name, msg := range sampleMessages(t) {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		want := append(raw, '\n')
		path := filepath.Join("..", "samples", filepath.FromSlash(name))
		if update {
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(path, want, 0o644); err != nil {
				t.Fatal(err)
			}
			continue
		}
		got, err := os.ReadFile(path)
		if err != nil {
			t.Fatalf("%s: %v (run UPDATE_SAMPLES=1 go test ./wire -run TestSamples)", name, err)
		}
		if string(got) != string(want) {
			t.Errorf("samples/%s is out of date (run UPDATE_SAMPLES=1 go test ./wire -run TestSamples):\n got %s\nwant %s", name, got, want)
		}
		// Every sample must decode back to the same message.
		back := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(got, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(msg, back) {
			t.Errorf("samples/%s does not round-trip", name)
		}
	}
}
