package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Without a target the key is left out, which clears it in an update. A target
// is written as a string, and read as a string or a number in both key styles.
func TestAllotPreferencesTarget(t *testing.T) {
	for _, tc := range []struct {
		name string
		msg  proto.Message
		want string
	}{
		{"update clears", &allotv1.UpdateUserPreferencesRequest{}, `{}`},
		{"update sets", &allotv1.UpdateUserPreferencesRequest{MonthlyTargetUsdMicros: proto.Int64(250_000_000)}, `{"monthly_target_usd_micros":"250000000"}`},
		{"no target", &allotv1.GetUserPreferencesResponse{Preferences: &allotv1.UserPreferences{}}, `{"preferences":{}}`},
		// Presence survives, so a server can refuse 0 instead of taking it as unset.
		{"zero is not unset", &allotv1.UpdateUserPreferencesRequest{MonthlyTargetUsdMicros: proto.Int64(0)}, `{"monthly_target_usd_micros":"0"}`},
	} {
		got, err := wire.Marshal(tc.msg)
		if err != nil {
			t.Fatalf("%s: %v", tc.name, err)
		}
		if string(got) != tc.want {
			t.Errorf("%s: got %s, want %s", tc.name, got, tc.want)
		}
	}

	const want = `{"preferences":{"monthly_target_usd_micros":"250000000"}}`
	decodeReencode(t, `{"preferences":{"monthlyTargetUsdMicros":250000000}}`, &allotv1.GetUserPreferencesResponse{}, want)
	decodeReencode(t, want, &allotv1.UpdateUserPreferencesResponse{}, want)
}
