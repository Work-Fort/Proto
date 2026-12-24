package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

const channelUUID = "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10"

// channelSamples are Sharkfin's channel bodies with and without a display name.
func channelSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"sharkfin/v1/create_channel_request.json": &sharkfinv1.CreateChannelRequest{
			Name: "design-team", Public: proto.Bool(true), Members: []string{"dev"}, DisplayName: "Design Team³",
		},
		"sharkfin/v1/create_channel_response.json": &sharkfinv1.CreateChannelResponse{
			Id: 42, Uuid: channelUUID, Name: "design-team", DisplayName: "Design Team³", Public: true,
		},
		"sharkfin/v1/channel_updated.json": &sharkfinv1.ChannelUpdated{
			Uuid: channelUUID, Name: "design-team", Public: proto.Bool(true), Default: proto.Bool(false), DisplayName: "Design Team³",
		},
		"sharkfin/v1/channel_updated_no_display_name.json": &sharkfinv1.ChannelUpdated{
			Uuid: channelUUID, Name: "design-team", Public: proto.Bool(true), Default: proto.Bool(false),
		},
	}
}

func TestSharkfinChannelDisplayNameRoundTrip(t *testing.T) {
	for name, tc := range map[string]struct {
		msg         proto.Message
		today, want string
	}{
		"create": {&sharkfinv1.CreateChannelRequest{},
			`{"name":"ops","display_name":"Ops³"}`, `{"name":"ops","display_name":"Ops³"}`},
		"create, empty is none": {&sharkfinv1.CreateChannelRequest{},
			`{"name":"ops","display_name":""}`, `{"name":"ops"}`},
		"created, numeric id": {&sharkfinv1.CreateChannelResponse{},
			`{"id":7,"uuid":"6f1c","name":"ops","display_name":"Ops³","public":true}`,
			`{"id":"7","uuid":"6f1c","name":"ops","display_name":"Ops³","public":true}`},
		"event": {&sharkfinv1.ChannelUpdated{},
			`{"uuid":"6f1c","name":"ops","public":true,"default":false,"display_name":"Ops³"}`,
			`{"uuid":"6f1c","name":"ops","public":true,"default":false,"display_name":"Ops³"}`},
	} {
		t.Run(name, func(t *testing.T) { decodeReencode(t, tc.today, tc.msg, tc.want) })
	}

	for _, msg := range []proto.Message{&sharkfinv1.CreateChannelRequest{}, &sharkfinv1.ChannelUpdated{}} {
		if err := wire.Unmarshal([]byte(`{"name":"ops","display_name":5}`), msg); err == nil {
			t.Errorf("%T: a display_name that is not a string should be refused", msg)
		}
	}
}
