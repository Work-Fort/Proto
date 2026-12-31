package wire_test

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	starportv1 "github.com/Work-Fort/Proto/gen/go/workfort/starport/v1"
	"github.com/Work-Fort/Proto/wire"
)

// importAuthority is what counts for a request: the permissions of the caller in the
// project, the catalogs that Pylon lists for the Fort, by CatalogSource.id, and the
// repositories in Factory that may be written to.
type importAuthority struct {
	Grants               []string `json:"grants"`
	ApprovedCatalogs     []string `json:"approved_catalogs"`
	WritableRepositories []string `json:"writable_repositories"`
	Unavailable          bool     `json:"unavailable"`
}

type importTransfer struct {
	ID      string           `json:"id"`
	Base    string           `json:"base"`
	Changes []starportChange `json:"changes"`
	Catalog struct {
		Source           json.RawMessage   `json:"source"`
		ReleaseArtifacts json.RawMessage   `json:"release_artifacts"`
		EntryDigest      string            `json:"entry_digest"`
		Objects          map[string]string `json:"objects"`
	} `json:"catalog"`
	Factory map[string]string `json:"factory"`
	Calls   []string          `json:"calls"`
	State   string            `json:"state"`
	Error   json.RawMessage   `json:"error"`
}

type importCall struct {
	Changes         []starportChange `json:"changes"`
	Authority       json.RawMessage  `json:"authority"`
	CatalogURL      string           `json:"catalog_url"`
	ArtifactBaseURL string           `json:"artifact_base_url"`
	importAnswer
}

type importAnswer struct {
	Status      int    `json:"status"`
	OperationID string `json:"operation_id"`
	Error       string `json:"error"`
	Field       string `json:"field"`
	Transfers   int    `json:"transfers"`
}

type importVectors struct {
	Authority json.RawMessage `json:"authority"`
	Requests  []struct {
		starportRequest
		Transfers []json.RawMessage `json:"transfers"`
	} `json:"requests"`
	Refusals []struct {
		ID        string           `json:"id"`
		Base      string           `json:"base"`
		Changes   []starportChange `json:"changes"`
		Authority json.RawMessage  `json:"authority"`
		Status    int              `json:"status"`
		Error     string           `json:"error"`
		Field     string           `json:"field"`
	} `json:"refusals"`
	Replays []struct {
		ID    string       `json:"id"`
		Base  string       `json:"base"`
		Calls []importCall `json:"calls"`
	} `json:"replays"`
	RefusedBodies []starportRefusal `json:"refused_bodies"`
	Transfers     []importTransfer  `json:"transfers"`
}

func loadImportVectors(t *testing.T) importVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/starport_catalog_import_intent_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v importVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Requests) == 0 || len(v.Refusals) == 0 || len(v.Replays) == 0 || len(v.RefusedBodies) == 0 || len(v.Transfers) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

// authority is the common authority with the members of override in its place.
func (v importVectors) authority(t *testing.T, override json.RawMessage) importAuthority {
	t.Helper()
	var a importAuthority
	for _, raw := range []json.RawMessage{v.Authority, override} {
		if raw == nil {
			continue
		}
		if err := json.Unmarshal(raw, &a); err != nil {
			t.Fatal(err)
		}
	}
	return a
}

// patched is the request base after the changes.
func (v importVectors) patched(t *testing.T, base string, changes ...starportChange) (string, []byte) {
	t.Helper()
	requests := starportVectors{}
	for _, r := range v.Requests {
		requests.Requests = append(requests.Requests, r.starportRequest)
	}
	return starportPatched(t, requests, base, changes...)
}

type importRequest interface {
	proto.Message
	GetRelease() *starportv1.ReleaseSpec
	GetArtifactImports() []*starportv1.CatalogArtifactImportIntent
}

var importPlatform = regexp.MustCompile(`^[a-z0-9]+/[a-z0-9_]+(/[a-z0-9.]+)?$`)

// importDenied says whether all of the request is allowed. The approval of a catalog
// replaces no permission, and no permission replaces the approval.
func importDenied(m importRequest, a importAuthority) starportCheck {
	denied := starportv1.StarportErrorCode_STARPORT_ERROR_CODE_PERMISSION_DENIED
	if a.Unavailable {
		return starportCheck{code: starportv1.StarportErrorCode_STARPORT_ERROR_CODE_UNAVAILABLE}
	}
	if !slices.Contains(a.Grants, "starport:write") {
		return starportCheck{code: denied}
	}
	for i, in := range m.GetArtifactImports() {
		// An empty ID names nothing to authorize; it is refused below.
		if id := in.CatalogId; id != "" && !strings.Contains(id, "://") && !slices.Contains(a.ApprovedCatalogs, id) {
			return starportCheck{denied, fmt.Sprintf("artifact_imports[%d].catalog_id", i)}
		}
		if id := in.TargetImageRepoId; id != "" && !slices.Contains(a.WritableRepositories, id) {
			return starportCheck{denied, fmt.Sprintf("artifact_imports[%d].target_image_repo_id", i)}
		}
	}
	return starportCheck{}
}

