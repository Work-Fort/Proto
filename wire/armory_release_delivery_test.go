package wire_test

import (
	"cmp"
	"encoding/json"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
)

type deliveryPlatform struct {
	Platform, Manifest, Config string
}

type deliveryRelease struct {
	ReleaseID   string  `json:"release_id"`
	AppID       string  `json:"app_id"`
	EntryDigest string  `json:"entry_digest"`
	SourceIndex *string `json:"source_index"` // nil if the source image has none
	Platforms   []deliveryPlatform
}

type deliveryFile struct {
	Status int
	Text   string
}

type deliveryInstall struct {
	ID        string
	ReleaseID string `json:"release_id"`
	Platform  string
	Binding   json.RawMessage
	Cached    []string
	Changed   map[string]deliveryFile
	Fetched   []string
	Result    string
}

type deliveryVectors struct {
	Layers   []string
	Releases []deliveryRelease
	Catalog  json.RawMessage
	Inputs   []struct {
		ID     string
		App    json.RawMessage
		Status int
		Code   string
	}
	URLs []struct {
		ReleaseID string `json:"release_id"`
		Platform  string
		URLs      []string
	}
	BaseURLs []struct {
		ID, URL string
		Valid   bool
	} `json:"base_urls"`
	Installs   []deliveryInstall
	Delistings []struct {
		ID               string
		Published        map[string]string
		Delisted         string
		DeletedManifests []string `json:"deleted_manifests"`
		KeptBlobs        []string `json:"kept_blobs"`
	}
}

func loadDeliveryVectors(t *testing.T) deliveryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_release_delivery_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v deliveryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Layers) == 0 || len(v.Releases) == 0 || len(v.Inputs) == 0 || len(v.URLs) == 0 ||
		len(v.BaseURLs) == 0 || len(v.Installs) == 0 || len(v.Delistings) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func (v deliveryVectors) release(t *testing.T, id string) deliveryRelease {
	t.Helper()
	i := slices.IndexFunc(v.Releases, func(r deliveryRelease) bool { return r.ReleaseID == id })
	if i < 0 {
		t.Fatalf("no release %s", id)
	}
	return v.Releases[i]
}

type ociDescriptor struct {
	MediaType, Digest string
	Size              int64
}

type ociManifest struct {
	MediaType string
	Config    ociDescriptor
	Layers    []ociDescriptor
}

// blobs is the config and then each layer once.
func (m ociManifest) blobs() []ociDescriptor {
	var out []ociDescriptor
	for _, d := range append([]ociDescriptor{m.Config}, m.Layers...) {
		if !slices.ContainsFunc(out, func(o ociDescriptor) bool { return o.Digest == d.Digest }) {
			out = append(out, d)
		}
	}
	return out
}

func (p deliveryPlatform) parsed(t *testing.T) ociManifest {
	t.Helper()
	var m ociManifest
	if err := json.Unmarshal([]byte(p.Manifest), &m); err != nil {
		t.Fatal(err)
	}
	return m
}

// binding is what the public catalog has about a release.
func (r deliveryRelease) binding(t *testing.T, base string) *armoryv1.ReleaseArtifactBinding {
	t.Helper()
	b := &armoryv1.ReleaseArtifactBinding{ReleaseId: r.ReleaseID, ArtifactBaseUrl: base}
	if r.SourceIndex != nil {
		b.SourceIndexDigest = proto.String(sha256Digest([]byte(*r.SourceIndex)))
	}
	for _, p := range r.Platforms {
		m := p.parsed(t)
		x := &armoryv1.ReleaseArtifactPlatform{
			Platform:               p.Platform,
			PlatformManifestDigest: sha256Digest([]byte(p.Manifest)), ManifestMediaType: m.MediaType, ManifestSizeBytes: int64(len(p.Manifest)),
			ConfigDigest: sha256Digest([]byte(p.Config)), ConfigSizeBytes: int64(len(p.Config)),
			TotalSizeBytes: int64(len(p.Manifest)),
		}
		for _, d := range m.blobs() {
			x.TotalSizeBytes += d.Size
		}
		b.Platforms = append(b.Platforms, x)
	}
	return b
}

// The form of artifact_base_url in catalog.proto.
var artifactBaseURLRE = regexp.MustCompile(`^https://[a-z0-9-]+(\.[a-z0-9-]+)*(:[0-9]{1,5})?(/[A-Za-z0-9_~-][A-Za-z0-9._~-]*)*$`)

