package wire_test

import (
	"bytes"
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
)

type workflowVectors struct {
	ManifestKeys map[string][]string `json:"manifest_keys"`
	ArmoryKeys   map[string][]string `json:"armory_keys"`
	Entries      []struct {
		ID          string
		SameAs      string `json:"same_as"`
		Same        bool
		Published   json.RawMessage
		Canonical   string
		EntryDigest string `json:"entry_digest"`
	}
	Catalogs  []catalogEntryBody
	Responses []catalogEntryBody
}

func loadWorkflowVectors(t *testing.T) workflowVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_workflows_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v workflowVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Entries) == 0 || len(v.Catalogs) == 0 || len(v.Responses) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// canonicalWorkflow is the input of entry_digest for a workflow written as in
// catalog.json: only the manifest's keys, without empty lists.
func canonicalWorkflow(t *testing.T, keys map[string][]string, workflow []byte) string {
	t.Helper()
	dec := json.NewDecoder(bytes.NewReader(workflow))
	dec.UseNumber()
	var doc map[string]any
	if err := dec.Decode(&doc); err != nil {
		t.Fatal(err)
	}
	for k, x := range doc {
		list, ok := x.([]any)
		if !slices.Contains(keys["workflow"], k) || ok && len(list) == 0 {
			delete(doc, k)
		}
	}
	if assets, ok := doc["preview_assets"].([]any); ok {
		for _, a := range assets {
			asset := a.(map[string]any)
			for k := range asset {
				if !slices.Contains(keys["preview_asset"], k) {
					delete(asset, k)
				}
			}
		}
	}
	var b strings.Builder
	writeJCS(t, &b, doc)
	return b.String()
}

func TestArmoryWorkflowEntryDigest(t *testing.T) {
	v := loadWorkflowVectors(t)
	digests := map[string]string{}
	for _, e := range v.Entries {
		t.Run(e.ID, func(t *testing.T) {
			var w armoryv1.CatalogWorkflow
			if err := protojson.Unmarshal(e.Published, &w); err != nil { // refuses unknown keys
				t.Fatal(err)
			}
			checkBinary(t, &w)
			for from, raw := range map[string][]byte{"JSON": e.Published, "message": writeCatalogJSON(t, &w)} {
				if got := canonicalWorkflow(t, v.ManifestKeys, raw); got != e.Canonical {
					t.Errorf("canonical from %s:\n got %s\nwant %s", from, got, e.Canonical)
				}
			}
			if got := sha256Digest([]byte(e.Canonical)); got != e.EntryDigest || w.EntryDigest != got || !sha256DigestRE.MatchString(got) {
				t.Errorf("digest %s, want %s, published %s", got, e.EntryDigest, w.EntryDigest)
			}
			digests[e.ID] = e.EntryDigest
			if e.SameAs != "" && (digests[e.SameAs] == "" || e.Same != (e.EntryDigest == digests[e.SameAs])) {
				t.Errorf("same as %s: want %v", e.SameAs, e.Same)
			}
		})
	}
}

// Every field is either in the digest or written by Armory, so a new one needs a
// decision here.
func TestArmoryWorkflowEntryDigestKeys(t *testing.T) {
	v := loadWorkflowVectors(t)
	for key, m := range map[string]proto.Message{
		"workflow": &armoryv1.CatalogWorkflow{}, "author": &armoryv1.CatalogAuthor{}, "preview_asset": &armoryv1.CatalogPreviewAsset{},
	} {
		want := slices.Sorted(slices.Values(slices.Concat(v.ManifestKeys[key], v.ArmoryKeys[key])))
		var got []string
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			got = append(got, string(fields.Get(i).Name()))
		}
		slices.Sort(got)
		if !slices.Equal(got, want) {
			t.Errorf("%s has %v, want %v", key, got, want)
		}
	}
}

