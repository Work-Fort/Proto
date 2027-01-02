package wire_test

import (
	"bytes"
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"slices"
	"strings"
	"testing"
	"unicode/utf16"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
)

type catalogEntryBody struct {
	ID, Type string
	Body     json.RawMessage
}

type catalogEntry struct {
	ID          string
	SameAsBase  *bool `json:"same_as_base"`
	Published   json.RawMessage
	Canonical   string
	EntryDigest string `json:"entry_digest"`
}

type catalogEntryVectors struct {
	ManifestKeys map[string][]string `json:"manifest_keys"`
	ArmoryKeys   []string            `json:"armory_keys"`
	Entries      []catalogEntry
	Inputs       []struct {
		ID, Request string
		App         json.RawMessage
		Status      int
		Code        string
	}
	Responses        []catalogEntryBody
	ResponsesWithout []catalogEntryBody `json:"responses_without"`
}

func loadCatalogEntryVectors(t *testing.T) catalogEntryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_catalog_entry_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v catalogEntryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Entries) == 0 || v.Entries[0].ID != "base" || len(v.Inputs) == 0 || len(v.Responses) == 0 || len(v.ResponsesWithout) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// writeJCS writes v in the form of RFC 8785. The only numbers in a manifest are
// integers, which stay as they are. encoding/json can't write the strings: it escapes
// U+2028 and U+2029.
func writeJCS(t *testing.T, b *strings.Builder, v any) {
	t.Helper()
	switch v := v.(type) {
	case nil:
		b.WriteString("null")
	case bool:
		fmt.Fprint(b, v)
	case json.Number:
		if _, err := v.Int64(); err != nil {
			t.Fatalf("%s is no integer", v)
		}
		b.WriteString(v.String())
	case string:
		b.WriteByte('"')
		for _, r := range v {
			if i := strings.IndexRune("\"\\\b\f\n\r\t", r); i >= 0 {
				b.WriteByte('\\')
				b.WriteByte(`"\bfnrt`[i])
			} else if r < 0x20 {
				fmt.Fprintf(b, `\u%04x`, r)
			} else {
				b.WriteRune(r)
			}
		}
		b.WriteByte('"')
	case []any:
		b.WriteByte('[')
		for i, x := range v {
			if i > 0 {
				b.WriteByte(',')
			}
			writeJCS(t, b, x)
		}
		b.WriteByte(']')
	case map[string]any:
		keys := slices.SortedFunc(maps.Keys(v), func(x, y string) int {
			return slices.Compare(utf16.Encode([]rune(x)), utf16.Encode([]rune(y)))
		})
		b.WriteByte('{')
		for i, k := range keys {
			if i > 0 {
				b.WriteByte(',')
			}
			writeJCS(t, b, k)
			b.WriteByte(':')
			writeJCS(t, b, v[k])
		}
		b.WriteByte('}')
	default:
		t.Fatalf("unexpected %T", v)
	}
}

// canonicalEntry is the input of entry_digest for an app written as in catalog.json. An
// empty tags is left out, so that apps without tags keep the digest from before the field.
func canonicalEntry(t *testing.T, manifestKeys []string, app []byte) string {
	t.Helper()
	dec := json.NewDecoder(bytes.NewReader(app))
	dec.UseNumber()
	var doc map[string]any
	if err := dec.Decode(&doc); err != nil {
		t.Fatal(err)
	}
	maps.DeleteFunc(doc, func(k string, _ any) bool { return !slices.Contains(manifestKeys, k) })
	if tags, ok := doc["tags"].([]any); ok && len(tags) == 0 {
		delete(doc, "tags")
	}
	var b strings.Builder
	writeJCS(t, &b, doc)
	return b.String()
}

// writeCatalogJSON writes a message as Armory does (catalog.proto).
func writeCatalogJSON(t *testing.T, m proto.Message) []byte {
	t.Helper()
	out, err := protojson.MarshalOptions{UseProtoNames: true, EmitDefaultValues: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	return out
}

// catalogApps are the apps anywhere in a message.
func catalogApps(m protoreflect.Message) []*armoryv1.CatalogApp {
	if app, ok := m.Interface().(*armoryv1.CatalogApp); ok {
		return []*armoryv1.CatalogApp{app}
	}
	var out []*armoryv1.CatalogApp
	m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		switch {
		case f.Message() == nil || f.IsMap():
		case f.IsList():
			for i := range v.List().Len() {
				out = append(out, catalogApps(v.List().Get(i).Message())...)
			}
		default:
			out = append(out, catalogApps(v.Message())...)
		}
		return true
	})
	return out
}

