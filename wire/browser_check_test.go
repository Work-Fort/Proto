package wire_test

import (
	"regexp"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// browserCheckSamples are Pylon browser check bodies: a new check, and one that
// ended in each way.
func browserCheckSamples() map[string]proto.Message {
	check := func(id, random string, state pylonv1.BrowserCheckState, failures ...string) *pylonv1.BrowserCheck {
		return &pylonv1.BrowserCheck{
			Id:        id,
			Url:       "http://pylon-check-" + random + ".localhost:8480/.well-known/workfort/browser-check/",
			State:     state,
			Failures:  failures,
			ExpiresAt: timestamppb.New(firedAt.Add(time.Minute)),
			CreatedAt: timestamppb.New(firedAt),
		}
	}
	const (
		first  = "3f9a1c07be52d846a0e17b6c94d2f358"
		second = "b81d40e6f7295ac3180c6e9d5b27fa04"
		third  = "0c5e72a9d1384bf69e20d7a4f1b36c8d"
	)
	return map[string]proto.Message{
		"pylon/v1/create_browser_check_response.json": &pylonv1.CreateBrowserCheckResponse{
			Check: check("chk_3f9a", first, pylonv1.BrowserCheckState_BROWSER_CHECK_STATE_PENDING),
		},
		"pylon/v1/get_browser_check_response_passed.json": &pylonv1.GetBrowserCheckResponse{
			Check: check("chk_3f9a", first, pylonv1.BrowserCheckState_BROWSER_CHECK_STATE_PASSED),
		},
		"pylon/v1/get_browser_check_response_failed.json": &pylonv1.GetBrowserCheckResponse{
			Check: check("chk_b81d", second, pylonv1.BrowserCheckState_BROWSER_CHECK_STATE_FAILED, "cookie_dropped"),
		},
		"pylon/v1/get_browser_check_response_expired.json": &pylonv1.GetBrowserCheckResponse{
			Check: check("chk_0c5e", third, pylonv1.BrowserCheckState_BROWSER_CHECK_STATE_EXPIRED, "not_reached"),
		},
	}
}

func TestBrowserCheckRoundTrip(t *testing.T) {
	url := regexp.MustCompile(`^http://pylon-check-[0-9a-f]+\.localhost:[0-9]+/\.well-known/workfort/browser-check/$`)
	for name, want := range browserCheckSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
		check := want.(interface{ GetCheck() *pylonv1.BrowserCheck }).GetCheck()
		if !url.MatchString(check.GetUrl()) {
			t.Errorf("%s: url %q doesn't have the documented form", name, check.GetUrl())
		}
	}
}

func TestBrowserCheckRequests(t *testing.T) {
	for want, msg := range map[string]proto.Message{
		`{}`:                &pylonv1.CreateBrowserCheckRequest{},
		`{"id":"chk_3f9a"}`: &pylonv1.GetBrowserCheckRequest{Id: "chk_3f9a"},
	} {
		raw, err := wire.Marshal(msg)
		if err != nil || string(raw) != want {
			t.Errorf("got %s, err %v, want %s", raw, err, want)
		}
		got := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, msg) {
			t.Errorf("%s: err %v, got %v", want, err, got)
		}
	}
}