func artifactURL(base, kind, digest string) string {
	return base + "/" + kind + "/" + strings.Replace(digest, ":", "/", 1)
}

// urls are those of the manifest, the config and each layer.
func (p deliveryPlatform) urls(t *testing.T, base string) []string {
	t.Helper()
	out := []string{artifactURL(base, "manifests", sha256Digest([]byte(p.Manifest)))}
	for _, d := range p.parsed(t).blobs() {
		out = append(out, artifactURL(base, "blobs", d.Digest))
	}
	return out
}

func deliveryCatalog(t *testing.T, v deliveryVectors) *armoryv1.Catalog {
	t.Helper()
	var catalog armoryv1.Catalog
	if err := protojson.Unmarshal(v.Catalog, &catalog); err != nil {
		t.Fatal(err)
	}
	if len(catalog.GetApps()) != len(v.Releases) {
		t.Fatal("not one app for each release")
	}
	return &catalog
}

func TestArmoryReleaseArtifactsInCatalog(t *testing.T) {
	v := loadDeliveryVectors(t)
	keys := loadCatalogEntryVectors(t).ManifestKeys["app"]
	if slices.Contains(keys, "release_artifacts") {
		t.Fatal("release_artifacts is a manifest key")
	}
	catalog := deliveryCatalog(t, v)
	checkBinary(t, catalog)
	if out := writeCatalogJSON(t, catalog); !sameJSON(t, out, v.Catalog) {
		t.Errorf("the catalog changes:\n got %s\nwant %s", out, v.Catalog)
	}
	seen := map[string]bool{sha256Digest(nil): true} // never the digest of no bytes
	withoutIndex := false
	for i, app := range catalog.GetApps() {
		r, b := v.Releases[i], app.GetReleaseArtifacts()
		if !artifactBaseURLRE.MatchString(b.GetArtifactBaseUrl()) {
			t.Errorf("%s: base URL %q", r.ReleaseID, b.GetArtifactBaseUrl())
		}
		if want := r.binding(t, b.GetArtifactBaseUrl()); app.GetId() != r.AppID || !proto.Equal(b, want) {
			t.Errorf("%s has %v\nwant %v", app.GetId(), b, want)
		}
		if !slices.IsSortedFunc(b.GetPlatforms(), func(x, y *armoryv1.ReleaseArtifactPlatform) int { return cmp.Compare(x.GetPlatform(), y.GetPlatform()) }) {
			t.Errorf("%s: platforms aren't sorted", app.GetId())
		}
		// The digests are of different documents.
		digests := []string{app.GetEntryDigest()}
		if r.SourceIndex == nil {
			withoutIndex = true
			if b.SourceIndexDigest != nil || len(b.GetPlatforms()) != 1 {
				t.Errorf("%s: a single manifest has source index %q", app.GetId(), b.GetSourceIndexDigest())
			}
		} else {
			digests = append(digests, b.GetSourceIndexDigest())
		}
		for _, p := range b.GetPlatforms() {
			if !slices.Contains(app.GetContainer().GetPlatforms(), p.GetPlatform()) {
				t.Errorf("%s isn't for %s", app.GetId(), p.GetPlatform())
			}
			digests = append(digests, p.GetPlatformManifestDigest(), p.GetConfigDigest())
		}
		for _, d := range digests {
			if !sha256DigestRE.MatchString(d) || seen[d] {
				t.Errorf("%s: %q is no digest or there twice", app.GetId(), d)
			}
			seen[d] = true
		}
		// The binding isn't in the entry digest.
		without := proto.Clone(app).(*armoryv1.CatalogApp)
		without.ReleaseArtifacts = nil
		for _, a := range []*armoryv1.CatalogApp{app, without} {
			if got := sha256Digest([]byte(canonicalEntry(t, keys, writeCatalogJSON(t, a)))); got != app.GetEntryDigest() || got != r.EntryDigest {
				t.Errorf("%s: entry digest %s, want %s", app.GetId(), got, app.GetEntryDigest())
			}
		}
	}
	if !withoutIndex {
		t.Error("no release without a source index")
	}
}