func TestArmoryEntryDigest(t *testing.T) {
	v := loadCatalogEntryVectors(t)
	base := v.Entries[0].EntryDigest
	for _, e := range v.Entries {
		t.Run(e.ID, func(t *testing.T) {
			var app armoryv1.CatalogApp
			if err := protojson.Unmarshal(e.Published, &app); err != nil { // refuses unknown keys
				t.Fatal(err)
			}
			checkBinary(t, &app)
			// The same from the JSON as served and from the message.
			for from, raw := range map[string][]byte{"JSON": e.Published, "message": writeCatalogJSON(t, &app)} {
				if got := canonicalEntry(t, v.ManifestKeys["app"], raw); got != e.Canonical {
					t.Errorf("canonical from %s:\n got %s\nwant %s", from, got, e.Canonical)
				}
			}
			if got := sha256Digest([]byte(e.Canonical)); got != e.EntryDigest || app.GetEntryDigest() != got || !sha256DigestRE.MatchString(got) {
				t.Errorf("digest %s, want %s, published %s", got, e.EntryDigest, app.GetEntryDigest())
			}
			if e.ID != "base" && (e.SameAsBase == nil || *e.SameAsBase != (e.EntryDigest == base)) {
				t.Error("same_as_base is wrong")
			}
			if strings.HasSuffix(app.GetContainer().GetImage(), e.EntryDigest) {
				t.Error("the entry digest is the image digest")
			}
		})
	}
}

// An app without tags has the digest from before the field, whether the key is absent or
// an empty list. Any change to the tags, also of their order, changes the digest.
func TestArmoryEntryDigestTags(t *testing.T) {
	const beforeTags = "sha256:ad42a3358a79ca721788ab9a793c95d88222b65ac5d0d258309b8a0f805b02dc"
	v := loadCatalogEntryVectors(t)
	seen := map[string]string{}
	for id, want := range map[string]struct {
		json string // of the key as published
		tags []string
	}{
		"base":           {"[]", nil},
		"tags-absent":    {"", nil},
		"tags":           {`["chat","matrix","self-hosted"]`, []string{"chat", "matrix", "self-hosted"}},
		"tags-reordered": {`["matrix","chat","self-hosted"]`, []string{"matrix", "chat", "self-hosted"}},
		"tags-changed":   {`["chat","matrix","federated"]`, []string{"chat", "matrix", "federated"}},
	} {
		i := slices.IndexFunc(v.Entries, func(e catalogEntry) bool { return e.ID == id })
		if i < 0 {
			t.Fatalf("no entry %s", id)
		}
		e := v.Entries[i]
		var published map[string]json.RawMessage
		if err := json.Unmarshal(e.Published, &published); err != nil {
			t.Fatal(err)
		}
		var key bytes.Buffer
		if raw, ok := published["tags"]; ok {
			if err := json.Compact(&key, raw); err != nil {
				t.Fatal(err)
			}
		}
		if key.String() != want.json {
			t.Errorf("%s publishes tags %q, want %q", id, key.String(), want.json)
		}
		var app, again armoryv1.CatalogApp
		if err := protojson.Unmarshal(e.Published, &app); err != nil {
			t.Fatal(err)
		}
		if err := protojson.Unmarshal(writeCatalogJSON(t, &app), &again); err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(app.GetTags(), want.tags) || !proto.Equal(&app, &again) {
			t.Errorf("%s has tags %q, then %q, want %q", id, app.GetTags(), again.GetTags(), want.tags)
		}
		got := sha256Digest([]byte(canonicalEntry(t, v.ManifestKeys["app"], writeCatalogJSON(t, &app))))
		if len(want.tags) == 0 {
			if got != beforeTags {
				t.Errorf("%s: digest %s, want the one from before tags", id, got)
			}
			continue
		}
		if other, ok := seen[got]; ok || got == beforeTags {
			t.Errorf("%s has the digest of another entry %s", id, other)
		}
		seen[got] = id
	}
}