// importRefused applies "Imports" of starport.proto in the order of checks: who
// may do what, before anything about the values.
func importRefused(t *testing.T, m importRequest, a importAuthority) starportCheck {
	t.Helper()
	if c := importDenied(m, a); c.code != 0 {
		return c
	}
	imports, source := m.GetArtifactImports(), m.GetRelease().GetCatalogSource()
	c := starportRefused(t, m)
	id := func(s string) bool { return s != "" && !strings.Contains(s, "://") }
	for i, in := range imports {
		f := fmt.Sprintf("artifact_imports[%d]", i)
		c.need(id(in.CatalogId), f+".catalog_id")
		c.need(id(in.EntryId), f+".entry_id")
		c.need(id(in.ReleaseId), f+".release_id")
		c.need(starportDigest.MatchString(in.EntryDigest), f+".entry_digest")
		c.need(importPlatform.MatchString(in.Platform), f+".platform")
		c.need(starportDigest.MatchString(in.PlatformManifestDigest), f+".platform_manifest_digest")
		c.need(id(in.TargetImageRepoId), f+".target_image_repo_id")
		c.need(in.SourceIndexDigest == "" || starportDigest.MatchString(in.SourceIndexDigest) && in.SourceIndexDigest != in.PlatformManifestDigest,
			f+".source_index_digest")
		c.need(slices.ContainsFunc(m.GetRelease().GetComponents(), func(s *starportv1.ComponentSpec) bool {
			return s.GetImage().GetFactoryRepositoryId() == in.TargetImageRepoId && s.GetImage().GetDigest() == in.PlatformManifestDigest
		}), f)
		c.need(!slices.ContainsFunc(imports[:i], func(other *starportv1.CatalogArtifactImportIntent) bool {
			return other.TargetImageRepoId == in.TargetImageRepoId && other.PlatformManifestDigest == in.PlatformManifestDigest
		}), f)
		if source != nil {
			c.need(in.CatalogId == source.CatalogId, f+".catalog_id")
			c.need(in.EntryId == source.EntryId, f+".entry_id")
			c.need(in.EntryDigest == source.EntryDigest, f+".entry_digest")
		}
	}
	return c
}

func TestStarportImportRequests(t *testing.T) {
	vectors := loadImportVectors(t)
	kinds := map[string]bool{}
	for _, v := range vectors.Requests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body).(importRequest)
			checkBinary(t, m)
			if c := importRefused(t, m, vectors.authority(t, nil)); c.code != 0 || v.Status != 202 {
				t.Fatalf("status %d, refused with %s for %s", v.Status, c.code, c.field)
			}
			// What is transferred follows from artifact_imports alone.
			if len(m.GetArtifactImports()) != len(v.Transfers) {
				t.Fatalf("%d imports, want %d", len(m.GetArtifactImports()), len(v.Transfers))
			}
			for i, raw := range v.Transfers {
				want := decodeStrict(t, "workfort.starport.v1.CatalogArtifactImportIntent", raw)
				got := proto.Clone(m.GetArtifactImports()[i]).(*starportv1.CatalogArtifactImportIntent)
				got.SourceIndexDigest = ""
				if !proto.Equal(got, want) {
					t.Errorf("transfer %d\n got %v\nwant %v", i, got, want)
				}
			}
			kinds[fmt.Sprintf("%T source=%v import=%v", m, m.GetRelease().CatalogSource != nil, len(v.Transfers) > 0)] = true
		})
	}
	for _, typ := range []string{"*starportv1.CreateInstallationRequest", "*starportv1.RolloutRequest"} {
		for _, imports := range []bool{false, true} {
			if k := fmt.Sprintf("%s source=true import=%v", typ, imports); !kinds[k] {
				t.Errorf("no request with %s", k)
			}
		}
	}
}

func TestStarportImportRefusals(t *testing.T) {
	vectors := loadImportVectors(t)
	for _, v := range vectors.Refusals {
		t.Run(v.ID, func(t *testing.T) {
			typ, raw := vectors.patched(t, v.Base, v.Changes...)
			m := decodeStrict(t, typ, raw).(importRequest)
			c := importRefused(t, m, vectors.authority(t, v.Authority))
			if c.code.String() != v.Error || starportStatus[c.code] != v.Status || c.field != v.Field {
				t.Errorf("%s (%d) for %q, want %s (%d) for %q", c.code, starportStatus[c.code], c.field, v.Error, v.Status, v.Field)
			}
		})
	}
}

