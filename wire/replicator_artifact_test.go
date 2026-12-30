package wire_test

import (
	"encoding/json"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/reflect/protoreflect"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type artifactBody struct {
	ID        string          `json:"id"`
	Body      json.RawMessage `json:"body"`
	BinaryHex string          `json:"binary_hex"`
}

type artifactPart struct {
	Name     string `json:"name"`
	Value    string `json:"value"`
	Filename string `json:"filename"`
	Size     int64  `json:"size"`
}

// signedDownload is what the signature of a link covers besides its expiry.
type signedDownload struct {
	Version     string `json:"version"`
	SHA256      string `json:"sha256"`
	Method      string `json:"method"`
	Disposition string `json:"disposition"`
}

type artifactVectors struct {
	Artifacts        []artifactBody `json:"artifacts"`
	InvalidArtifacts []artifactBody `json:"invalid_artifacts"`
	UnknownKinds     []struct {
		artifactBody
		Number int32 `json:"number"`
	} `json:"unknown_kinds"`
	Lists     []artifactBody `json:"lists"`
	PageSizes []struct {
		PageSize int32 `json:"page_size"`
		Limit    *int  `json:"limit"`
	} `json:"page_sizes"`
	PageTokens []struct {
		ID       string  `json:"id"`
		IssuedTo *string `json:"issued_to"`
		SentBy   string  `json:"sent_by"`
		Status   int     `json:"status"`
	} `json:"page_tokens"`
	Uploads []struct {
		ID     string         `json:"id"`
		Parts  []artifactPart `json:"parts"`
		Status int            `json:"status"`
	} `json:"uploads"`
	UploadAccess struct {
		Printers []string `json:"printers"`
		Cases    []struct {
			ID          string   `json:"id"`
			MayCreate   bool     `json:"may_create"`
			MayStoreFor []string `json:"may_store_for"`
			PrinterID   *string  `json:"printer_id"`
			Status      int      `json:"status"`
		} `json:"cases"`
	} `json:"upload_access"`
	LinkRequests []struct {
		ID             string `json:"id"`
		PathArtifactID string `json:"path_artifact_id"`
		// Stored also has the kind and filename, which decide nothing.
		Stored struct {
			ContentType string `json:"content_type"`
		} `json:"stored"`
		StorageSafeInline bool            `json:"storage_safe_inline"`
		Body              json.RawMessage `json:"body"`
		Disposition       *string         `json:"disposition"`
		Status            int             `json:"status"`
	} `json:"link_requests"`
	Links        []artifactBody `json:"links"`
	InvalidLinks []artifactBody `json:"invalid_links"`
	LinkUse      struct {
		Signed struct {
			signedDownload
			ExpiresAt time.Time `json:"expires_at"`
		} `json:"signed"`
		Uses []struct {
			ID      string         `json:"id"`
			At      time.Time      `json:"at"`
			Request signedDownload `json:"request"`
			OK      bool           `json:"ok"`
		} `json:"uses"`
	} `json:"link_use"`
	StorageResponses []struct {
		ID          string            `json:"id"`
		Disposition string            `json:"disposition"`
		ContentType string            `json:"content_type"`
		Headers     map[string]string `json:"headers"`
		OK          bool              `json:"ok"`
	} `json:"storage_responses"`
	Access struct {
		Artifacts []struct {
			ArtifactID string    `json:"artifact_id"`
			CreatedAt  time.Time `json:"created_at"`
		} `json:"artifacts"`
		Grants map[string]map[string][]string `json:"grants"`
		Lists  []struct {
			Caller   string     `json:"caller"`
			PageSize int32      `json:"page_size"`
			Pages    [][]string `json:"pages"`
		} `json:"lists"`
		Calls []struct {
			Caller     string `json:"caller"`
			Call       string `json:"call"`
			ArtifactID string `json:"artifact_id"`
			Status     int    `json:"status"`
		} `json:"calls"`
	} `json:"access"`
	Kinds  map[string]int32    `json:"kinds"`
	Fields map[string][]string `json:"fields"`
}

func loadArtifactVectors(t *testing.T) artifactVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_artifact_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v artifactVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"artifacts": len(v.Artifacts), "invalid_artifacts": len(v.InvalidArtifacts), "unknown_kinds": len(v.UnknownKinds),
		"lists": len(v.Lists), "page_sizes": len(v.PageSizes), "page_tokens": len(v.PageTokens), "uploads": len(v.Uploads),
		"upload_access.cases": len(v.UploadAccess.Cases), "storage_responses": len(v.StorageResponses),
		"link_requests": len(v.LinkRequests), "links": len(v.Links), "invalid_links": len(v.InvalidLinks),
		"link_use.uses": len(v.LinkUse.Uses), "access.artifacts": len(v.Access.Artifacts), "access.lists": len(v.Access.Lists),
		"access.calls": len(v.Access.Calls), "kinds": len(v.Kinds), "fields": len(v.Fields),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