// Workflows change nothing for a reader that knows only apps, and no digest of an app.
func TestArmoryCatalogWorkflowsBesideApps(t *testing.T) {
	v := loadWorkflowVectors(t)
	appKeys := loadCatalogEntryVectors(t).ManifestKeys["app"]
	old := map[string]json.RawMessage{}
	for _, c := range v.Catalogs {
		t.Run(c.ID, func(t *testing.T) {
			var catalog armoryv1.Catalog
			if err := protojson.Unmarshal(c.Body, &catalog); err != nil {
				t.Fatal(err)
			}
			checkBinary(t, &catalog)
			var body map[string]json.RawMessage
			if err := json.Unmarshal(c.Body, &body); err != nil {
				t.Fatal(err)
			}
			if string(body["schema_version"]) != "1" || body["apps"] == nil {
				t.Error("an old reader refuses the catalog")
			}
			old[c.ID] = body["apps"]
			_, has := body["workflows"]
			if has != (c.ID != "before-workflows") {
				t.Errorf("workflows present: %v", has)
			}
			if out := writeCatalogJSON(t, &catalog); has && !sameJSON(t, out, c.Body) {
				t.Errorf("changes:\n got %s\nwant %s", out, c.Body)
			}
			for _, app := range catalog.Apps {
				if app.Container == nil {
					t.Errorf("%s has no container", app.Id)
				}
				if got := sha256Digest([]byte(canonicalEntry(t, appKeys, writeCatalogJSON(t, app)))); got != app.GetEntryDigest() {
					t.Errorf("%s: digest %s, want %s", app.Id, got, app.GetEntryDigest())
				}
			}
			for _, w := range catalog.Workflows {
				if got := sha256Digest([]byte(canonicalWorkflow(t, v.ManifestKeys, writeCatalogJSON(t, w)))); got != w.EntryDigest {
					t.Errorf("%s: digest %s, want %s", w.Id, got, w.EntryDigest)
				}
			}
		})
	}
	if !sameJSON(t, old["both"], old["before-workflows"]) || !sameJSON(t, old["both"], old["apps-only"]) {
		t.Error("the apps differ")
	}
	if !sameJSON(t, old["workflows-only"], []byte("[]")) || !sameJSON(t, old["empty"], []byte("[]")) {
		t.Error("the empty list of apps is missing")
	}
}

func TestArmoryWorkflowResponses(t *testing.T) {
	v := loadWorkflowVectors(t)
	bundles := map[string]bundleVector{}
	for _, b := range loadTemplateImportVectors(t).Bundles {
		bundles[b.ID] = b
	}
	digests := map[string]string{}
	check := func(t *testing.T, w *armoryv1.CatalogWorkflow) {
		t.Helper()
		if got := sha256Digest([]byte(canonicalWorkflow(t, v.ManifestKeys, writeCatalogJSON(t, w)))); got != w.EntryDigest {
			t.Errorf("%s: digest %s, want %s", w.Id, got, w.EntryDigest)
		}
		if d, ok := digests[w.Id]; ok && d != w.EntryDigest {
			t.Errorf("%s has another digest on another route", w.Id)
		}
		digests[w.Id] = w.EntryDigest
		for _, b := range bundles {
			if b.BundleDigest != w.BundleDigest {
				continue
			}
			if b.BundleSizeBytes != w.BundleSizeBytes {
				t.Errorf("%s: size %d, want %d", w.Id, w.BundleSizeBytes, b.BundleSizeBytes)
			}
			if hex := strings.TrimPrefix(b.BundleDigest, "sha256:"); !strings.HasSuffix(w.BundleUrl, "/"+hex+".json") {
				t.Errorf("%s: %s is the address of another bundle", w.Id, w.BundleUrl)
			}
			if want := previewSummary(decodeBundle(t, b.Canonical)); !proto.Equal(w.PreviewSummary, want) {
				t.Errorf("%s: summary\n got %v\nwant %v", w.Id, w.PreviewSummary, want)
			}
			return
		}
		t.Errorf("%s: no bundle has the digest", w.Id)
	}
	for _, r := range v.Responses {
		t.Run(r.ID, func(t *testing.T) {
			m := map[string]proto.Message{
				"workfort.armory.v1.ListCatalogWorkflowsResponse": &armoryv1.ListCatalogWorkflowsResponse{},
				"workfort.armory.v1.GetCatalogWorkflowResponse":   &armoryv1.GetCatalogWorkflowResponse{},
			}[r.Type]
			if m == nil {
				t.Fatalf("unknown type %s", r.Type)
			}
			if err := protojson.Unmarshal(r.Body, m); err != nil {
				t.Fatal(err)
			}
			checkBinary(t, m)
			if out := writeCatalogJSON(t, m); !sameJSON(t, out, r.Body) {
				t.Errorf("changes:\n got %s\nwant %s", out, r.Body)
			}
			switch m := m.(type) {
			case *armoryv1.ListCatalogWorkflowsResponse:
				for _, i := range m.Items {
					check(t, i.Workflow)
				}
			case *armoryv1.GetCatalogWorkflowResponse:
				check(t, m.Workflow.Workflow)
			}
		})
	}
	if len(digests) != 2 {
		t.Errorf("read %d workflows, want 2", len(digests))
	}
}