// TestStarportImportReplays checks that the fingerprint of a request covers its
// imports but not where the catalog and its objects are, and that only a new request
// starts a transfer.
func TestStarportImportReplays(t *testing.T) {
	vectors := loadImportVectors(t)
	for _, v := range vectors.Replays {
		t.Run(v.ID, func(t *testing.T) {
			// All calls have the same key, so there is at most one operation.
			var stored, operation string
			call := func(c importCall) importAnswer {
				typ, raw := vectors.patched(t, v.Base, c.Changes...)
				m := decodeStrict(t, typ, raw).(importRequest)
				refuse := func(c starportCheck) importAnswer {
					return importAnswer{Status: starportStatus[c.code], Error: c.code.String(), Field: c.field}
				}
				a := vectors.authority(t, c.Authority)
				if d := importDenied(m, a); d.code != 0 {
					return refuse(d)
				}
				canonical, err := proto.MarshalOptions{Deterministic: true}.Marshal(m)
				if err != nil {
					t.Fatal(err)
				}
				for _, address := range []string{c.CatalogURL, c.ArtifactBaseURL} {
					if address != "" && strings.Contains(string(canonical), address) {
						t.Errorf("the fingerprint covers %s", address)
					}
				}
				fingerprint := fmt.Sprintf("%x", sha256.Sum256(canonical))
				if operation != "" {
					if fingerprint != stored {
						return refuse(starportCheck{code: starportv1.StarportErrorCode_STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT})
					}
					return importAnswer{Status: 202, OperationID: operation}
				}
				if r := importRefused(t, m, a); r.code != 0 {
					return refuse(r)
				}
				stored, operation = fingerprint, "spo_1"
				return importAnswer{Status: 202, OperationID: operation, Transfers: len(m.GetArtifactImports())}
			}
			for i, c := range v.Calls {
				if got := call(c); got != c.importAnswer {
					t.Errorf("call %d\n got %+v\nwant %+v", i, got, c.importAnswer)
				}
			}
		})
	}
}

// TestStarportImportRefusedBodies checks that no address can be sent in: only the
// lenient reader, which a server must not use, takes such a body.
func TestStarportImportRefusedBodies(t *testing.T) {
	vectors := loadImportVectors(t)
	for _, v := range vectors.RefusedBodies {
		t.Run(v.ID, func(t *testing.T) {
			typ, raw := vectors.patched(t, v.Base, v.starportChange)
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
			if err != nil {
				t.Fatal(err)
			}
			if protojson.Unmarshal(raw, mt.New().Interface()) == nil {
				t.Errorf("accepted: %s", raw)
			}
			if err := wire.Unmarshal(raw, mt.New().Interface()); err != nil {
				t.Errorf("the lenient reader fails too, so this shows nothing: %v", err)
			}
		})
	}
}

// TestStarportImportFields checks that nothing on the wire has room for an address
// and that no answer repeats an import.
func TestStarportImportFields(t *testing.T) {
	intent := (&starportv1.CatalogArtifactImportIntent{}).ProtoReflect().Descriptor()
	for i := range intent.Fields().Len() {
		name := string(intent.Fields().Get(i).Name())
		if strings.Contains(name, "url") || strings.Contains(name, "link") || strings.Contains(name, "signature") {
			t.Errorf("%s has %s", intent.Name(), name)
		}
	}
	var users []string
	messages := starportv1.File_workfort_starport_v1_starport_proto.Messages()
	for i := range messages.Len() {
		fields := messages.Get(i).Fields()
		for j := range fields.Len() {
			if fields.Get(j).Message() == intent {
				users = append(users, fmt.Sprintf("%s.%s=%d", messages.Get(i).Name(), fields.Get(j).Name(), fields.Get(j).Number()))
			}
		}
	}
	if want := []string{"CreateInstallationRequest.artifact_imports=5", "RolloutRequest.artifact_imports=4"}; !slices.Equal(users, want) {
		t.Errorf("used by %v, want %v", users, want)
	}
}

type importDescriptor struct {
	Digest string `json:"digest"`
	Size   int    `json:"size"`
}

