package wire_test

import (
	"cmp"
	"encoding/json"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/descriptorpb"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
)

type deliveryPlatform struct {
	Platform, Manifest, Config string
}

type deliveryRelease struct {
	ReleaseID   string `json:"release_id"`
	AppID       string `json:"app_id"`
	EntryDigest string `json:"entry_digest"`
	SourceIndex string `json:"source_index"` // empty if the source image has none
	DelistedAt  string `json:"delisted_at"`
	Platforms   []deliveryPlatform
}

type deliveryCall struct {
	ID, At    string
	ReleaseID string `json:"release_id"`
	Query     string
	Request   json.RawMessage
	Status    int
	Body      json.RawMessage
}

type deliveryVectors struct {
	MaxTTLSeconds int `json:"max_ttl_seconds"`
	Releases      []deliveryRelease
	Catalog       json.RawMessage
	Inputs        []struct {
		ID     string
		App    json.RawMessage
		Status int
		Code   string
	}
	Calls []deliveryCall
	Links []struct {
		ID, Call, At string
		Works        bool
	}
	Answers []struct {
		ID, At  string
		Pinned  string `json:"pinned_release_id"`
		Follow  bool
		Refresh string
		Body    json.RawMessage
	}
	Texts []struct {
		ID, Text string
		HasLink  bool `json:"has_link"`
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
	if v.MaxTTLSeconds != 300 || len(v.Releases) == 0 || len(v.Inputs) == 0 || len(v.Calls) == 0 ||
		len(v.Links) == 0 || len(v.Answers) == 0 || len(v.Texts) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func deliveryTime(t *testing.T, s string) time.Time {
	t.Helper()
	at, err := time.Parse("2006-01-02T15:04:05Z", s)
	if err != nil {
		t.Fatal(err)
	}
	return at
}

type ociDescriptor struct {
	MediaType, Digest string
	Size              int64
}

// objects is the full set of a platform, in the order of a response, without links.
func (p deliveryPlatform) objects(t *testing.T) []*armoryv1.SignedArtifactObject {
	t.Helper()
	var m struct {
		MediaType string
		Config    ociDescriptor
		Layers    []ociDescriptor
	}
	if err := json.Unmarshal([]byte(p.Manifest), &m); err != nil {
		t.Fatal(err)
	}
	if m.Config.Digest != sha256Digest([]byte(p.Config)) || m.Config.Size != int64(len(p.Config)) {
		t.Fatalf("%s: the manifest names another config", p.Platform)
	}
	var out []*armoryv1.SignedArtifactObject
	add := func(d ociDescriptor, role armoryv1.ArtifactObjectRole) {
		if !slices.ContainsFunc(out, func(o *armoryv1.SignedArtifactObject) bool { return o.Digest == d.Digest }) {
			out = append(out, &armoryv1.SignedArtifactObject{Digest: d.Digest, Role: role, MediaType: d.MediaType, SizeBytes: d.Size})
		}
	}
	add(ociDescriptor{m.MediaType, sha256Digest([]byte(p.Manifest)), int64(len(p.Manifest))}, armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_MANIFEST)
	add(m.Config, armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_CONFIG)
	for _, l := range m.Layers {
		add(l, armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_LAYER)
	}
	return out
}

// sourceIndexDigest is empty without a source index, never the digest of no bytes.
func (r deliveryRelease) sourceIndexDigest() string {
	if r.SourceIndex == "" {
		return ""
	}
	return sha256Digest([]byte(r.SourceIndex))
}

// binding is what the public catalog has about a release.
func (r deliveryRelease) binding(t *testing.T) *armoryv1.ReleaseArtifactBinding {
	t.Helper()
	b := &armoryv1.ReleaseArtifactBinding{ReleaseId: r.ReleaseID, SourceIndexDigest: r.sourceIndexDigest()}
	for _, p := range r.Platforms {
		objects := p.objects(t)
		x := &armoryv1.ReleaseArtifactPlatform{
			Platform:               p.Platform,
			PlatformManifestDigest: objects[0].Digest, ManifestMediaType: objects[0].MediaType, ManifestSizeBytes: objects[0].SizeBytes,
			ConfigDigest: objects[1].Digest, ConfigSizeBytes: objects[1].SizeBytes,
		}
		for _, o := range objects {
			x.TotalSizeBytes += o.SizeBytes
		}
		b.Platforms = append(b.Platforms, x)
	}
	return b
}

var ociPlatformRE = regexp.MustCompile(`^[a-z0-9]+/[a-z0-9_]+(/[a-z0-9.]+)?$`)

// deliver makes the checks of delivery.proto in their order. The response has no links
// and no time yet.
func deliver(t *testing.T, releases []deliveryRelease, c deliveryCall) (int, string, *armoryv1.CreateDeliveryLinksResponse) {
	t.Helper()
	var req armoryv1.CreateDeliveryLinksRequest
	err := protojson.Unmarshal(c.Request, &req) // refuses unknown keys
	// The key is what counts, so look at the JSON: ProtoJSON reads "" and null as absent.
	var raw map[string]json.RawMessage
	if err := json.Unmarshal(c.Request, &raw); err != nil {
		t.Fatal(err)
	}
	_, named := raw["release_id"]
	missing := req.GetMissingDigests()
	if err != nil || c.Query != "" || named && req.GetReleaseId() != c.ReleaseID ||
		!sha256DigestRE.MatchString(req.GetEntryDigest()) || !ociPlatformRE.MatchString(req.GetPlatform()) ||
		slices.ContainsFunc(missing, func(d string) bool { return !sha256DigestRE.MatchString(d) }) ||
		len(slices.Compact(slices.Sorted(slices.Values(missing)))) != len(missing) {
		return 422, "invalid_request", nil
	}
	i := slices.IndexFunc(releases, func(r deliveryRelease) bool { return r.ReleaseID == c.ReleaseID })
	if i < 0 {
		return 404, "not_found", nil
	}
	r := releases[i]
	if r.DelistedAt != "" && !deliveryTime(t, c.At).Before(deliveryTime(t, r.DelistedAt)) {
		return 409, "release_unavailable", nil
	}
	if req.GetEntryDigest() != r.EntryDigest {
		return 409, "entry_digest_mismatch", nil
	}
	i = slices.IndexFunc(r.Platforms, func(p deliveryPlatform) bool { return p.Platform == req.GetPlatform() })
	if i < 0 {
		return 422, "platform_not_in_release", nil
	}
	objects := r.Platforms[i].objects(t)
	manifest := objects[0].Digest
	if len(missing) > 0 {
		objects = slices.DeleteFunc(objects, func(o *armoryv1.SignedArtifactObject) bool { return !slices.Contains(missing, o.Digest) })
		if len(objects) != len(missing) {
			return 422, "digest_not_in_release", nil
		}
	}
	resp := &armoryv1.CreateDeliveryLinksResponse{
		ReleaseId: r.ReleaseID, EntryDigest: r.EntryDigest, Platform: req.GetPlatform(), PlatformManifestDigest: manifest,
		Objects: objects,
	}
	if d := r.sourceIndexDigest(); d != "" {
		resp.SourceIndexDigest = proto.String(d)
	}
	return 200, "", resp
}

// hasLink finds a presigned link, or the part of one that is the secret.
func hasLink(text string) bool { return strings.Contains(strings.ToLower(text), "x-amz-") }

func deliveryResponse(t *testing.T, raw []byte) *armoryv1.CreateDeliveryLinksResponse {
	t.Helper()
	var m armoryv1.CreateDeliveryLinksResponse
	if err := protojson.Unmarshal(raw, &m); err != nil {
		t.Fatal(err)
	}
	checkBinary(t, &m)
	return &m
}

func TestArmoryReleaseDeliveryCalls(t *testing.T) {
	v := loadDeliveryVectors(t)
	for _, c := range v.Calls {
		t.Run(c.ID, func(t *testing.T) {
			status, code, want := deliver(t, v.Releases, c)
			if status != c.Status {
				t.Fatalf("status %d %s, want %d", status, code, c.Status)
			}
			if status != 200 {
				var p commonv1.Problem
				if err := protojson.Unmarshal(c.Body, &p); err != nil { // so no links either
					t.Fatal(err)
				}
				if p.GetCode() != code || int(p.GetStatus()) != status {
					t.Errorf("code %s, want %s", code, p.GetCode())
				}
				if hasLink(string(c.Body)) || strings.Contains(string(c.Body), "://") {
					t.Error("the error has a URL")
				}
				return
			}
			got := deliveryResponse(t, c.Body)
			if ttl := deliveryTime(t, got.GetExpiresAt()).Sub(deliveryTime(t, c.At)); ttl <= 0 || ttl > time.Duration(v.MaxTTLSeconds)*time.Second {
				t.Errorf("links for %s", ttl)
			}
			if len(got.GetObjects()) == 0 {
				t.Error("no objects")
			}
			for _, o := range got.GetObjects() {
				if !strings.HasPrefix(o.GetUrl(), "https://") || !hasLink(o.GetUrl()) {
					t.Errorf("%s has no link", o.GetDigest())
				}
				o.Url = ""
			}
			got.ExpiresAt = ""
			if !proto.Equal(got, want) {
				t.Errorf("got %v\nwant %v", got, want)
			}
		})
	}
}

// Delisting takes back no link: only expires_at counts.
func TestArmoryReleaseDeliveryIssuedLinks(t *testing.T) {
	v := loadDeliveryVectors(t)
	afterDelisting := false
	for _, l := range v.Links {
		i := slices.IndexFunc(v.Calls, func(c deliveryCall) bool { return c.ID == l.Call })
		if i < 0 || v.Calls[i].Status != 200 {
			t.Fatalf("%s: no answer %s", l.ID, l.Call)
		}
		c, at := v.Calls[i], deliveryTime(t, l.At)
		if works := at.Before(deliveryTime(t, deliveryResponse(t, c.Body).GetExpiresAt())); works != l.Works {
			t.Errorf("%s: works %t, want %t", l.ID, works, l.Works)
		}
		c.At = l.At
		if status, _, _ := deliver(t, v.Releases, c); status == 409 && l.Works {
			afterDelisting = true
		}
	}
	if !afterDelisting {
		t.Error("no link that works after the delisting")
	}
}

func TestArmoryReleaseArtifactsInCatalog(t *testing.T) {
	v := loadDeliveryVectors(t)
	keys := loadCatalogEntryVectors(t).ManifestKeys["app"]
	if slices.Contains(keys, "release_artifacts") {
		t.Fatal("release_artifacts is a manifest key")
	}
	var catalog armoryv1.Catalog
	if err := protojson.Unmarshal(v.Catalog, &catalog); err != nil {
		t.Fatal(err)
	}
	checkBinary(t, &catalog)
	if out := writeCatalogJSON(t, &catalog); !sameJSON(t, out, v.Catalog) {
		t.Errorf("the catalog changes:\n got %s\nwant %s", out, v.Catalog)
	}
	if hasLink(string(v.Catalog)) {
		t.Error("the catalog has a link")
	}
	if len(catalog.GetApps()) != len(v.Releases) {
		t.Fatal("not one app for each release")
	}
	seen := map[string]bool{}
	withoutIndex := false
	for i, app := range catalog.GetApps() {
		r, b := v.Releases[i], app.GetReleaseArtifacts()
		if app.GetId() != r.AppID || !proto.Equal(b, r.binding(t)) {
			t.Errorf("%s has %v\nwant %v", app.GetId(), b, r.binding(t))
		}
		if !slices.IsSortedFunc(b.GetPlatforms(), func(x, y *armoryv1.ReleaseArtifactPlatform) int { return cmp.Compare(x.GetPlatform(), y.GetPlatform()) }) {
			t.Errorf("%s: platforms aren't sorted", app.GetId())
		}
		// The digests are of different documents.
		digests := []string{app.GetEntryDigest()}
		if r.SourceIndex == "" {
			withoutIndex = true
			if b.GetSourceIndexDigest() != "" || len(b.GetPlatforms()) != 1 {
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

// Nothing in the binding can hold a link or a storage key, and generic code knows that
// the link in a response is a secret.
func TestArmoryReleaseDeliveryFields(t *testing.T) {
	names := func(m proto.Message) (out []string) {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			out = append(out, string(fields.Get(i).Name()))
		}
		return out
	}
	for _, x := range []struct {
		msg  proto.Message
		want []string
	}{
		{&armoryv1.ReleaseArtifactBinding{}, []string{"release_id", "source_index_digest", "platforms"}},
		{&armoryv1.ReleaseArtifactPlatform{}, []string{"platform", "platform_manifest_digest", "manifest_media_type", "manifest_size_bytes", "config_digest", "config_size_bytes", "total_size_bytes"}},
		{&armoryv1.CreateDeliveryLinksRequest{}, []string{"release_id", "entry_digest", "platform", "missing_digests"}},
	} {
		if got := names(x.msg); !slices.Equal(got, x.want) {
			t.Errorf("%T has %v, want %v", x.msg, got, x.want)
		}
	}
	url := (&armoryv1.SignedArtifactObject{}).ProtoReflect().Descriptor().Fields().ByName(protoreflect.Name("url"))
	if !url.Options().(*descriptorpb.FieldOptions).GetDebugRedact() {
		t.Error("url isn't redacted")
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

// What the installer checks before it follows a link.
func TestArmoryReleaseDeliveryAnswers(t *testing.T) {
	v := loadDeliveryVectors(t)
	for _, x := range v.Answers {
		i := slices.IndexFunc(v.Releases, func(r deliveryRelease) bool { return r.ReleaseID == x.Pinned })
		if i < 0 {
			t.Fatalf("%s: no release %s", x.ID, x.Pinned)
		}
		r := v.Releases[i]
		binding := r.binding(t)
		pin := binding.GetPlatforms()[0]
		m := deliveryResponse(t, x.Body)
		ttl := deliveryTime(t, m.GetExpiresAt()).Sub(deliveryTime(t, x.At))
		follow := m.GetReleaseId() == binding.GetReleaseId() && m.GetEntryDigest() == r.EntryDigest && m.GetPlatform() == pin.GetPlatform() &&
			m.GetPlatformManifestDigest() == pin.GetPlatformManifestDigest() &&
			ttl > 0 && ttl <= time.Duration(v.MaxTTLSeconds)*time.Second && len(m.GetObjects()) > 0
		for _, o := range m.GetObjects() {
			switch o.GetRole() {
			case armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_MANIFEST:
				follow = follow && o.GetDigest() == pin.GetPlatformManifestDigest()
			case armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_CONFIG:
				follow = follow && o.GetDigest() == pin.GetConfigDigest()
			case armoryv1.ArtifactObjectRole_ARTIFACT_OBJECT_ROLE_LAYER:
			default:
				follow = false
			}
			follow = follow && strings.HasPrefix(o.GetUrl(), "https://")
		}
		if follow != x.Follow {
			t.Errorf("%s: follow %t, want %t", x.ID, follow, x.Follow)
		}
		if (ttl <= 0) != (x.Refresh != "") {
			t.Errorf("%s: links for %s and refresh %q", x.ID, ttl, x.Refresh)
		}
		if x.Refresh == "" {
			continue
		}
		// The next call is for the same pin, with only the objects that are still missing.
		i = slices.IndexFunc(v.Calls, func(c deliveryCall) bool { return c.ID == x.Refresh })
		if i < 0 || v.Calls[i].Status != 200 || v.Calls[i].At != x.At || v.Calls[i].ReleaseID != x.Pinned {
			t.Fatalf("%s: no refresh %s", x.ID, x.Refresh)
		}
		var req armoryv1.CreateDeliveryLinksRequest
		if err := protojson.Unmarshal(v.Calls[i].Request, &req); err != nil {
			t.Fatal(err)
		}
		if req.GetEntryDigest() != r.EntryDigest || req.GetPlatform() != pin.GetPlatform() {
			t.Errorf("%s: the refresh is for another pin", x.ID)
		}
		if n := len(req.GetMissingDigests()); n == 0 || n >= len(m.GetObjects()) {
			t.Errorf("%s: the refresh asks for %d of %d objects", x.ID, n, len(m.GetObjects()))
		}
		var got []string
		for _, o := range deliveryResponse(t, v.Calls[i].Body).GetObjects() {
			got = append(got, o.GetDigest())
		}
		if !slices.Equal(slices.Sorted(slices.Values(got)), slices.Sorted(slices.Values(req.GetMissingDigests()))) {
			t.Errorf("%s: the refresh has %v", x.ID, got)
		}
	}
}

func TestArmoryReleaseDeliveryNoLinkInTexts(t *testing.T) {
	for _, x := range loadDeliveryVectors(t).Texts {
		if hasLink(x.Text) != x.HasLink {
			t.Errorf("%s: link %t, want %t", x.ID, !x.HasLink, x.HasLink)
		}
	}
}