func TestArmoryReleaseArtifactsRefusedInManifest(t *testing.T) {
	for _, x := range loadDeliveryVectors(t).Inputs {
		// The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
		var raw map[string]json.RawMessage
		if err := json.Unmarshal(x.App, &raw); err != nil {
			t.Fatal(err)
		}
		status, code := 201, ""
		if _, ok := raw["release_artifacts"]; ok {
			status, code = 422, "invalid_manifest"
		}
		if status != x.Status || code != x.Code {
			t.Errorf("%s: %d %q, want %d %q", x.ID, status, code, x.Status, x.Code)
		}
		if err := protojson.Unmarshal(x.App, &armoryv1.CatalogApp{}); err != nil {
			t.Errorf("%s: %v", x.ID, err)
		}
	}
}

func TestArmoryReleaseArtifactURLs(t *testing.T) {
	v := loadDeliveryVectors(t)
	catalog := deliveryCatalog(t, v)
	n := 0
	for i, r := range v.Releases {
		b := catalog.GetApps()[i].GetReleaseArtifacts()
		for _, p := range r.Platforms {
			if n == len(v.URLs) {
				t.Fatal("not all platforms have URLs")
			}
			x := v.URLs[n]
			n++
			if got := p.urls(t, b.GetArtifactBaseUrl()); x.ReleaseID != r.ReleaseID || x.Platform != p.Platform || !slices.Equal(got, x.URLs) {
				t.Errorf("%s %s: got %v\nwant %v", r.ReleaseID, p.Platform, got, x.URLs)
			}
		}
	}
	if n != len(v.URLs) {
		t.Error("URLs of an unknown platform")
	}
}

func TestArmoryReleaseArtifactBaseURL(t *testing.T) {
	for _, x := range loadDeliveryVectors(t).BaseURLs {
		if got := artifactBaseURLRE.MatchString(x.URL); got != x.Valid {
			t.Errorf("%s: %q is valid: %t, want %t", x.ID, x.URL, got, x.Valid)
		}
	}
}

// storage is what Armory serves for all releases.
func (v deliveryVectors) storage(t *testing.T) map[string]deliveryFile {
	t.Helper()
	out := map[string]deliveryFile{}
	for i, app := range deliveryCatalog(t, v).GetApps() {
		base := app.GetReleaseArtifacts().GetArtifactBaseUrl()
		add := func(kind, text string) {
			out[artifactURL(base, kind, sha256Digest([]byte(text)))] = deliveryFile{200, text}
		}
		for _, p := range v.Releases[i].Platforms {
			add("manifests", p.Manifest)
			add("blobs", p.Config)
		}
		for _, l := range v.Layers {
			add("blobs", l)
		}
	}
	return out
}

// installArtifacts makes the checks of ReleaseArtifactBinding. It returns every GET, what
// it pushes to the registry in order, and the result.
func installArtifacts(b *armoryv1.ReleaseArtifactBinding, platform string, registry map[string]string, get func(url string) deliveryFile) (fetched, pushed []string, result string) {
	base := b.GetArtifactBaseUrl()
	if !artifactBaseURLRE.MatchString(base) {
		return nil, nil, "invalid_base_url"
	}
	i := slices.IndexFunc(b.GetPlatforms(), func(p *armoryv1.ReleaseArtifactPlatform) bool { return p.GetPlatform() == platform })
	if i < 0 {
		return nil, nil, "no_such_platform"
	}
	pin := b.GetPlatforms()[i]
	fetch := func(kind, digest string, size int64) (string, string) {
		url := artifactURL(base, kind, digest)
		fetched = append(fetched, url)
		f := get(url)
		if f.Status != 200 {
			return "", "not_found"
		}
		if int64(len(f.Text)) != size || sha256Digest([]byte(f.Text)) != digest {
			return "", "mismatch"
		}
		return f.Text, ""
	}
	text, failed := fetch("manifests", pin.GetPlatformManifestDigest(), pin.GetManifestSizeBytes())
	if failed != "" {
		return fetched, nil, failed
	}
	var m ociManifest
	if err := json.Unmarshal([]byte(text), &m); err != nil || m.MediaType != pin.GetManifestMediaType() ||
		m.Config.Digest != pin.GetConfigDigest() || m.Config.Size != pin.GetConfigSizeBytes() {
		return fetched, nil, "mismatch"
	}
	for i, d := range m.blobs() {
		blob, cached := registry[d.Digest]
		if !cached {
			if blob, failed = fetch("blobs", d.Digest, d.Size); failed != "" {
				return fetched, nil, failed
			}
			pushed = append(pushed, d.Digest)
		}
		if i == 0 {
			var c struct{ OS, Architecture, Variant string }
			if err := json.Unmarshal([]byte(blob), &c); err != nil {
				return fetched, nil, "mismatch"
			}
			if strings.TrimSuffix(c.OS+"/"+c.Architecture+"/"+c.Variant, "/") != platform {
				return fetched, nil, "wrong_platform"
			}
		}
	}
	return fetched, append(pushed, pin.GetPlatformManifestDigest()), "installed"
}

