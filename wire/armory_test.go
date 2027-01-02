package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

// armoryApp is the example of https://docs.workfort.dev/app-store, with slash
// commands and an image pinned to a tag and a digest.
func armoryApp() *armoryv1.CatalogApp {
	return &armoryv1.CatalogApp{
		Id: "example-app", Name: "example-app", Label: "Example App", Version: "0.1.0",
		Tagline:     "Sample third-party WorkFort MFE app",
		Description: "Demonstrates pinned OCI images, data + bind mounts, OIDC placeholders, and generated secrets.",
		Category:    "productivity",
		Author:      &armoryv1.CatalogAuthor{Name: "Example Org", Url: proto.String("https://example.org")},
		License:     "Apache-2.0",
		RepoUrl:     proto.String("https://github.com/example-org/example-app"),
		DocsUrl:     proto.String("https://example.org/docs"),
		IconUrl:     proto.String("https://apps.workfort.dev/icons/example-app.png"),

		MinVoidableUi: proto.String("0.37.0"), MinScopeVersion: proto.String("0.37.0"),
		Commands: []*armoryv1.CatalogCommand{
			{Name: "example", Description: "Create an example", Usage: proto.String("<title>")},
			{Name: "example-list", Description: "List your examples"},
		},
		Container: &armoryv1.CatalogContainer{
			Image:      "ghcr.io/example-org/example-app:0.1.0@sha256:" + strings.Repeat("0123456789abcdef", 4),
			Platforms:  []string{"linux/amd64", "linux/arm64"},
			Port:       8080,
			HealthPath: "/ui/health",
			Volumes: []*armoryv1.CatalogVolume{
				{Name: "data", MountPath: "/data", Kind: "data", ReadOnly: proto.Bool(false), Description: "Persistent application state"},
				{Name: "library", MountPath: "/library", Kind: "bind", ReadOnly: proto.Bool(true), Required: proto.Bool(true), Description: "Host directory containing read-only source files"},
				{Name: "extras", MountPath: "/extras", Kind: "bind", ReadOnly: proto.Bool(true), Required: proto.Bool(false), Description: "Optional host directory"},
			},
			Env: []*armoryv1.CatalogEnvVar{
				{Name: "OIDC_ISSUER", Required: proto.Bool(true), Default: proto.String("${WORKFORT_OIDC_ISSUER}"), Description: "Fort OIDC issuer URL"},
				{Name: "MEDIA_SIGNING_KEY", Required: proto.Bool(true), Secret: proto.Bool(true), Generate: proto.String("random32"), Description: "HMAC key for short-lived signed media URLs"},
			},
		},
	}
}

