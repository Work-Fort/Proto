package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	"github.com/Work-Fort/Proto/wire"
)

// combineSettingsSamples are the bodies of Combine's settings API.
func combineSettingsSamples() map[string]proto.Message {
	at := timestamppb.New(firedAt)
	empty := &combinev1.Setting{
		Key: "upstream_token_files", Value: proto.String(""), Source: "database", Default: proto.String(""),
		Description: "Token files for upstream forges, as host=path pairs separated by commas.",
		ValueType:   combinev1.SettingValueType_SETTING_VALUE_TYPE_TEXT,
	}
	change := &combinev1.SettingChange{
		Id: "chg_4c1d", Key: "git_maintenance_workers", OldValue: "2", NewValue: "4",
		ActorId: "usr_1", ActorName: "alice", AuthMethod: "oidc", CreatedAt: at,
	}
	return map[string]proto.Message{
		"combine/v1/list_settings_response.json": &combinev1.ListSettingsResponse{
			Settings: []*combinev1.Setting{
				{
					Key: "git_maintenance_workers", Value: proto.String("4"), Source: "database", Default: proto.String("2"),
					Description: "Repositories maintained at the same time.",
					ValueType:   combinev1.SettingValueType_SETTING_VALUE_TYPE_INTEGER,
				},
				{
					Key: "hive_team_stale_after", Value: proto.String("1h0m0s"), Source: "default", Default: proto.String("1h0m0s"),
					Description: "How long the last team directory stays in use when Hive does not answer.",
					ValueType:   combinev1.SettingValueType_SETTING_VALUE_TYPE_DURATION,
				},
				{
					Key: "git_maintenance_schedule", Value: proto.String("@daily"), Source: "environment", Default: proto.String("disabled"),
					Description: "When Git maintenance runs.",
					ValueType:   combinev1.SettingValueType_SETTING_VALUE_TYPE_SCHEDULE,
				},
				{
					Key: "web_bundle_budget", Value: proto.String("lots"), Source: "database", Default: proto.String("100GiB"),
					Description: "Storage for all web bundles.", Error: "not a size with a unit",
					ValueType: combinev1.SettingValueType_SETTING_VALUE_TYPE_SIZE,
				},
				{
					Key: "git_ref_format", Value: proto.String("files"), Source: "config_file", Default: proto.String("files"),
					Description:   "How new repositories store refs.",
					ValueType:     combinev1.SettingValueType_SETTING_VALUE_TYPE_CHOICE,
					AllowedValues: []string{"files", "reftable"},
				},
				empty,
			},
		},
		"combine/v1/setting_empty_value.json":    empty,
		"combine/v1/update_setting_request.json": &combinev1.UpdateSettingRequest{Value: proto.String("4")},
		"combine/v1/update_setting_request_clear.json": &combinev1.UpdateSettingRequest{
			Value: proto.String(""),
		},
		"combine/v1/setting_change.json": change,
		"combine/v1/list_setting_changes_response.json": &combinev1.ListSettingChangesResponse{
			Changes: []*combinev1.SettingChange{
				change,
				{
					Id: "chg_3b0c", Key: "git_maintenance_workers", NewValue: "2",
					ActorId: "system", ActorName: "Combine", AuthMethod: "startup-import", CreatedAt: at,
				},
			},
		},
		"combine/v1/setting_error_invalid.json": &combinev1.ApiError{
			Error: "git_maintenance_workers: must be a whole number of 1 or more", Code: "invalid_setting",
		},
	}
}

func TestCombineSettingsRoundTrip(t *testing.T) {
	for name, want := range combineSettingsSamples() {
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

// An older server sends no value_type or allowed_values, and writes empty fields.
func TestCombineSettingReadsOlderBody(t *testing.T) {
	msg := &combinev1.Setting{}
	decodeReencode(t,
		`{"key":"upstream_token_files","value":"","source":"default","default":"","description":"Token files.","error":""}`,
		msg,
		`{"key":"upstream_token_files","value":"","source":"default","default":"","description":"Token files."}`)
	if msg.GetValueType() != combinev1.SettingValueType_SETTING_VALUE_TYPE_UNSPECIFIED {
		t.Errorf("value_type = %v", msg.GetValueType())
	}
}

// The server must tell "clear this setting" from a missing value.
func TestUpdateSettingRequestPresence(t *testing.T) {
	for body, present := range map[string]bool{
		`{"value":""}`: true, `{"value":"4"}`: true, `{}`: false, `{"value":null}`: false,
	} {
		var req combinev1.UpdateSettingRequest
		if err := wire.Unmarshal([]byte(body), &req); err != nil || (req.Value != nil) != present {
			t.Errorf("%s: err %v, value present %v", body, err, req.Value != nil)
		}
	}
	if err := wire.Unmarshal([]byte(`{"value":4}`), &combinev1.UpdateSettingRequest{}); err == nil {
		t.Error("a number was accepted as value")
	}
}
