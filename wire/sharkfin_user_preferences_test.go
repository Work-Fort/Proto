package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

type userPreferencesVectors struct {
	Defaults    json.RawMessage `json:"defaults"`
	Preferences []struct {
		ID                   string          `json:"id"`
		Body                 json.RawMessage `json:"body"`
		DecisionsNewestFirst bool            `json:"decisions_newest_first"`
	} `json:"preferences"`
	Updates []struct {
		ID     string          `json:"id"`
		Before json.RawMessage `json:"before"`
		Body   json.RawMessage `json:"body"`
		After  json.RawMessage `json:"after"`
		Event  json.RawMessage `json:"event"`
	} `json:"updates"`
	InvalidUpdates []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_updates"`
}

func loadUserPreferencesVectors(t *testing.T) userPreferencesVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_user_preferences.json")
	if err != nil {
		t.Fatal(err)
	}
	var v userPreferencesVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Defaults) == 0 || len(v.Preferences) == 0 || len(v.Updates) == 0 || len(v.InvalidUpdates) == 0 {
		t.Fatal("a group of vectors is empty")
	}
	return v
}

// checkPreferencesJSON writes m as Sharkfin does, with every field, and compares.
func checkPreferencesJSON(t *testing.T, m proto.Message, want json.RawMessage) {
	t.Helper()
	got, err := protojson.MarshalOptions{UseProtoNames: true, EmitDefaultValues: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	var g, w any
	if err := json.Unmarshal(got, &g); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(want, &w); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(g, w) {
		t.Errorf("got %s, want %s", got, want)
	}
}

func TestUserPreferences(t *testing.T) {
	for _, tc := range loadUserPreferencesVectors(t).Preferences {
		t.Run(tc.ID, func(t *testing.T) {
			var m sharkfinv1.UserPreferences
			if err := wire.Unmarshal(tc.Body, &m); err != nil {
				t.Fatal(err)
			}
			if m.GetDecisionsNewestFirst() != tc.DecisionsNewestFirst {
				t.Errorf("decisions_newest_first = %v", m.GetDecisionsNewestFirst())
			}
			checkPreferencesJSON(t, &m, tc.Body)
		})
	}
}

func TestUserPreferencesUpdates(t *testing.T) {
	v := loadUserPreferencesVectors(t)
	for _, tc := range v.Updates {
		t.Run(tc.ID, func(t *testing.T) {
			before := tc.Before
			if before == nil {
				before = v.Defaults
			}
			var prefs sharkfinv1.UserPreferences
			if err := wire.Unmarshal(before, &prefs); err != nil {
				t.Fatal(err)
			}
			var req sharkfinv1.UpdateUserPreferencesRequest
			if err := wire.Unmarshal(tc.Body, &req); err != nil {
				t.Fatal(err)
			}
			// An explicit false must survive the client's own encoding.
			body, err := wire.Marshal(&req)
			if err != nil {
				t.Fatal(err)
			}
			var sent sharkfinv1.UpdateUserPreferencesRequest
			if err := wire.Unmarshal(body, &sent); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(&req, &sent) {
				t.Errorf("request changed on the wire: %s", body)
			}

			if sent.DecisionsNewestFirst != nil {
				prefs.DecisionsNewestFirst = sent.GetDecisionsNewestFirst()
			}
			checkPreferencesJSON(t, &prefs, tc.After)
			if tc.Event != nil {
				checkPreferencesJSON(t, &sharkfinv1.UserPreferencesUpdatedEvent{Preferences: &prefs}, tc.Event)
			}
		})
	}
}

func TestUserPreferencesInvalidUpdates(t *testing.T) {
	for _, tc := range loadUserPreferencesVectors(t).InvalidUpdates {
		t.Run(tc.ID, func(t *testing.T) {
			if err := wire.Unmarshal(tc.Body, &sharkfinv1.UpdateUserPreferencesRequest{}); err == nil {
				t.Errorf("%s was accepted", tc.Body)
			}
		})
	}
}
