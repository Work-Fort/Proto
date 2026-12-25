package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// settingsSamples are Pylon runtime settings bodies: all settings, only the
// ones that can't be empty, a PATCH of some settings and one that empties
// everything that can be empty.
func settingsSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"pylon/v1/settings.json": &pylonv1.Settings{
			FortName:              "Example Fort",
			PollInterval:          "10s",
			ProbeTimeout:          "5s",
			RoutePrivateAddresses: []string{"10.20.0.5", "fd00:20::5"},
			AppDomain:             "apps.example",
			PublicUrl:             "https://fort.example",
		},
		"pylon/v1/settings_minimal.json": &pylonv1.Settings{PollInterval: "10s", ProbeTimeout: "5s"},
		"pylon/v1/patch_settings_request.json": &pylonv1.PatchSettingsRequest{
			PollInterval:          proto.String("1m30s"),
			RoutePrivateAddresses: &pylonv1.RoutePrivateAddresses{Addresses: []string{"10.20.0.6"}},
		},
		"pylon/v1/patch_settings_request_clear.json": &pylonv1.PatchSettingsRequest{
			FortName:              proto.String(""),
			RoutePrivateAddresses: &pylonv1.RoutePrivateAddresses{},
			AppDomain:             proto.String(""),
			PublicUrl:             proto.String(""),
		},
	}
}

func TestSettingsRoundTrip(t *testing.T) {
	for name, want := range settingsSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}

// A PATCH must tell a setting it doesn't name from one it empties.
func TestPatchSettingsPresence(t *testing.T) {
	for body, want := range map[string]*pylonv1.PatchSettingsRequest{
		`{}`:                             {},
		`{"fort_name":"second"}`:         {FortName: proto.String("second")},
		`{"fort_name":""}`:               {FortName: proto.String("")},
		`{"app_domain":""}`:              {AppDomain: proto.String("")},
		`{"public_url":""}`:              {PublicUrl: proto.String("")},
		`{"route_private_addresses":{}}`: {RoutePrivateAddresses: &pylonv1.RoutePrivateAddresses{}},
	} {
		got := &pylonv1.PatchSettingsRequest{}
		if err := wire.Unmarshal([]byte(body), got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", body, err, got)
		}
		if raw, err := wire.Marshal(got); err != nil || string(raw) != body {
			t.Errorf("got %s, err %v, want %s", raw, err, body)
		}
	}
}
