package wire_test

import (
	"crypto/sha256"
	"encoding/hex"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

const (
	// webBundleDigest is the known digest of the sample bundle, also quoted in
	// web_bundle.proto and checked by the TypeScript and Rust tests. It must
	// never change.
	webBundleDigest = "0b84c0e90dccc32642f2638cfa41ba5107ccf4ba9a813545dda6809ca6bf1ef7"

	bundleProject = "prj_moose"
	bundleApp     = "app_antler_dash"
	bundleSHA     = "0123456789abcdef0123456789abcdef01234567"
	bundleSHA2    = "89abcdef0123456789abcdef0123456789abcdef"
)

func sha256Hex(s string) string {
	sum := sha256.Sum256([]byte(s))
	return hex.EncodeToString(sum[:])
}

// webBundleCanonical is the canonical form defined in web_bundle.proto.
func webBundleCanonical(m *combinev1.WebBundleManifest) string {
	var b strings.Builder
	field := func(v string) { b.WriteString(strconv.Itoa(len(v)) + ":" + v + "\n") }
	launch := m.GetLaunch()
	field("workfort.combine.v1.web-bundle")
	field(launch.GetEntryPoint())
	field(launch.GetTitle())
	field(launch.GetCover())
	field(strconv.Itoa(len(launch.GetControls())))
	for _, c := range launch.GetControls() {
		field(c.GetInput())
		field(c.GetAction())
	}
	files := slices.Clone(m.GetFiles())
	slices.SortFunc(files, func(a, b *combinev1.WebBundleFile) int { return strings.Compare(a.Path, b.Path) })
	field(strconv.Itoa(len(files)))
	for _, f := range files {
		field(f.GetPath())
		field(f.GetSha256())
		field(strconv.FormatInt(f.GetSize(), 10))
		field(f.GetMediaType())
	}
	return b.String()
}

// sampleManifest is out of order on purpose, has non-ASCII text, an empty
// file, and two paths that UTF-8 and UTF-16 sort differently (U+FF5E and
// U+1F98C).
func sampleManifest() *combinev1.WebBundleManifest {
	file := func(path, content, mediaType string) *combinev1.WebBundleFile {
		return &combinev1.WebBundleFile{Path: path, Sha256: sha256Hex(content), Size: int64(len(content)), MediaType: mediaType}
	}
	return &combinev1.WebBundleManifest{
		Files: []*combinev1.WebBundleFile{
			file("levels/\U0001F98C.json", "{}", "application/json"),
			file("levels/\uFF5E.json", "[]", "application/json"),
			file("index.wasm", "wasm", "application/wasm"),
			file("index.html", "<!doctype html>", "text/html; charset=utf-8"),
			{Path: "index.pck", Sha256: sha256Hex("pck"), Size: 1610612736, MediaType: "application/octet-stream"},
			file("cover.webp", "webp", "image/webp"),
			file("Empty.txt", "", "text/plain"),
		},
		Launch: &combinev1.WebBundleLaunch{
			EntryPoint: "index.html",
			Title:      "Antler Dash: Größe \"XL\"",
			Cover:      "cover.webp",
			Controls: []*combinev1.WebBundleControl{
				{Input: "Arrow keys", Action: "Move"},
				{Input: "Space", Action: "Jump"},
			},
		},
	}
}

func sampleReceipt() *combinev1.WebBundleReceipt {
	return &combinev1.WebBundleReceipt{
		ProjectId: bundleProject, AppId: bundleApp, GameId: bundleApp, SourceSha: bundleSHA, JobId: "job_41",
		Digest: webBundleDigest, UploadedAt: timestamppb.New(firedAt),
	}
}

func sampleTarget(prior int64) *combinev1.WebBundleReleaseTarget {
	return &combinev1.WebBundleReleaseTarget{
		ProjectId: bundleProject, AppId: bundleApp, Channel: "live", SourceSha: bundleSHA,
		Digest: webBundleDigest, ExpectedPriorRevision: &prior,
	}
}

// webBundleSamples are the web bundle bodies of Combine, Flow and Nexus.
func webBundleSamples() map[string]proto.Message {
	receipt := sampleReceipt()
	// Same content from another commit: same digest, its own receipt.
	receipt2 := proto.CloneOf(receipt)
	receipt2.SourceSha, receipt2.JobId = bundleSHA2, "job_42"
	receipt2.UploadedAt = timestamppb.New(firedAt.Add(time.Hour))
	promotion := &combinev1.WebBundlePromotion{
		ProjectId: bundleProject, AppId: bundleApp, GameId: bundleApp, Channel: "live", Digest: webBundleDigest,
		Revision: 1, SourceSha: bundleSHA, PromotedAt: timestamppb.New(firedAt.Add(2 * time.Hour)),
		Kind: combinev1.WebBundleChannelKind_WEB_BUNDLE_CHANNEL_KIND_RELEASE,
	}
	manifest := sampleManifest()
	visibility := &combinev1.WebBundleVisibility{
		ProjectId: bundleProject, AppId: bundleApp, GameId: bundleApp, Channel: "live", Visibility: "signed_in",
		UpdatedBy: &commonv1.ActorRef{Id: "u_1", Username: "kaz", Kind: "user"},
		UpdatedAt: timestamppb.New(firedAt.Add(3 * time.Hour)), CanChange: true,
		Kind: combinev1.WebBundleChannelKind_WEB_BUNDLE_CHANNEL_KIND_RELEASE,
	}
	return map[string]proto.Message{
		"combine/v1/begin_web_bundle_upload_request.json": &combinev1.BeginWebBundleUploadRequest{
			ProjectId: bundleProject, AppId: bundleApp, SourceSha: bundleSHA, JobId: "job_41", Manifest: manifest,
			Owner: &combinev1.UploadOwner{Kind: "agent", Id: "agt_moose"},
		},
		"combine/v1/begin_web_bundle_upload_response.json": &combinev1.BeginWebBundleUploadResponse{
			UploadId: "upl_1", MissingSha256: []string{sha256Hex("pck")}, ExpiresAt: timestamppb.New(firedAt.Add(time.Hour)),
		},
		"combine/v1/complete_web_bundle_upload_response.json": &combinev1.CompleteWebBundleUploadResponse{Receipt: receipt},
		"combine/v1/promote_web_bundle_request.json":          &combinev1.PromoteWebBundleRequest{Target: sampleTarget(0)},
		"combine/v1/promote_web_bundle_response.json":         &combinev1.PromoteWebBundleResponse{Promotion: promotion},
		"combine/v1/web_bundle_error_stale_revision.json": &combinev1.WebBundleError{
			Code: "stale_revision", Message: "live is at revision 1, not 0", CurrentPromotion: promotion,
		},
		"combine/v1/web_bundle_error_job_conflict.json": &combinev1.WebBundleError{
			Code: "job_conflict", Message: "job_41 already uploaded another build of this app", ExistingReceipt: receipt,
		},
		"combine/v1/get_web_bundle_visibility_request.json": &combinev1.GetWebBundleVisibilityRequest{
			ProjectId: bundleProject, AppId: bundleApp, Channel: "live",
		},
		"combine/v1/get_web_bundle_visibility_response.json": &combinev1.GetWebBundleVisibilityResponse{Visibility: visibility},
		"combine/v1/get_web_bundle_visibility_response_default.json": &combinev1.GetWebBundleVisibilityResponse{
			Visibility: &combinev1.WebBundleVisibility{
				ProjectId: bundleProject, AppId: bundleApp, GameId: bundleApp, Channel: "preview", Visibility: "team",
				Kind: combinev1.WebBundleChannelKind_WEB_BUNDLE_CHANNEL_KIND_TEST,
			},
		},
		"combine/v1/web_bundle_error_test_channel.json": &combinev1.WebBundleError{
			Code: "test_channel", Message: "preview is a test channel and can't be signed_in",
		},
		"combine/v1/set_web_bundle_visibility_request_kind.json": &combinev1.SetWebBundleVisibilityRequest{
			ProjectId: bundleProject, AppId: bundleApp, Channel: "beta", Visibility: "team",
			Kind: combinev1.WebBundleChannelKind_WEB_BUNDLE_CHANNEL_KIND_TEST,
		},
		// From an older client: no kind, so the channel keeps the one it has.
		"combine/v1/set_web_bundle_visibility_request.json": &combinev1.SetWebBundleVisibilityRequest{
			ProjectId: bundleProject, AppId: bundleApp, Channel: "live", Visibility: "signed_in",
		},
		"combine/v1/set_web_bundle_visibility_response.json": &combinev1.SetWebBundleVisibilityResponse{Visibility: visibility},
		"combine/v1/list_promoted_web_bundles_request_all_projects.json": &combinev1.ListPromotedWebBundlesRequest{
			AllProjects: true, TeamIds: []string{"team_moose", "team_elk"}, TitleQuery: "moose", Channel: "live", PageSize: 50,
		},
		"combine/v1/list_promoted_web_bundles_request.json": &combinev1.ListPromotedWebBundlesRequest{
			ProjectIds: []string{bundleProject, "prj_demo"}, TitleQuery: "antler", Channel: "live", PageSize: 50,
		},
		"combine/v1/list_promoted_web_bundles_response.json": &combinev1.ListPromotedWebBundlesResponse{
			Bundles: []*combinev1.PromotedWebBundle{{
				Promotion: promotion, Launch: manifest.Launch, Visibility: "signed_in",
				ProjectName: "Antler Dash", TeamId: "team_moose", TeamDisplayName: "Moose Studio",
			}},
			NextPageToken: "p2",
		},
		"combine/v1/list_web_bundle_builds_response.json": &combinev1.ListWebBundleBuildsResponse{
			Builds: []*combinev1.WebBundleBuild{
				{Receipt: receipt2},
				{Receipt: receipt, LiveChannels: []string{"live", "preview"}},
			},
			NextPageToken: "p2",
		},
		"flow/v1/work_item_gate.json": &flowv1.WorkItemGate{
			CanApprove: true, CanReject: true, ReleaseTarget: sampleTarget(0),
		},
		"flow/v1/work_item_gate_no_target.json": &flowv1.WorkItemGate{},
		"nexus/v1/job_finished_sink_receipt.json": &nexusv1.JobFinished{
			JobId: "job_41", Owner: "flow", State: "done", At: timestamppb.New(firedAt),
			SinkReceipt: &nexusv1.OutputSinkReceipt{Type: "blob-store", Ref: "upl_1", Digest: webBundleDigest},
		},
		"nexus/v1/job_output_sink.json": &nexusv1.JobOutputSink{
			Type: "blob-store", OutputNames: []string{"web"}, Target: "store_main/builds/app_1",
		},
	}
}

func TestWebBundleDigest(t *testing.T) {
	path := filepath.Join("..", "samples", "combine", "v1", "web_bundle_canonical.txt")
	canonical := webBundleCanonical(sampleManifest())
	if os.Getenv("UPDATE_SAMPLES") != "" {
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(canonical), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	want, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	if canonical != string(want) {
		t.Errorf("canonical form:\n got %q\nwant %q", canonical, want)
	}
	if got := sha256Hex(canonical); got != webBundleDigest {
		t.Errorf("digest = %s, want %s", got, webBundleDigest)
	}
	spec, err := os.ReadFile(filepath.Join("..", "proto", "workfort", "combine", "v1", "web_bundle.proto"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(spec), webBundleDigest) {
		t.Error("web_bundle.proto doesn't quote the sample digest")
	}
}

func TestWebBundleDigestCoverage(t *testing.T) {
	digest := func(edit func(*combinev1.WebBundleManifest)) string {
		m := sampleManifest()
		edit(m)
		return sha256Hex(webBundleCanonical(m))
	}
	if got := digest(func(m *combinev1.WebBundleManifest) { slices.Reverse(m.Files) }); got != webBundleDigest {
		t.Error("the order of files must not change the digest")
	}
	for name, edit := range map[string]func(*combinev1.WebBundleManifest){
		"path":          func(m *combinev1.WebBundleManifest) { m.Files[0].Path = "levels/x.json" },
		"sha256":        func(m *combinev1.WebBundleManifest) { m.Files[0].Sha256 = sha256Hex("x") },
		"size":          func(m *combinev1.WebBundleManifest) { m.Files[0].Size++ },
		"media type":    func(m *combinev1.WebBundleManifest) { m.Files[0].MediaType = "text/plain" },
		"entry point":   func(m *combinev1.WebBundleManifest) { m.Launch.EntryPoint = "index.wasm" },
		"title":         func(m *combinev1.WebBundleManifest) { m.Launch.Title += "!" },
		"no cover":      func(m *combinev1.WebBundleManifest) { m.Launch.Cover = "" },
		"control order": func(m *combinev1.WebBundleManifest) { slices.Reverse(m.Launch.Controls) },
	} {
		if digest(edit) == webBundleDigest {
			t.Errorf("%s must change the digest", name)
		}
	}
}

func TestWebBundlePresence(t *testing.T) {
	// 0 ("never promoted") is sent and stays distinct from a missing value.
	raw, err := wire.Marshal(sampleTarget(0))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(raw), `"expected_prior_revision":"0"`) {
		t.Errorf("prior revision 0 is lost: %s", raw)
	}
	var target combinev1.WebBundleReleaseTarget
	if err := wire.Unmarshal([]byte(`{"channel":"live"}`), &target); err != nil {
		t.Fatal(err)
	}
	if target.ExpectedPriorRevision != nil {
		t.Error("a missing prior revision must stay unset")
	}

	// No gate target and no receipt are unset, not empty messages.
	var gate flowv1.WorkItemGate
	if err := wire.Unmarshal([]byte(`{"can_approve":true}`), &gate); err != nil {
		t.Fatal(err)
	}
	if !gate.CanApprove || gate.CanReject || gate.ReleaseTarget != nil {
		t.Errorf("gate without target: %v", &gate)
	}
	var job nexusv1.JobFinished
	if err := wire.Unmarshal([]byte(`{"job_id":"job_1","state":"done"}`), &job); err != nil {
		t.Fatal(err)
	}
	if job.SinkReceipt != nil || job.ProtoReflect().Has(job.ProtoReflect().Descriptor().Fields().ByName("bundle_receipt")) {
		t.Error("a job without an output sink must have no receipt")
	}
	fields := job.ProtoReflect().Descriptor().Fields()
	for name, want := range map[string]int32{"sink_receipt": 11, "bundle_receipt": 20} {
		if n := fields.ByName(protoreflect.Name(name)).Number(); int32(n) != want {
			t.Errorf("%s is field %d, want %d", name, n, want)
		}
	}
}

func TestWebBundleVisibilityAndListDefaults(t *testing.T) {
	// A list request from an older client never means all projects.
	var req combinev1.ListPromotedWebBundlesRequest
	if err := wire.Unmarshal([]byte(`{"channel":"live"}`), &req); err != nil {
		t.Fatal(err)
	}
	if req.AllProjects || len(req.ProjectIds) != 0 || len(req.TeamIds) != 0 {
		t.Errorf("missing list fields must stay off: %v", &req)
	}

	// The setting is an open string: an unknown value survives, and a missing
	// one is empty, which readers take as "team".
	var v combinev1.WebBundleVisibility
	if err := wire.Unmarshal([]byte(`{"visibility":"later"}`), &v); err != nil {
		t.Fatal(err)
	}
	if v.Visibility != "later" || v.CanChange || v.UpdatedBy != nil || v.UpdatedAt != nil {
		t.Errorf("visibility: %v", &v)
	}
	var entry combinev1.PromotedWebBundle
	if err := wire.Unmarshal([]byte(`{}`), &entry); err != nil {
		t.Fatal(err)
	}
	if entry.Visibility != "" {
		t.Errorf("missing visibility = %q", entry.Visibility)
	}

	var refused combinev1.WebBundleError
	if err := wire.Unmarshal([]byte(`{"code":"job_conflict"}`), &refused); err != nil {
		t.Fatal(err)
	}
	if refused.ExistingReceipt != nil {
		t.Error("a missing receipt must stay unset")
	}
}

func TestWebBundleChannelKind(t *testing.T) {
	const unspecified = combinev1.WebBundleChannelKind_WEB_BUNDLE_CHANNEL_KIND_UNSPECIFIED

	// A missing kind and a kind added later both read as unspecified, which
	// readers take as test and Combine takes as "leave it as it is".
	for _, body := range []string{`{"channel":"live"}`, `{"channel":"live","kind":"WEB_BUNDLE_CHANNEL_KIND_LATER"}`} {
		var promotion combinev1.WebBundlePromotion
		var setting combinev1.WebBundleVisibility
		var set combinev1.SetWebBundleVisibilityRequest
		for _, msg := range []proto.Message{&promotion, &setting, &set} {
			if err := wire.Unmarshal([]byte(body), msg); err != nil {
				t.Fatalf("%s: %v", body, err)
			}
		}
		if promotion.Kind != unspecified || setting.Kind != unspecified || set.Kind != unspecified {
			t.Errorf("%s: kinds %v, %v, %v", body, promotion.Kind, setting.Kind, set.Kind)
		}
	}

	// An unspecified kind isn't sent.
	raw, err := wire.Marshal(&combinev1.SetWebBundleVisibilityRequest{Channel: "live", Visibility: "team"})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(raw), "kind") {
		t.Errorf("unspecified kind is sent: %s", raw)
	}
}

// TestNexusUsesCombineOnlyForLegacyReceipt keeps workfort.nexus.v1 generic:
// the deprecated JobFinished.bundle_receipt is the only declaration allowed to
// use a workfort.combine.v1 type, and the legacy fields stay deprecated.
func TestNexusUsesCombineOnlyForLegacyReceipt(t *testing.T) {
	_ = nexusv1.File_workfort_nexus_v1_job_proto // registers the package
	var files []protoreflect.FileDescriptor
	protoregistry.GlobalFiles.RangeFilesByPackage("workfort.nexus.v1", func(fd protoreflect.FileDescriptor) bool {
		files = append(files, fd)
		return true
	})
	if len(files) == 0 {
		t.Fatal("no workfort.nexus.v1 files registered")
	}
	var visit func(protoreflect.MessageDescriptor)
	visit = func(m protoreflect.MessageDescriptor) {
		for i := range m.Fields().Len() {
			f := m.Fields().Get(i)
			if f.Message() == nil || !strings.HasPrefix(string(f.Message().FullName()), "workfort.combine.") {
				continue
			}
			if f.FullName() != "workfort.nexus.v1.JobFinished.bundle_receipt" {
				t.Errorf("%s uses %s; workfort.nexus.v1 must not use workfort.combine.v1 types", f.FullName(), f.Message().FullName())
			}
		}
		for i := range m.Messages().Len() {
			visit(m.Messages().Get(i))
		}
	}
	for _, fd := range files {
		for i := range fd.Messages().Len() {
			visit(fd.Messages().Get(i))
		}
	}
	for _, f := range []protoreflect.FieldDescriptor{
		(&nexusv1.JobFinished{}).ProtoReflect().Descriptor().Fields().ByName("bundle_receipt"),
		(&nexusv1.JobOutputSink{}).ProtoReflect().Descriptor().Fields().ByName("project_id"),
		(&nexusv1.JobOutputSink{}).ProtoReflect().Descriptor().Fields().ByName("game_id"),
	} {
		if !f.Options().(*descriptorpb.FieldOptions).GetDeprecated() {
			t.Errorf("%s must stay deprecated", f.FullName())
		}
	}
}

func TestCombineDoesNotImportNexus(t *testing.T) {
	imports := combinev1.File_workfort_combine_v1_web_bundle_proto.Imports()
	for i := range imports.Len() {
		if strings.HasPrefix(imports.Get(i).Path(), "workfort/nexus/") {
			t.Errorf("workfort.combine.v1 imports %s", imports.Get(i).Path())
		}
	}
}