var (
	artifactDigest = regexp.MustCompile(`^[0-9a-f]{64}$`)
	artifactID     = regexp.MustCompile(`^art_.+$`)
)

func plainBaseName(name string) bool {
	return name != "" && len(name) <= 255 && name != "." && name != ".." &&
		!strings.ContainsFunc(name, func(r rune) bool {
			return r == '/' || r == '\\' || r < 0x20 || r >= 0x7f && r < 0xa0
		})
}

// storedObjectProblem checks the fields that an artifact and a link share.
func storedObjectProblem(m interface {
	GetSha256() string
	GetVersion() string
	GetSizeBytes() int64
	GetContentType() string
}) string {
	switch {
	case !artifactDigest.MatchString(m.GetSha256()):
		return "sha256"
	case m.GetVersion() == "":
		return "no version"
	case m.GetSizeBytes() < 1:
		return "size_bytes"
	case m.GetContentType() == "":
		return "no content_type"
	}
	return ""
}

// artifactProblem names the rule of artifact.proto that an artifact breaks, or
// is empty.
func artifactProblem(a *replicatorv1.Artifact) string {
	switch {
	case !artifactID.MatchString(a.GetArtifactId()):
		return "artifact_id"
	case a.PrinterId != nil && a.GetPrinterId() == "":
		return "empty printer_id"
	case a.GetKind() == replicatorv1.ArtifactKind_ARTIFACT_KIND_UNSPECIFIED:
		return "no kind"
	case !plainBaseName(a.GetFilename()):
		return "filename"
	case a.GetCreatedAt() == nil:
		return "no created_at"
	}
	return storedObjectProblem(a)
}

// inlineTypes are the only media types that a link may show in place.
var inlineTypes = []string{"image/jpeg", "image/png", "video/mp4"}

// linkSchemes are the query parameters of the signing schemes in the vectors: the
// storage's own, and a request presigned by an S3 provider. Every other parameter is
// refused, so a credential can't come along under any name.
var linkSchemes = []struct{ required, optional []string }{
	{required: []string{"signature"}, optional: []string{"expires"}},
	{
		required: []string{
			"X-Amz-Algorithm", "X-Amz-Credential", "X-Amz-Date", "X-Amz-Expires", "X-Amz-SignedHeaders", "X-Amz-Signature",
		},
		optional: []string{
			"X-Amz-Security-Token", "versionId",
			"response-content-type", "response-content-disposition", "response-cache-control",
		},
	},
}

// signedQuery reports whether a query is complete in one scheme and has nothing else.
func signedQuery(rawQuery string) bool {
	query, err := url.ParseQuery(rawQuery)
	if err != nil {
		return false
	}
	for _, s := range linkSchemes {
		ok := true
		for _, name := range s.required {
			ok = ok && query.Has(name)
		}
		for name, values := range query {
			known := slices.Contains(s.required, name) || slices.Contains(s.optional, name)
			ok = ok && known && len(values) == 1 && values[0] != ""
		}
		if ok {
			return true
		}
	}
	return false
}

func downloadLinkProblem(l *replicatorv1.DownloadLinkResponse) string {
	u, err := url.Parse(l.GetUrl())
	switch {
	case err != nil, u.Scheme != "https" && u.Scheme != "http", u.Host == "":
		return "url isn't absolute"
	case u.User != nil, strings.Contains(l.GetUrl(), "#"):
		return "url with user information or fragment"
	case !signedQuery(u.RawQuery):
		return "url isn't exactly one signed request"
	case l.GetExpiresAt() == nil:
		return "no expires_at"
	}
	return storedObjectProblem(l)
}

