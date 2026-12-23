package wire_test

import (
	"bytes"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// cardSamples are Sharkfin's card.updated events and the mark of a reply
// posted from a card. The files are frames captured from Sharkfin v0.135.0
// with the channel, IDs and times replaced. If one no longer matches, the type
// changed the released wire format: fix the type, don't regenerate the file.
func cardSamples(t *testing.T) map[string]proto.Message {
	t.Helper()
	updated := func(revision uint32, closed bool) *sharkfinv1.CardUpdated {
		messages, err := structpb.NewList([]any{map[string]any{
			"version": "1.0",
			"createSurface": map[string]any{
				"surfaceId": "main",
				"catalogId": "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
				"components": []any{
					map[string]any{"id": "root", "component": "Column", "children": []any{"title", "ok"}},
					map[string]any{"id": "title", "component": "Text", "text": "Release 1.4 is two steps from done", "weight": 2},
					map[string]any{"id": "ok", "component": "Button", "child": "t_ok",
						"action": map[string]any{"event": map[string]any{"name": "approve", "userMessage": "Approve"}}},
					map[string]any{"id": "t_ok", "component": "Text", "text": "Approve"},
				},
			},
		}})
		if err != nil {
			t.Fatal(err)
		}
		return &sharkfinv1.CardUpdated{
			Channel: "design", ChannelType: "channel", ChannelUuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10",
			MessageId: 4821, Seq: 12, Revision: revision, UpdatedAt: "2026-12-20T15:21:58Z", Closed: closed,
			Card: &sharkfinv1.A2UICard{SurfaceId: "main", Revision: revision, Messages: messages},
		}
	}
	return map[string]proto.Message{
		"sharkfin/v1/card_updated.json":        updated(2, false),
		"sharkfin/v1/card_updated_closed.json": updated(3, true),
		"sharkfin/v1/a2ui_card_action.json": &sharkfinv1.A2UICardAction{
			ActionId: 17, MessageId: 4821, Name: "approve", Revision: 2, Seq: 12, Text: "fixed",
		},
	}
}

// Reading what Sharkfin sends today and writing it again gives the same bytes.
func TestCardSamplesKeepTheirBytes(t *testing.T) {
	for name, msg := range cardSamples(t) {
		t.Run(name, func(t *testing.T) {
			raw, err := os.ReadFile("../samples/" + name)
			if err != nil {
				t.Fatal(err)
			}
			raw = bytes.TrimSuffix(raw, []byte("\n"))
			back := msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(raw, back); err != nil {
				t.Fatal(err)
			}
			got, err := wire.Marshal(back)
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(got, raw) {
				t.Errorf("bytes changed:\n got %s\nwant %s", got, raw)
			}
		})
	}
}
