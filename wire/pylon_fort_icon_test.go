package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"regexp"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

type fortIconVector struct {
	ID      string          `json:"id"`
	Body    json.RawMessage `json:"body"`
	Written json.RawMessage `json:"written"`
	HasIcon bool            `json:"has_icon"`
	CanEdit bool            `json:"can_edit"`
}

type fortIconVectors struct {
	Sizes        []uint32         `json:"sizes"`
	ServiceLists []fortIconVector `json:"service_lists"`
	IconInfos    []fortIconVector `json:"icon_infos"`
	Events       []struct {
		ID      string          `json:"id"`
		Body    json.RawMessage `json:"body"`
		Cleared bool            `json:"cleared"`
	} `json:"events"`
}

var fortIconDigest = regexp.MustCompile(`^[0-9a-f]{64}$`)

func loadFortIconVectors(t *testing.T) fortIconVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/pylon_fort_icon_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v fortIconVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.ServiceLists) == 0 || len(v.IconInfos) == 0 || len(v.Events) == 0 {
		t.Fatal("vectors are missing")
	}
	if want := []uint32{16, 24, 32, 48, 64, 128, 256, 512}; !slices.Equal(v.Sizes, want) {
		t.Fatalf("sizes are %v, want %v", v.Sizes, want)
	}
	return v
}

// checkFortIcon checks that an icon has all of its fields, and no icon none.
func checkFortIcon(t *testing.T, info *pylonv1.FortIconInfo, v fortIconVector, sizes []uint32) {
	t.Helper()
	if info == nil {
		t.Fatal("no icon info")
	}
	if info.GetCanEdit() != v.CanEdit {
		t.Errorf("can_edit is %v, want %v", info.GetCanEdit(), v.CanEdit)
	}
	if !v.HasIcon {
		if info.Sha256 != nil || len(info.GetSizes()) != 0 || info.UpdatedAt != nil {
			t.Errorf("no icon, but got %v", info)
		}
		return
	}
	if !fortIconDigest.MatchString(info.GetSha256()) || !slices.Equal(info.GetSizes(), sizes) || info.UpdatedAt == nil {
		t.Errorf("incomplete icon: %v", info)
	}
}

func TestFortIconOnServiceList(t *testing.T) {
	vectors := loadFortIconVectors(t)
	covered := map[[2]bool]bool{}
	for _, v := range vectors.ServiceLists {
		t.Run(v.ID, func(t *testing.T) {
			list := &pylonv1.ServiceList{}
			readVector(t, "workfort.pylon.v1.ServiceList", v.Body, v.Written, list)
			checkFortIcon(t, list.FortIcon, v, vectors.Sizes)
		})
		covered[[2]bool{v.HasIcon, v.CanEdit}] = true
	}
	if len(covered) != 4 {
		t.Errorf("covers %v, want set and unset, each with can_edit true and false", covered)
	}
}

func TestFortIconInfo(t *testing.T) {
	vectors := loadFortIconVectors(t)
	for _, v := range vectors.IconInfos {
		t.Run(v.ID, func(t *testing.T) {
			info := &pylonv1.FortIconInfo{}
			readVector(t, "workfort.pylon.v1.FortIconInfo", v.Body, v.Written, info)
			checkFortIcon(t, info, v, vectors.Sizes)
		})
	}
}

func TestFortIconUpdated(t *testing.T) {
	vectors := loadFortIconVectors(t)
	var cleared []bool
	for _, v := range vectors.Events {
		t.Run(v.ID, func(t *testing.T) {
			event := &pylonv1.FortIconUpdated{}
			typ, at, err := wire.UnmarshalStandardWebhook(v.Body, event)
			if err != nil || typ != "fort_icon.updated" {
				t.Fatalf("got type %q (%v)", typ, err)
			}
			checkBinary(t, event)
			out, err := wire.MarshalStandardWebhook(typ, at, event)
			if err != nil {
				t.Fatal(err)
			}
			var got, want any
			if json.Unmarshal(out, &got) != nil || json.Unmarshal(v.Body, &want) != nil || !reflect.DeepEqual(got, want) {
				t.Errorf("changes on the wire:\n got %s\nwant %s", out, v.Body)
			}
			if event.GetCleared() != v.Cleared || event.GetFort() == "" || event.GetActor() == nil || event.OccurredAt == nil {
				t.Errorf("got %v", event)
			}
			if v.Cleared && (event.Sha256 != nil || len(event.GetSizes()) != 0) {
				t.Errorf("cleared, but got %v", event)
			}
			if !v.Cleared && (!fortIconDigest.MatchString(event.GetSha256()) || !slices.Equal(event.GetSizes(), vectors.Sizes)) {
				t.Errorf("incomplete icon: %v", event)
			}
		})
		cleared = append(cleared, v.Cleared)
	}
	if !slices.Equal(cleared, []bool{false, true}) {
		t.Errorf("cleared is %v, want a new icon and a removed one", cleared)
	}
}

// The unauthenticated discovery answer says nothing about the icon.
func TestDiscoveryHasNoFortIcon(t *testing.T) {
	fields := proto.Message(&pylonv1.DiscoveryResponse{}).ProtoReflect().Descriptor().Fields()
	var got []string
	for i := range fields.Len() {
		got = append(got, string(fields.Get(i).Name()))
	}
	if want := []string{"fort", "oidc"}; !slices.Equal(got, want) {
		t.Errorf("fields are %v, want %v", got, want)
	}
}
