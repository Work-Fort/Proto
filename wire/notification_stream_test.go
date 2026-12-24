package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// notificationStreamSamples are the badge and keepalive frames of Flow's
// /v1/notifications/subscribe stream.
func notificationStreamSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"flow/v1/notification_badge.json":          &flowv1.NotificationBadge{Type: "badge", Count: proto.Int32(3)},
		"flow/v1/notification_badge_zero.json":     &flowv1.NotificationBadge{Type: "badge", Count: proto.Int32(0)},
		"flow/v1/notification_keepalive_ping.json": &flowv1.NotificationKeepalive{Type: "ping"},
		"flow/v1/notification_keepalive_pong.json": &flowv1.NotificationKeepalive{Type: "pong"},
	}
}

// The typed frames are byte for byte what Flow and its readers wrote by hand,
// and a badge without a count differs from a zero one.
func TestNotificationStreamFrames(t *testing.T) {
	for want, msg := range map[string]proto.Message{
		`{"type":"badge","count":3}`: &flowv1.NotificationBadge{Type: "badge", Count: proto.Int32(3)},
		`{"type":"badge","count":0}`: &flowv1.NotificationBadge{Type: "badge", Count: proto.Int32(0)},
		`{"type":"badge"}`:           &flowv1.NotificationBadge{Type: "badge"},
		`{"type":"ping"}`:            &flowv1.NotificationKeepalive{Type: "ping"},
		`{"type":"pong"}`:            &flowv1.NotificationKeepalive{Type: "pong"},
	} {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(raw) != want {
			t.Errorf("got %s, want %s", raw, want)
		}
		back := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(msg, back) {
			t.Errorf("%s does not round-trip", want)
		}
	}
}