func armorySamples() map[string]proto.Message {
	const created, updated = "2026-12-17T09:30:00Z", "2026-12-18T00:00:00Z"
	icon := strings.Repeat("89abcdef01234567", 4)
	submitted := armoryApp()
	submitted.IconUrl = nil // Armory sets it
	review := &armoryv1.AdminSubmissionReview{
		Submission: &armoryv1.Submission{
			Id: "sub_2", Status: "pending", Revision: 1, App: armoryApp(), CreatedAt: updated, UpdatedAt: updated,
			SubmitterGithubId: 583231, SubmitterGithubLogin: "example-user", IconSha256: proto.String(icon),
		},
		PublishedApp: armoryApp(),
		Warnings: []*armoryv1.ReviewWarning{{
			Code: "registry_owner_mismatch", Message: "The image belongs to example-org, but example-user submitted it",
		}},
	}
	review.Submission.App.Version = "0.2.0"
	review.Submission.App.Container.Image = "ghcr.io/example-org/example-app:0.2.0@sha256:" + strings.Repeat("fedcba9876543210", 4)
	review.SecurityScan = &armoryv1.CatalogSecurityScan{
		Status: "failed", ScannerVersion: "1.4.0", PolicyVersion: "1.0.0", DbVersion: created, ScannedAt: updated,
		SeverityCounts: &armoryv1.SecurityScanSeverityCounts{High: 1}, MissingCoverage: []string{"static_content"},
		Findings: []*armoryv1.SecurityScanFinding{{
			Code: "CVE-2026-12345", Category: "vulnerability", Severity: armoryv1.SecurityScanSeverity_SECURITY_SCAN_SEVERITY_HIGH,
			Summary: "A crafted certificate can crash the process.",
		}},
	}
	review.Submission.SecurityScan = review.SecurityScan
	newApp := &armoryv1.AdminSubmissionReview{Submission: &armoryv1.Submission{
		Id: "sub_1", Status: "pending", Revision: 2, App: submitted, CreatedAt: created, UpdatedAt: updated,
		SubmitterGithubId: 583231, SubmitterGithubLogin: "example-user",
	}}
	return map[string]proto.Message{
		"armory/v1/catalog.json": &armoryv1.Catalog{SchemaVersion: 1, UpdatedAt: updated, Apps: []*armoryv1.CatalogApp{armoryApp()}},
		"armory/v1/list_apps_response.json": &armoryv1.ListAppsResponse{
			Items: []*armoryv1.AppSummary{{App: armoryApp(), OwnerLogin: "example-org", CreatedAt: created, UpdatedAt: updated}},
			Total: 21, Page: 2, Limit: 20,
		},
		"armory/v1/get_app_response.json": &armoryv1.GetAppResponse{
			App: &armoryv1.AppDetail{App: armoryApp(), OwnerLogin: "example-org", CreatedAt: created, UpdatedAt: updated},
		},
		"armory/v1/list_categories_response.json": &armoryv1.ListCategoriesResponse{
			Categories: []*armoryv1.CategorySummary{{Name: "media", Count: 3}, {Name: "productivity", Count: 18}},
		},
		"armory/v1/health_response.json": &armoryv1.HealthResponse{Status: "ok", UpdatedAt: updated},
		"armory/v1/create_submission_request.json": &armoryv1.CreateSubmissionRequest{
			App: submitted, IconSha256: proto.String(icon), Note: proto.String("First release"),
		},
		"armory/v1/update_submission_request.json": &armoryv1.UpdateSubmissionRequest{
			App: submitted, IconSha256: proto.String(icon), Note: proto.String("Pinned the image"), ExpectedRevision: proto.Uint32(1),
		},
		"armory/v1/approve_submission_request.json": &armoryv1.ApproveSubmissionRequest{Revision: 2, Note: proto.String("Welcome")},
		"armory/v1/approve_submission_request_waiver.json": &armoryv1.ApproveSubmissionRequest{
			Revision: 1, Note: proto.String("Welcome"), SecurityWaiverReason: proto.String("The vulnerable function is never called."),
		},
		"armory/v1/reject_submission_request.json":  &armoryv1.RejectSubmissionRequest{Revision: 2, Reason: "The image is not public"},
		"armory/v1/delist_app_request.json":         &armoryv1.DelistAppRequest{Reason: "No longer maintained"},
		"armory/v1/transfer_app_owner_request.json": &armoryv1.TransferAppOwnerRequest{GithubUserId: 583231, GithubLogin: "example-user"},
		"armory/v1/add_admin_request.json":          &armoryv1.AddAdminRequest{GithubUserId: 583231, GithubLogin: "example-user"},
		"armory/v1/block_publisher_request.json":    &armoryv1.BlockPublisherRequest{GithubUserId: 583231, GithubLogin: "example-user", Reason: "Impersonates another publisher"},
		"armory/v1/submission_response_pending.json": &armoryv1.SubmissionResponse{Submission: &armoryv1.Submission{
			Id: "sub_1", Status: "pending", Revision: 2, App: armoryApp(), Note: proto.String("Pinned the image"), CreatedAt: created, UpdatedAt: updated,
			SubmitterGithubId: 583231, SubmitterGithubLogin: "example-user", IconSha256: proto.String(icon),
		}},
		"armory/v1/submission_response_rejected.json": &armoryv1.SubmissionResponse{Submission: &armoryv1.Submission{
			Id: "sub_1", Status: "rejected", Revision: 2, App: armoryApp(), ReviewNote: proto.String("The image is not public"), CreatedAt: created, UpdatedAt: updated,
			SubmitterGithubId: 583231, SubmitterGithubLogin: "example-user",
		}},
		"armory/v1/me_response.json": &armoryv1.MeResponse{
			Authenticated: true, User: &armoryv1.UserProfile{GithubUserId: 583231, GithubLogin: "example-user", IsAdmin: true},
		},
		"armory/v1/me_response_signed_out.json": &armoryv1.MeResponse{},
		"armory/v1/me_response_account.json": &armoryv1.MeResponse{
			Authenticated: true, User: &armoryv1.UserProfile{EmailVerified: true, Account: &armoryv1.AccountIdentity{
				Key:    &armoryv1.AccountKey{Issuer: "https://id.example.org", Subject: "5f0c8a7e-user"},
				Handle: proto.String("example-user"), DisplayName: proto.String("Example User"),
			}},
		},
		"armory/v1/advisories.json": &armoryv1.AdvisoryFeed{SchemaVersion: 1, GeneratedAt: updated, Advisories: []*armoryv1.SecurityAdvisory{{
			AdvisoryId: "CVE-2026-12345", AdvisoryVersion: 2, Status: armoryv1.AdvisoryStatus_ADVISORY_STATUS_RESOLVED,
			EntryKind: armoryv1.CatalogEntryKind_CATALOG_ENTRY_KIND_CONTAINER_APP, EntryId: "example-app",
			AffectedEntryDigests: []string{"sha256:" + icon}, AffectedContentDigests: []string{"sha256:" + strings.Repeat("0123456789abcdef", 4)},
			Severity: armoryv1.SecurityScanSeverity_SECURITY_SCAN_SEVERITY_CRITICAL, Summary: "openssl 3.0.1 lets a remote caller run code",
			PublishedAt: created, UpdatedAt: updated, FixedVersion: proto.String("0.2.0"),
		}}},
		"armory/v1/list_watchlist_response.json": &armoryv1.ListWatchlistResponse{
			Items: []*armoryv1.WatchlistEntry{{EntryKind: armoryv1.CatalogEntryKind_CATALOG_ENTRY_KIND_CONTAINER_APP, EntryId: "example-app", CreatedAt: created}},
			Total: 1, Page: 1, Limit: 20,
		},
		"armory/v1/list_my_submissions_response.json": &armoryv1.ListMySubmissionsResponse{
			Items: []*armoryv1.Submission{review.Submission}, Total: 1, Page: 1, Limit: 20,
		},
		"armory/v1/upload_icon_response.json": &armoryv1.UploadIconResponse{Sha256: icon, Ext: "png", Url: "/icons/" + icon + ".png"},
		"armory/v1/list_admin_submissions_response.json": &armoryv1.ListAdminSubmissionsResponse{
			Items: []*armoryv1.AdminSubmissionReview{review, newApp}, Total: 22, Page: 1, Limit: 2,
		},
		"armory/v1/get_admin_submission_response.json": &armoryv1.GetAdminSubmissionResponse{Review: review},
		"armory/v1/list_admins_response.json": &armoryv1.ListAdminsResponse{
			Items: []*armoryv1.AdminEntry{
				{GithubUserId: 1, IsBootstrap: true},
				{GithubUserId: 583231, GithubLogin: proto.String("example-user"), AddedByGithubId: proto.Uint64(1), CreatedAt: proto.String(created)},
			},
			Total: 2, Page: 1, Limit: 20,
		},
		"armory/v1/list_blocked_publishers_response.json": &armoryv1.ListBlockedPublishersResponse{
			Items: []*armoryv1.BlockedPublisher{{
				GithubUserId: 583231, GithubLogin: "example-user", Reason: "Impersonates another publisher", BlockedByGithubId: 1, CreatedAt: created,
			}},
			Total: 1, Page: 1, Limit: 20,
		},
		"armory/v1/list_audit_log_response.json": &armoryv1.ListAuditLogResponse{
			Items: []*armoryv1.AuditLogEntry{{
				Id: "aud_1", ActorGithubId: 1, ActorGithubLogin: "example-admin", Action: "delist", TargetType: "app", TargetId: "example-app",
				Details:   &structpb.Struct{Fields: map[string]*structpb.Value{"reason": structpb.NewStringValue("No longer maintained")}},
				CreatedAt: updated,
			}},
			Total: 1, Page: 1, Limit: 20,
		},
		"armory/v1/problem.json": &commonv1.Problem{
			Title: "Unprocessable Entity", Status: 422, Detail: "The app is not valid", Code: "invalid_app",
			Errors: []*commonv1.ProblemError{
				{Location: "body.app.container.image", Message: "Must be pinned to a digest"},
				{Message: "Only an admin can use a reserved name"},
			},
		},
		"armory/v1/problem_minimal.json": &commonv1.Problem{Title: "Unauthorized", Status: 401, Detail: "Sign in first"},
	}
}

