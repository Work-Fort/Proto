package wire_test

import (
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
)

type linkPreviewVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Frames []json.RawMessage                              `json:"frames"`
	Fields map[string]map[string]protoreflect.FieldNumber `json:"fields"`
}

func loadLinkPreviewVectors(t *testing.T) linkPreviewVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_link_previews.json")
	if err != nil {
		t.Fatal(err)
	}
	var v linkPreviewVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Frames) == 0 || len(v.Fields) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

func TestLinkPreviewMessages(t *testing.T) {
	v := loadLinkPreviewVectors(t)
	covered := map[string]bool{}
	for _, c := range v.Messages {
		covered[c.Type] = true
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, sharkfinPackage+c.Type, c.Body)
			bin, err := proto.Marshal(m)
			if err != nil {
				t.Fatal(err)
			}
			back := m.ProtoReflect().New().Interface()
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(m, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	for name, fields := range v.Fields {
		if !covered[name] {
			t.Errorf("%s has no case", name)
		}
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(sharkfinPackage + name))
		if err != nil {
			t.Fatal(err)
		}
		for field, number := range fields {
			fd := mt.Descriptor().Fields().ByName(protoreflect.Name(field))
			if fd == nil || fd.Number() != number {
				t.Errorf("%s.%s is %v, want number %d", name, field, fd, number)
			}
		}
	}
}

func TestLinkPreviewFrames(t *testing.T) {
	for _, raw := range loadLinkPreviewVectors(t).Frames {
		frame := decodeStrict(t, sharkfinPackage+"SocketFrame", raw).(*sharkfinv1.SocketFrame)
		if frame.GetType() != "message.link_previews" || frame.GetRef() != "" || frame.Ok != nil {
			t.Errorf("%s: want a message.link_previews event without ref and ok", raw)
		}
		var data struct {
			D json.RawMessage `json:"d"`
		}
		if err := json.Unmarshal(raw, &data); err != nil {
			t.Fatal(err)
		}
		decodeStrict(t, sharkfinPackage+"MessageLinkPreviewsUpdated", data.D)
	}
}
