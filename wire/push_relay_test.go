package wire_test

import (
	"encoding/json"
	"net/url"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/descriptorpb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	pushrelayv1 "github.com/Work-Fort/Proto/gen/go/workfort/pushrelay/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

func TestPushRelayVectors(t *testing.T) {
	testPushVectors(t, "push_relay.json",
		pushrelayv1.File_workfort_pushrelay_v1_relay_proto,
		sharkfinv1.File_workfort_sharkfin_v1_push_api_proto,
		commonv1.File_workfort_common_v1_jwk_proto,
	)
}

func TestFlowPushVectors(t *testing.T) {
	testPushVectors(t, "flow_push_api.json", flowv1.File_workfort_flow_v1_push_api_proto)
}

// testPushVectors checks the vectors in file, and that they have every message
// of covered.
func testPushVectors(t *testing.T, file string, covered ...protoreflect.FileDescriptor) {
	t.Helper()
	seen, types := map[string]bool{}, map[protoreflect.FullName]bool{}
	decode := func(t *testing.T, typ string, raw json.RawMessage) proto.Message {
		m := decodeStrict(t, typ, raw)
		markTypes(m.ProtoReflect(), types)
		return m
	}
	for _, v := range loadContractVectors(t, file) {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			for i, s := range v.Steps {
				switch s.Kind {
				case "event":
					if s.Description == "" {
						t.Errorf("step %d: an event needs a description", i)
					}
				case "message":
					decode(t, s.MessageType, s.Message)
				case "call":
					if s.Caller == "" || s.Route == "" || s.Expect == nil || s.Expect.HTTPStatus == 0 {
						t.Fatalf("step %d: a call needs caller, route and expect.http_status", i)
					}
					if s.RequestType != "" {
						decode(t, s.RequestType, s.Request)
					}
					if s.Expect.ResponseType == "" {
						continue
					}
					if page, is := decode(t, s.Expect.ResponseType, s.Expect.Response).(notificationsPage); is {
						checkNotificationsPage(t, i, s.Route, page)
					}
				default:
					t.Errorf("step %d: unknown kind %q", i, s.Kind)
				}
			}
		})
	}
	for _, f := range covered {
		for i := range f.Messages().Len() {
			if name := f.Messages().Get(i).FullName(); !types[name] {
				t.Errorf("no vector has a %s", name)
			}
		}
	}
}

// markTypes marks the types of m and of every message in it.
func markTypes(m protoreflect.Message, types map[protoreflect.FullName]bool) {
	types[m.Descriptor().FullName()] = true
	m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		switch {
		case f.Message() == nil || f.IsMap():
		case f.IsList():
			for i := range v.List().Len() {
				markTypes(v.List().Get(i).Message(), types)
			}
		default:
			markTypes(v.Message(), types)
		}
		return true
	})
}

// notificationsPage is the GetNotificationsResponse of Sharkfin or Flow.
type notificationsPage interface {
	GetNotifications() []*commonv1.Notification
	GetNextCursor() int64
	GetResyncRequired() bool
}

// checkNotificationsPage checks the cursor rules of GetNotificationsResponse.
func checkNotificationsPage(t *testing.T, i int, route string, page notificationsPage) {
	t.Helper()
	u, err := url.Parse(strings.TrimPrefix(route, "GET "))
	if err != nil {
		t.Fatal(err)
	}
	since, err := strconv.ParseInt(u.Query().Get("since"), 10, 64)
	if err != nil {
		t.Fatal(err)
	}
	if page.GetResyncRequired() {
		since = 0
	}
	last := since
	for _, n := range page.GetNotifications() {
		id, err := strconv.ParseInt(n.Id, 10, 64)
		if err != nil || id <= last {
			t.Errorf("step %d: notification %q after %d", i, n.Id, last)
		}
		last = id
	}
	if page.GetNextCursor() < last {
		t.Errorf("step %d: next_cursor %d is before %d", i, page.GetNextCursor(), last)
	}
}

// The device gets exactly these bytes, and FCM, which has only strings in its
// data, a form that reads the same.
func TestWakeEnvelopeBytes(t *testing.T) {
	want := `{"v":1,"route":"reg_1"}`
	raw, err := wire.Marshal(&pushrelayv1.WakeEnvelope{V: 1, Route: "reg_1"})
	if err != nil || string(raw) != want {
		t.Errorf("got %s, want %s, err %v", raw, want, err)
	}
	decodeReencode(t, `{"v":"1","route":"reg_1"}`, &pushrelayv1.WakeEnvelope{}, want)
}

// A new field here could tell the relay or the provider something about the Fort.
func TestWakeHasNoContent(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		want string
	}{
		{&pushrelayv1.WakeRequest{}, "urgency"},
		{&pushrelayv1.WakeEnvelope{}, "v route"},
	} {
		if got := strings.Join(fieldNames(c.msg), " "); got != c.want {
			t.Errorf("%T has the fields %q, want %q", c.msg, got, c.want)
		}
	}
}

func fieldNames(m proto.Message) (names []string) {
	fields := m.ProtoReflect().Descriptor().Fields()
	for i := range fields.Len() {
		names = append(names, string(fields.Get(i).Name()))
	}
	return names
}

// Every secret is marked, and none is in what Sharkfin or Flow answers.
func TestPushSecrets(t *testing.T) {
	secret := map[string]bool{
		"provider_token": true, "pending_handle": true, "challenge": true,
		"device_credential": true, "wake_token": true, "endpoint_url": true,
	}
	for _, f := range []protoreflect.FileDescriptor{
		pushrelayv1.File_workfort_pushrelay_v1_relay_proto,
		sharkfinv1.File_workfort_sharkfin_v1_push_api_proto,
		flowv1.File_workfort_flow_v1_push_api_proto,
	} {
		for i := range f.Messages().Len() {
			fields := f.Messages().Get(i).Fields()
			for j := range fields.Len() {
				fd := fields.Get(j)
				if got := fd.Options().(*descriptorpb.FieldOptions).GetDebugRedact(); got != secret[string(fd.Name())] {
					t.Errorf("%s: debug_redact is %v", fd.FullName(), got)
				}
			}
		}
	}
	for _, m := range []proto.Message{
		&sharkfinv1.GetPushSenderInfoResponse{}, &sharkfinv1.PushRegistrationMetadata{},
		&sharkfinv1.ListPushRegistrationsResponse{}, &commonv1.Ed25519PublicJwk{},
		&flowv1.GetPushSenderInfoResponse{}, &flowv1.PushRegistrationMetadata{},
		&flowv1.ListPushRegistrationsResponse{}, &flowv1.GetNotificationsResponse{},
	} {
		for _, name := range fieldNames(m) {
			if secret[name] || name == "d" {
				t.Errorf("%T has the secret %s", m, name)
			}
		}
	}
}

// The Fort picks the relay, never the caller.
func TestRelayRegistrationHasNoURL(t *testing.T) {
	for _, m := range []proto.Message{&sharkfinv1.RelayPushRegistration{}, &flowv1.RelayPushRegistration{}} {
		for _, name := range fieldNames(m) {
			if strings.Contains(name, "url") || strings.Contains(name, "origin") {
				t.Errorf("%T has %s", m, name)
			}
		}
	}
}