func TestReplicatorArtifacts(t *testing.T) {
	v := loadArtifactVectors(t)
	for _, c := range v.Artifacts {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.ArtifactResponse", c.Body).(*replicatorv1.ArtifactResponse)
			checkPrinterBinary(t, res, &replicatorv1.ArtifactResponse{}, c.BinaryHex)
			if p := artifactProblem(res.GetArtifact()); p != "" {
				t.Error(p)
			}
		})
	}
	for _, c := range v.InvalidArtifacts {
		t.Run("never "+c.ID, func(t *testing.T) {
			a := &replicatorv1.Artifact{}
			if err := protojson.Unmarshal(c.Body, a); err != nil {
				t.Fatal(err)
			}
			if artifactProblem(a) == "" {
				t.Error("accepted")
			}
		})
	}
	for _, c := range v.UnknownKinds {
		t.Run(c.ID, func(t *testing.T) {
			a := &replicatorv1.Artifact{}
			if err := wire.Unmarshal(c.Body, a); err != nil {
				t.Fatal(err)
			}
			if int32(a.GetKind()) != c.Number || artifactProblem(a) != "" {
				t.Errorf("kind %d, want %d; problem %q", a.GetKind(), c.Number, artifactProblem(a))
			}
		})
	}
	for _, c := range v.Lists {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.ListArtifactsResponse", c.Body)
			checkPrinterBinary(t, res, &replicatorv1.ListArtifactsResponse{}, c.BinaryHex)
		})
	}
}

func uploadStatus(parts []artifactPart) int {
	seen := map[string]bool{}
	for i, p := range parts {
		last := i == len(parts)-1
		switch {
		case seen[p.Name]:
			return 400
		// Neither an unknown kind nor UNSPECIFIED is above 0.
		case p.Name == "kind" && !last && replicatorv1.ArtifactKind_value[p.Value] > 0:
		case p.Name == "printer_id" && !last && p.Value != "":
		case p.Name == "file" && last && p.Size > 0 && plainBaseName(p.Filename):
		default:
			return 400
		}
		seen[p.Name] = true
	}
	if !seen["kind"] || !seen["file"] {
		return 400
	}
	return 201
}

func TestReplicatorArtifactUploads(t *testing.T) {
	v := loadArtifactVectors(t)
	for _, c := range v.Uploads {
		if got := uploadStatus(c.Parts); got != c.Status {
			t.Errorf("%s: %d, want %d", c.ID, got, c.Status)
		}
	}
	for _, c := range v.UploadAccess.Cases {
		got := 201
		switch {
		case !c.MayCreate:
			got = 403
		case c.PrinterID != nil &&
			!(slices.Contains(v.UploadAccess.Printers, *c.PrinterID) && slices.Contains(c.MayStoreFor, *c.PrinterID)):
			got = 404
		}
		if got != c.Status {
			t.Errorf("access, %s: %d, want %d", c.ID, got, c.Status)
		}
	}
}

func TestReplicatorDownloadLinks(t *testing.T) {
	v := loadArtifactVectors(t)
	for _, c := range v.LinkRequests {
		t.Run(c.ID, func(t *testing.T) {
			req := decodeStrict(t, "workfort.replicator.v1.CreateDownloadLinkRequest", c.Body).(*replicatorv1.CreateDownloadLinkRequest)
			disposition, status := "attachment", 200
			if req.Disposition != nil {
				disposition = req.GetDisposition()
			}
			inlineOK := c.StorageSafeInline && slices.Contains(inlineTypes, c.Stored.ContentType)
			if id := req.GetArtifactId(); id != "" && id != c.PathArtifactID ||
				disposition != "attachment" && !(disposition == "inline" && inlineOK) {
				status = 400
			}
			if status != c.Status || (c.Disposition != nil) != (status == 200) || c.Disposition != nil && *c.Disposition != disposition {
				t.Errorf("%d with %q", status, disposition)
			}
		})
	}
	for _, c := range v.Links {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.DownloadLinkResponse", c.Body).(*replicatorv1.DownloadLinkResponse)
			checkPrinterBinary(t, res, &replicatorv1.DownloadLinkResponse{}, c.BinaryHex)
			if p := downloadLinkProblem(res); p != "" {
				t.Error(p)
			}
		})
	}
	for _, c := range v.InvalidLinks {
		t.Run("never "+c.ID, func(t *testing.T) {
			l := &replicatorv1.DownloadLinkResponse{}
			if err := protojson.Unmarshal(c.Body, l); err != nil {
				t.Fatal(err)
			}
			if downloadLinkProblem(l) == "" {
				t.Error("accepted")
			}
		})
	}
	signed := v.LinkUse.Signed
	for _, c := range v.LinkUse.Uses {
		if got := c.Request == signed.signedDownload && c.At.Before(signed.ExpiresAt); got != c.OK {
			t.Errorf("%s: %v, want %v", c.ID, got, c.OK)
		}
	}
}