// importRun is a small model of how Starport imports one image from the catalog at
// source, whose release has the binding. It gives the calls and the field that doesn't
// fit, empty if the image was pinned.
func importRun(in *starportv1.CatalogArtifactImportIntent, source *pylonv1.CatalogSource, binding *armoryv1.ReleaseArtifactBinding, v importTransfer) (calls []string, field string) {
	content := map[string]string{}
	// fetch says whether it got all objects; it stops at the first 404.
	fetch := func(kind string, digests ...string) bool {
		for _, d := range digests {
			object, ok := v.Factory[d]
			if !ok {
				calls = append(calls, "GET "+artifactURL(binding.GetArtifactBaseUrl(), kind, d))
				if object, ok = v.Catalog.Objects[d]; !ok {
					return false
				}
			}
			content[d] = object
		}
		return true
	}
	fits := func(digest string) bool {
		return fmt.Sprintf("sha256:%x", sha256.Sum256([]byte(content[digest]))) == digest
	}
	calls = append(calls, "GET "+source.GetUrl())
	if v.Catalog.EntryDigest != in.EntryDigest {
		return calls, "entry_digest"
	}
	digest := in.PlatformManifestDigest
	if !artifactBaseURLRE.MatchString(binding.GetArtifactBaseUrl()) || !fetch("manifests", digest) {
		return calls, "platform_manifest_digest"
	}
	var manifest struct {
		MediaType string             `json:"mediaType"`
		Config    importDescriptor   `json:"config"`
		Layers    []importDescriptor `json:"layers"`
	}
	if !fits(digest) || json.Unmarshal([]byte(content[digest]), &manifest) != nil ||
		manifest.MediaType != "application/vnd.oci.image.manifest.v1+json" {
		return calls, "platform_manifest_digest"
	}
	blobs := append([]importDescriptor{manifest.Config}, manifest.Layers...)
	var digests []string
	for _, b := range blobs {
		digests = append(digests, b.Digest)
	}
	if !fetch("blobs", digests...) {
		return calls, "platform_manifest_digest"
	}
	for _, b := range blobs {
		if !fits(b.Digest) || len(content[b.Digest]) != b.Size {
			return calls, "platform_manifest_digest"
		}
	}
	var config struct{ OS, Architecture, Variant string }
	if json.Unmarshal([]byte(content[manifest.Config.Digest]), &config) != nil {
		return calls, "platform_manifest_digest"
	}
	platform := config.OS + "/" + config.Architecture
	if in.Platform != platform && in.Platform != platform+"/"+config.Variant {
		return calls, "platform"
	}
	for _, d := range digests {
		if _, ok := v.Factory[d]; !ok {
			calls = append(calls, "upload blob "+in.TargetImageRepoId+" "+d)
		}
	}
	if _, ok := v.Factory[digest]; !ok {
		calls = append(calls, "upload manifest "+in.TargetImageRepoId+" "+digest)
	}
	return append(calls, "pin "+in.TargetImageRepoId+" "+digest), ""
}

func TestStarportImportTransfers(t *testing.T) {
	vectors := loadImportVectors(t)
	for _, v := range vectors.Transfers {
		t.Run(v.ID, func(t *testing.T) {
			typ, raw := vectors.patched(t, v.Base, v.Changes...)
			m := decodeStrict(t, typ, raw).(importRequest)
			if c := importRefused(t, m, vectors.authority(t, nil)); c.code != 0 {
				t.Fatalf("refused with %s for %s before the transfer", c.code, c.field)
			}
			in := m.GetArtifactImports()[0]
			source := decodeStrict(t, "workfort.pylon.v1.CatalogSource", v.Catalog.Source).(*pylonv1.CatalogSource)
			binding := decodeStrict(t, "workfort.armory.v1.ReleaseArtifactBinding", v.Catalog.ReleaseArtifacts).(*armoryv1.ReleaseArtifactBinding)
			if source.Id != in.CatalogId || binding.ReleaseId != in.ReleaseId {
				t.Fatalf("%s has %s, want %s with %s", source.Id, binding.ReleaseId, in.CatalogId, in.ReleaseId)
			}
			calls, field := importRun(in, source, binding, v)
			if !slices.Equal(calls, v.Calls) {
				t.Errorf("calls\n got %s\nwant %s", strings.Join(calls, "\n     "), strings.Join(v.Calls, "\n     "))
			}
			if field == "" {
				if v.State != "OPERATION_STATE_RUNNING" || v.Error != nil {
					t.Errorf("imported, want %s with %s", v.State, v.Error)
				}
				return
			}
			e := decodeStrict(t, "workfort.starport.v1.StarportError", v.Error).(*starportv1.StarportError)
			if v.State != "OPERATION_STATE_FAILED" || e.Code != starportv1.StarportErrorCode_STARPORT_ERROR_CODE_INVALID_ARGUMENT ||
				e.Field != "artifact_imports[0]."+field {
				t.Errorf("%s with %v, want FAILED for %s", v.State, e, field)
			}
			for _, c := range v.Calls {
				if strings.HasPrefix(c, "upload") || strings.HasPrefix(c, "pin") {
					t.Errorf("%s although a check failed", c)
				}
			}
		})
	}
}