// Every field of CatalogApp is either in the digest or written by Armory, so a new one
// needs a decision here.
func TestArmoryEntryDigestKeys(t *testing.T) {
	v := loadCatalogEntryVectors(t)
	for key, m := range map[string]proto.Message{
		"app": &armoryv1.CatalogApp{}, "author": &armoryv1.CatalogAuthor{}, "command": &armoryv1.CatalogCommand{},
		"container": &armoryv1.CatalogContainer{}, "volume": &armoryv1.CatalogVolume{}, "env": &armoryv1.CatalogEnvVar{},
	} {
		want := slices.Clone(v.ManifestKeys[key])
		if key == "app" {
			want = append(want, v.ArmoryKeys...)
		}
		var got []string
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			got = append(got, string(fields.Get(i).Name()))
		}
		slices.Sort(got)
		slices.Sort(want)
		if !slices.Equal(got, want) {
			t.Errorf("%s has %v, want %v", key, got, want)
		}
	}
}

func TestArmoryEntryDigestRefusedInManifest(t *testing.T) {
	v := loadCatalogEntryVectors(t)
	for _, x := range v.Inputs {
		// The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
		var raw map[string]json.RawMessage
		if err := json.Unmarshal(x.App, &raw); err != nil {
			t.Fatal(err)
		}
		var msg proto.Message = &armoryv1.CreateSubmissionRequest{}
		status, code := 201, ""
		if x.Request == "UpdateSubmissionRequest" {
			msg, status = &armoryv1.UpdateSubmissionRequest{}, 200
		}
		for _, key := range v.ArmoryKeys {
			if _, ok := raw[key]; ok {
				status, code = 422, "invalid_manifest"
			}
		}
		if status != x.Status || code != x.Code {
			t.Errorf("%s: %d %q, want %d %q", x.ID, status, code, x.Status, x.Code)
		}
		if err := protojson.Unmarshal(slices.Concat([]byte(`{"app":`), x.App, []byte(`}`)), msg); err != nil {
			t.Errorf("%s: %v", x.ID, err)
		}
	}
}

func TestArmoryEntryDigestResponses(t *testing.T) {
	v := loadCatalogEntryVectors(t)
	digests := map[string][]string{}
	for _, r := range v.Responses {
		m := unmarshalStrict(t, r)
		checkBinary(t, m)
		if out := writeCatalogJSON(t, m); !sameJSON(t, out, r.Body) {
			t.Errorf("%s changes:\n got %s\nwant %s", r.ID, out, r.Body)
		}
		for _, app := range catalogApps(m.ProtoReflect()) {
			want := sha256Digest([]byte(canonicalEntry(t, v.ManifestKeys["app"], writeCatalogJSON(t, app))))
			if app.GetEntryDigest() != want {
				t.Errorf("%s: %s has %q, want %s", r.ID, app.GetId(), app.GetEntryDigest(), want)
			}
			digests[r.ID] = append(digests[r.ID], app.GetEntryDigest())
		}
	}
	// A verification and updated_at change no digest, and every route has the same one.
	if len(digests["catalog"]) != 2 || !slices.Equal(digests["catalog"], digests["catalog-later"]) ||
		!slices.Equal(digests["catalog"], digests["list-apps"]) || !slices.Equal(digests["catalog"][:1], digests["get-app"]) {
		t.Errorf("digests differ: %v", digests)
	}
	for _, r := range v.ResponsesWithout {
		apps := catalogApps(unmarshalStrict(t, r).ProtoReflect())
		if len(apps) == 0 {
			t.Errorf("%s has no app", r.ID)
		}
		for _, app := range apps {
			if app.EntryDigest != nil || app.Verification != nil || app.SecurityScan != nil || app.ReleaseArtifacts != nil {
				t.Errorf("%s has what only the public catalog has", r.ID)
			}
		}
	}
}

func unmarshalStrict(t *testing.T, r catalogEntryBody) proto.Message {
	t.Helper()
	m := map[string]proto.Message{
		"workfort.armory.v1.Catalog":                    &armoryv1.Catalog{},
		"workfort.armory.v1.ListAppsResponse":           &armoryv1.ListAppsResponse{},
		"workfort.armory.v1.GetAppResponse":             &armoryv1.GetAppResponse{},
		"workfort.armory.v1.SubmissionResponse":         &armoryv1.SubmissionResponse{},
		"workfort.armory.v1.GetAdminSubmissionResponse": &armoryv1.GetAdminSubmissionResponse{},
	}[r.Type]
	if m == nil {
		t.Fatalf("%s: unknown type %s", r.ID, r.Type)
	}
	if err := protojson.Unmarshal(r.Body, m); err != nil {
		t.Fatalf("%s: %v", r.ID, err)
	}
	return m
}