// The headers of the storage's answer to a link, not of Replicator's API.
func TestReplicatorStorageResponses(t *testing.T) {
	for _, c := range loadArtifactVectors(t).StorageResponses {
		disposition, _, _ := strings.Cut(c.Headers["content-disposition"], ";")
		got := c.Headers["content-type"] == c.ContentType && disposition == c.Disposition &&
			c.Headers["cache-control"] == "private, no-store"
		if c.Disposition == "inline" {
			got = got && slices.Contains(inlineTypes, c.ContentType) && c.Headers["x-content-type-options"] == "nosniff"
		}
		if got != c.OK {
			t.Errorf("%s: %v, want %v", c.ID, got, c.OK)
		}
	}
}

func TestReplicatorArtifactAccess(t *testing.T) {
	v := loadArtifactVectors(t)
	for _, c := range v.PageSizes {
		limit, ok := printerPageLimit(c.PageSize)
		if ok != (c.Limit != nil) || ok && limit != *c.Limit {
			t.Errorf("page_size %d: %d, %v", c.PageSize, limit, ok)
		}
	}
	for _, c := range v.PageTokens {
		want := 400
		if c.IssuedTo != nil && *c.IssuedTo == c.SentBy {
			want = 200
		}
		if c.Status != want {
			t.Errorf("%s: %d, want %d", c.ID, c.Status, want)
		}
	}
	artifacts := slices.Clone(v.Access.Artifacts)
	slices.SortFunc(artifacts, func(a, b struct {
		ArtifactID string    `json:"artifact_id"`
		CreatedAt  time.Time `json:"created_at"`
	}) int {
		if c := b.CreatedAt.Compare(a.CreatedAt); c != 0 {
			return c
		}
		return strings.Compare(a.ArtifactID, b.ArtifactID)
	})
	// allowed has the artifacts that exist and that the caller has the
	// permission for, in the order of the list.
	allowed := func(caller, permission string) []string {
		grants, ok := v.Access.Grants[caller]
		if !ok {
			t.Fatalf("unknown caller %q", caller)
		}
		var ids []string
		for _, a := range artifacts {
			if slices.Contains(grants[permission], a.ArtifactID) {
				ids = append(ids, a.ArtifactID)
			}
		}
		return ids
	}
	for _, c := range v.Access.Lists {
		limit, _ := printerPageLimit(c.PageSize)
		pages := slices.Collect(slices.Chunk(allowed(c.Caller, "read"), limit))
		if len(pages) == 0 {
			pages = [][]string{{}}
		}
		if !slices.EqualFunc(pages, c.Pages, slices.Equal[[]string]) {
			t.Errorf("%s: pages %v, want %v", c.Caller, pages, c.Pages)
		}
	}
	for _, c := range v.Access.Calls {
		want := map[string]int{"get": 200, "download-link": 200, "delete": 204}[c.Call]
		switch {
		case !slices.Contains(allowed(c.Caller, "read"), c.ArtifactID):
			want = 404
		case c.Call == "delete" && !slices.Contains(allowed(c.Caller, "delete"), c.ArtifactID):
			want = 403
		}
		if c.Status != want {
			t.Errorf("%s, %s %s: %d, want %d", c.Caller, c.Call, c.ArtifactID, c.Status, want)
		}
	}
}

// The file has only the kinds and fields in the vectors: no control, live
// camera, storage usage, storage path or credential gets in unnoticed.
func TestReplicatorArtifactFields(t *testing.T) {
	v := loadArtifactVectors(t)
	file := replicatorv1.File_workfort_replicator_v1_artifact_proto
	if file.Services().Len() != 0 || file.Enums().Len() != 1 || file.Messages().Len() != len(v.Fields) {
		t.Errorf("%d services, %d enums and %d messages, want 0, 1 and %d",
			file.Services().Len(), file.Enums().Len(), file.Messages().Len(), len(v.Fields))
	}
	for name, fields := range v.Fields {
		m := file.Messages().ByName(protoreflect.Name(name))
		if m == nil {
			t.Errorf("no message %s", name)
			continue
		}
		var got []string
		for i := range m.Fields().Len() {
			got = append(got, string(m.Fields().Get(i).Name()))
		}
		if !slices.Equal(got, fields) {
			t.Errorf("%s has %v, want %v", name, got, fields)
		}
	}
	if len(replicatorv1.ArtifactKind_value) != len(v.Kinds) {
		t.Errorf("%d kinds, want %d", len(replicatorv1.ArtifactKind_value), len(v.Kinds))
	}
	for name, number := range v.Kinds {
		if got, ok := replicatorv1.ArtifactKind_value[name]; !ok || got != number {
			t.Errorf("%s is %d (%v), want %d", name, got, ok, number)
		}
	}
}
