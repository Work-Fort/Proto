package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/durationpb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// preferencesSamples are the bodies of Flow's /v1/me/preferences and
// /v1/me/action-summary, with and without a badge window.
func preferencesSamples() map[string]proto.Message {
	day := &flowv1.UserPreferences{BadgeDueWithin: durationpb.New(24 * time.Hour)}
	tags := &flowv1.UserPreferences{NoticeMentions: &flowv1.NoticeMentions{Comments: proto.Bool(true), Status: proto.Bool(false)}}
	workspace := &flowv1.UserPreferences{
		QuickViewDiscussionHidden: proto.Bool(false),
		WorkspaceViews:            map[string]string{"ins_1": "view_1", "ins_2": "view_2"},
		WorkspaceScopes:           map[string]string{"ins_1": "active", "ins_2": "all"},
	}
	// An empty value removes the key; keys left out are kept.
	removeKeys := &flowv1.UserPreferences{
		WorkspaceViews:  map[string]string{"ins_1": ""},
		WorkspaceScopes: map[string]string{"ins_1": "", "ins_2": "active"},
	}
	return map[string]proto.Message{
		"flow/v1/get_my_preferences_response_workspace.json":               &flowv1.GetMyPreferencesResponse{Preferences: workspace},
		"flow/v1/update_my_preferences_request_workspace.json":             &flowv1.UpdateMyPreferencesRequest{Preferences: workspace},
		"flow/v1/update_my_preferences_request_workspace_remove.json":      &flowv1.UpdateMyPreferencesRequest{Preferences: removeKeys},
		"flow/v1/update_my_preferences_request_notice_mentions.json":       &flowv1.UpdateMyPreferencesRequest{Preferences: tags},
		"flow/v1/update_my_preferences_request_clear_notice_mentions.json": &flowv1.UpdateMyPreferencesRequest{ClearNoticeMentions: true},
		"flow/v1/get_my_preferences_response.json":                         &flowv1.GetMyPreferencesResponse{Preferences: day},
		"flow/v1/get_my_preferences_response_unset.json":                   &flowv1.GetMyPreferencesResponse{Preferences: &flowv1.UserPreferences{}},
		"flow/v1/update_my_preferences_request.json":                       &flowv1.UpdateMyPreferencesRequest{Preferences: day},
		"flow/v1/update_my_preferences_request_clear.json":                 &flowv1.UpdateMyPreferencesRequest{ClearBadgeDueWithin: true},
		"flow/v1/update_my_preferences_response.json":                      &flowv1.UpdateMyPreferencesResponse{Preferences: day},
		"flow/v1/action_summary.json": &flowv1.ActionSummary{
			AssignedCount: proto.Int32(2), ApprovalCount: proto.Int32(1), TotalCount: proto.Int32(3),
		},
		// A window is set and nothing is due within it.
		"flow/v1/action_summary_window.json": &flowv1.ActionSummary{
			AssignedCount: proto.Int32(1), ApprovalCount: proto.Int32(0), TotalCount: proto.Int32(1),
			DueSoonCount: proto.Int32(0),
		},
	}
}

// A zero window and no window are different values, and so are a zero
// due_soon_count and none, and a kind of notice turned off and one not set.
func TestPreferencesPresence(t *testing.T) {
	for want, msg := range map[string]proto.Message{
		`{}`:                                     &flowv1.UserPreferences{},
		`{"badge_due_within":"0s"}`:              &flowv1.UserPreferences{BadgeDueWithin: durationpb.New(0)},
		`{"notice_mentions":{"status":false}}`:   &flowv1.UserPreferences{NoticeMentions: &flowv1.NoticeMentions{Status: proto.Bool(false)}},
		`{"quick_view_discussion_hidden":false}`: &flowv1.UserPreferences{QuickViewDiscussionHidden: proto.Bool(false)},
		`{"quick_view_discussion_hidden":true}`:  &flowv1.UserPreferences{QuickViewDiscussionHidden: proto.Bool(true)},
		`{"workspace_views":{"ins_1":""}}`:       &flowv1.UserPreferences{WorkspaceViews: map[string]string{"ins_1": ""}},
		`{"workspace_scopes":{"ins_1":""}}`:      &flowv1.UserPreferences{WorkspaceScopes: map[string]string{"ins_1": ""}},
		`{"total_count":0}`:                      &flowv1.ActionSummary{TotalCount: proto.Int32(0)},
		`{"due_soon_count":0}`:                   &flowv1.ActionSummary{DueSoonCount: proto.Int32(0)},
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
