package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

type discoveryVectors struct {
	KnownIcons  []string `json:"known_icons"`
	Propagation []struct {
		ID        string          `json:"id"`
		ProjectID *string         `json:"project_id"`
		Manifest  json.RawMessage `json:"manifest"`
		Entry     json.RawMessage `json:"entry"`
	} `json:"propagation"`
	Icons []struct {
		Icon  string `json:"icon"`
		Valid bool   `json:"valid"`
		Shown string `json:"shown"`
	} `json:"icons"`
	Lookups []struct {
		ID       string            `json:"id"`
		Ref      string            `json:"ref"`
		Services []json.RawMessage `json:"services"`
		Service  *string           `json:"service"`
	} `json:"lookups"`
}

func loadDiscoveryVectors(t *testing.T) discoveryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/service_discovery_metadata.json")
	if err != nil {
		t.Fatal(err)
	}
	var v discoveryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Propagation) == 0 || len(v.Icons) == 0 || len(v.Lookups) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

var (
	entityPrefix = regexp.MustCompile(`^[a-z][a-z0-9]{0,30}_$`)
	iconKey      = regexp.MustCompile(`^[a-z][a-z0-9-]{0,31}$`)
)

// propagate is what Pylon copies from a manifest, as service.proto documents
// it.
func propagate(m *commonv1.ServiceManifest, projectID *string) *pylonv1.ServiceEntry {
	e := &pylonv1.ServiceEntry{}
	if iconKey.MatchString(m.GetIcon()) {
		e.Icon = m.GetIcon()
	}
	if projectID != nil {
		return e
	}
	for _, p := range m.GetEntityPrefixes() {
		if len(e.EntityPrefixes) < 32 && entityPrefix.MatchString(p) && !slices.Contains(e.EntityPrefixes, p) {
			e.EntityPrefixes = append(e.EntityPrefixes, p)
		}
	}
	return e
}

func TestDiscoveryMetadataPropagation(t *testing.T) {
	for _, v := range loadDiscoveryVectors(t).Propagation {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.common.v1.ServiceManifest", v.Manifest).(*commonv1.ServiceManifest)
			checkBinary(t, m)
			want := decodeStrict(t, "workfort.pylon.v1.ServiceEntry", v.Entry).(*pylonv1.ServiceEntry)
			checkBinary(t, want)
			got := propagate(m, v.ProjectID)
			if !slices.Equal(got.GetEntityPrefixes(), want.GetEntityPrefixes()) || got.GetIcon() != want.GetIcon() {
				t.Errorf("got %v, want %v", got, want)
			}
		})
	}
}

func TestDiscoveryIcons(t *testing.T) {
	vectors := loadDiscoveryVectors(t)
	for _, v := range vectors.Icons {
		if got := iconKey.MatchString(v.Icon); got != v.Valid {
			t.Errorf("%q: valid %v, want %v", v.Icon, got, v.Valid)
		}
		shown := "grid"
		if slices.Contains(vectors.KnownIcons, v.Icon) {
			shown = v.Icon
		}
		if shown != v.Shown {
			t.Errorf("%q: shows %q, want %q", v.Icon, shown, v.Shown)
		}
	}
}

func TestDiscoveryPrefixLookups(t *testing.T) {
	for _, v := range loadDiscoveryVectors(t).Lookups {
		t.Run(v.ID, func(t *testing.T) {
			prefix, _, found := strings.Cut(v.Ref, "_")
			var claims []string
			for _, raw := range v.Services {
				e := decodeStrict(t, "workfort.pylon.v1.ServiceEntry", raw).(*pylonv1.ServiceEntry)
				if found && e.GetProjectId() == "" && slices.Contains(e.GetEntityPrefixes(), prefix+"_") {
					claims = append(claims, e.GetName())
				}
			}
			var got *string
			if len(claims) == 1 {
				got = &claims[0]
			}
			if !reflect.DeepEqual(got, v.Service) {
				t.Errorf("claims %v, want service %v", claims, v.Service)
			}
		})
	}
}

// TestDiscoveryMetadataOldReader reads new messages with the types from before
// the fields.
func TestDiscoveryMetadataOldReader(t *testing.T) {
	const body = `{"name":"flow","entity_prefixes":["wi_"],"icon":"list"}`
	for _, m := range []interface {
		proto.Message
		GetEntityPrefixes() []string
		GetIcon() string
	}{&commonv1.ServiceManifest{}, &pylonv1.ServiceEntry{}} {
		if err := wire.Unmarshal([]byte(body), m); err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(m.GetEntityPrefixes(), []string{"wi_"}) || m.GetIcon() != "list" {
			t.Errorf("got %v", m)
		}
		old := withoutFields(t, m, "entity_prefixes", "icon")
		if err := wire.Unmarshal([]byte(body), old); err != nil {
			t.Fatal(err)
		}
		if out, err := wire.Marshal(old); err != nil || string(out) != `{"name":"flow"}` {
			t.Errorf("old reader: %s, %v", out, err)
		}
	}
}
