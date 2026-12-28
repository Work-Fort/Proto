package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"slices"
	"testing"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type directoryRoleVectors struct {
	Directories []struct {
		ID      string              `json:"id"`
		RoleIDs map[string][]string `json:"role_ids"`
		Body    json.RawMessage     `json:"body"`
	} `json:"directories"`
	ExplicitEmpty []struct {
		ID      string          `json:"id"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
	} `json:"explicit_empty"`
}

func loadDirectoryRoleVectors(t *testing.T) directoryRoleVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_directory_role_ids.json")
	if err != nil {
		t.Fatal(err)
	}
	var v directoryRoleVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Directories) == 0 || len(v.ExplicitEmpty) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func TestDirectoryRoleIDs(t *testing.T) {
	for _, v := range loadDirectoryRoleVectors(t).Directories {
		t.Run(v.ID, func(t *testing.T) {
			dir := decodeStrict(t, "workfort.hive.v1.TeamDirectory", v.Body).(*hivev1.TeamDirectory)
			checkBinary(t, dir)
			seen := map[string]bool{}
			for _, team := range dir.GetTeams() {
				for _, m := range team.GetMembers() {
					seen[m.GetPrincipal()] = true
					want, ok := v.RoleIDs[m.GetPrincipal()]
					if !ok || !slices.Equal(m.GetRoleIds(), want) {
						t.Errorf("%s in %s has roles %v, want %v", m.GetPrincipal(), team.GetSlug(), m.GetRoleIds(), want)
					}
				}
			}
			if len(seen) != len(v.RoleIDs) {
				t.Errorf("principals %v, want those of %v", seen, v.RoleIDs)
			}
		})
	}
}

// TestDirectoryRoleIDsEmptyIsOmitted checks that a member without roles looks
// the same as one from a Hive that doesn't send the field.
func TestDirectoryRoleIDsEmptyIsOmitted(t *testing.T) {
	for _, v := range loadDirectoryRoleVectors(t).ExplicitEmpty {
		t.Run(v.ID, func(t *testing.T) {
			var dir hivev1.TeamDirectory
			if err := wire.Unmarshal(v.Body, &dir); err != nil {
				t.Fatal(err)
			}
			out, err := wire.Marshal(&dir)
			if err != nil {
				t.Fatal(err)
			}
			var got, want any
			if json.Unmarshal(out, &got) != nil || json.Unmarshal(v.Written, &want) != nil || !reflect.DeepEqual(got, want) {
				t.Errorf("got %s\nwant %s", out, v.Written)
			}
		})
	}
}