func TestArmoryReleaseArtifactInstalls(t *testing.T) {
	v := loadDeliveryVectors(t)
	catalog, storage := deliveryCatalog(t, v), v.storage(t)
	for _, x := range v.Installs {
		t.Run(x.ID, func(t *testing.T) {
			i := slices.IndexFunc(v.Releases, func(r deliveryRelease) bool { return r.ReleaseID == x.ReleaseID })
			if i < 0 {
				t.Fatal("no release")
			}
			b := catalog.GetApps()[i].GetReleaseArtifacts()
			if x.Binding != nil {
				b = &armoryv1.ReleaseArtifactBinding{}
				if err := protojson.Unmarshal(x.Binding, b); err != nil {
					t.Fatal(err)
				}
			}
			registry := map[string]string{}
			for _, d := range x.Cached {
				for url, f := range storage {
					if strings.HasSuffix(url, artifactURL("", "blobs", d)) {
						registry[d] = f.Text
					}
				}
			}
			if len(registry) != len(x.Cached) {
				t.Fatal("an unknown cached blob")
			}
			fetched, pushed, result := installArtifacts(b, x.Platform, registry, func(url string) deliveryFile {
				if f, ok := x.Changed[url]; ok {
					return f
				}
				return storage[url]
			})
			if result != x.Result || !slices.Equal(fetched, x.Fetched) {
				t.Errorf("got %s after %v\nwant %s after %v", result, fetched, x.Result, x.Fetched)
			}
			for url := range x.Changed {
				if !slices.Contains(fetched, url) {
					t.Errorf("never fetched %s", url)
				}
			}
			if result != "installed" {
				if len(pushed) != 0 {
					t.Errorf("pushed %v", pushed)
				}
				return
			}
			// Everything that it fetched, and the manifest last.
			if len(pushed) != len(fetched) || artifactURL(b.GetArtifactBaseUrl(), "manifests", pushed[len(pushed)-1]) != fetched[0] {
				t.Errorf("pushed %v", pushed)
			}
		})
	}
}

// A delisting deletes the manifests of the release, but nothing that another published
// release has.
func TestArmoryReleaseArtifactDelistings(t *testing.T) {
	v := loadDeliveryVectors(t)
	base := deliveryCatalog(t, v).GetApps()[0].GetReleaseArtifacts().GetArtifactBaseUrl()
	for _, x := range v.Delistings {
		if _, ok := x.Published[x.Delisted]; !ok {
			t.Fatalf("%s: %s isn't published", x.ID, x.Delisted)
		}
		kept := map[string]bool{}
		for id, image := range x.Published {
			if id == x.Delisted {
				continue
			}
			for _, p := range v.release(t, image).Platforms {
				for _, url := range p.urls(t, base) {
					kept[url] = true
				}
			}
		}
		deleted := []string{}
		for _, p := range v.release(t, x.Published[x.Delisted]).Platforms {
			if url := p.urls(t, base)[0]; !kept[url] {
				deleted = append(deleted, url)
			}
		}
		if !slices.Equal(deleted, x.DeletedManifests) {
			t.Errorf("%s: deletes %v, want %v", x.ID, deleted, x.DeletedManifests)
		}
		blobs := []string{}
		for url := range kept {
			if strings.HasPrefix(url, base+"/blobs/") {
				blobs = append(blobs, url)
			}
		}
		slices.Sort(blobs)
		if !slices.Equal(blobs, x.KeptBlobs) {
			t.Errorf("%s: keeps %v, want %v", x.ID, blobs, x.KeptBlobs)
		}
	}
}