// testdata/armory_catalog_v1.json is written by hand from the published
// contract, so it catches a key or JSON type that the types get wrong. Plain
// protojson, without the wire helpers, must keep the keys too.
func TestArmoryCatalogContract(t *testing.T) {
	raw, err := os.ReadFile("testdata/armory_catalog_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var catalog armoryv1.Catalog
	if err := protojson.Unmarshal(raw, &catalog); err != nil { // refuses unknown keys
		t.Fatal(err)
	}
	var want any
	if err := json.Unmarshal(raw, &want); err != nil {
		t.Fatal(err)
	}
	for name, marshal := range map[string]func(proto.Message) ([]byte, error){"wire": wire.Marshal, "protojson": protojson.Marshal} {
		out, err := marshal(&catalog)
		if err != nil {
			t.Fatal(err)
		}
		var got any
		if err := json.Unmarshal(out, &got); err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(got, want) {
			t.Errorf("%s changes the catalog:\n got %s\nwant %s", name, out, raw)
		}
	}
}

// Scope refuses a catalog without "apps", and reads a volume without
// "required" as required.
func TestArmoryCatalogDefaults(t *testing.T) {
	opts := protojson.MarshalOptions{UseProtoNames: true, EmitDefaultValues: true}
	for want, msg := range map[string]proto.Message{
		`{"schema_version":1,"updated_at":"2026-12-18T06:20:00Z","apps":[],"workflows":[]}`:      &armoryv1.Catalog{SchemaVersion: 1, UpdatedAt: "2026-12-18T06:20:00Z"},
		`{"name":"x","mount_path":"/x","kind":"bind","required":false,"description":"Optional"}`: &armoryv1.CatalogVolume{Name: "x", MountPath: "/x", Kind: "bind", Required: proto.Bool(false), Description: "Optional"},
	} {
		raw, err := opts.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		var got, exp any
		if err := json.Unmarshal(raw, &got); err != nil {
			t.Fatal(err)
		}
		if err := json.Unmarshal([]byte(want), &exp); err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(got, exp) {
			t.Errorf("got %s, want %s", raw, want)
		}
	}
}

// A GitHub user ID is written as a string, but a client may send a number.
func TestArmoryGithubUserID(t *testing.T) {
	for _, id := range []string{`"583231"`, `583231`} {
		var req armoryv1.BlockPublisherRequest
		if err := wire.Unmarshal([]byte(`{"github_user_id":`+id+`}`), &req); err != nil {
			t.Fatal(err)
		}
		if req.GetGithubUserId() != 583231 {
			t.Errorf("github_user_id %s reads as %d", id, req.GetGithubUserId())
		}
	}
	var req armoryv1.BlockPublisherRequest
	if err := wire.Unmarshal([]byte(`{"github_user_id":"example-user"}`), &req); err == nil {
		t.Error("a login passes as github_user_id")
	}
}
