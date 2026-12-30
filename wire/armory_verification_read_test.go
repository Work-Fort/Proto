package wire_test

import (
	"cmp"
	"encoding/base64"
	"encoding/json"
	"maps"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
	"github.com/Work-Fort/Proto/wire"
)

type attemptBinding struct {
	RunID     string `json:"run_id"`
	AttemptID string `json:"attempt_id"`
}

// evidenceBinding is an object that the trusted coordinator bound to an attempt.
type evidenceBinding struct {
	attemptBinding
	EvidenceID string `json:"evidence_id"`
	Store      string `json:"store"`
	Key        string `json:"key"`
	Digest     string `json:"digest"`
	SizeBytes  uint64 `json:"size_bytes,string"`
	MediaType  string `json:"media_type"`
}

// storedVerification is a stored result with what Armory takes from its report.
type storedVerification struct {
	attemptBinding
	ID                     string                           `json:"id"`
	SubmissionID           string                           `json:"submission_id"`
	SubmissionRevisionID   string                           `json:"submission_revision_id"`
	Revision               uint32                           `json:"revision"`
	ReportType             string                           `json:"report_type"`
	ReportDigest           string                           `json:"report_digest"`
	ReportText             string                           `json:"report_text"`
	Outcome                string                           `json:"outcome"`
	ShellChannel           string                           `json:"shell_channel"`
	ShellVersion           string                           `json:"shell_version"`
	ShellDigest            string                           `json:"shell_digest"`
	SuiteVersion           string                           `json:"suite_version"`
	SuiteDigest            string                           `json:"suite_digest"`
	Platform               string                           `json:"platform"`
	PlatformManifestDigest string                           `json:"platform_manifest_digest"`
	JourneysDigest         string                           `json:"journeys_digest"`
	FixturesDigest         string                           `json:"fixtures_digest"`
	CreatedAt              string                           `json:"created_at"`
	MissingCoverage        []struct{ Check, Detail string } `json:"missing_coverage"`
	Findings               []string                         `json:"findings"`
	SharedPackages         []struct {
		Name   string
		Loaded []string
	} `json:"shared_packages"`
}

type readApp struct {
	ID                  string
	Owner               uint64
	Status              string
	PublishedRevisionID string `json:"published_revision_id"`
}

type readSubmission struct {
	ID        string
	AppID     string `json:"app_id"`
	Submitter uint64
	Status    string
	Revision  uint32
}

type readStep struct {
	ID         string
	Now        time.Time
	Caller     *uint64
	Method     string
	Path       string
	Origin     string
	Credential string
	Body       string

	Status       int
	Code         string
	CacheControl string `json:"cache_control"`
	Response     json.RawMessage

	View          string
	SubmissionID  string `json:"submission_id"`
	Verifications []string
	Transfer      *struct {
		AppID string `json:"app_id"`
		Owner uint64
	}
	Follow string
	Works  bool
}

type readVectors struct {
	ReportTexts map[string]string `json:"report_texts"`
	BaseRecord  json.RawMessage   `json:"base_record"`
	Requests    []struct {
		ID, Type string
		Body     json.RawMessage
	}
	Reads struct {
		State struct {
			Origin       string
			DefaultLimit uint32 `json:"default_limit"`
			Admins       []uint64
			Blocked      []uint64
			Apps         []*readApp
			Submissions  []readSubmission
			Records      []json.RawMessage
			Bindings     []evidenceBinding
		}
		Steps []readStep
	}
	Comparisons []struct {
		ID            string
		Revision      uint32
		Platforms     []string
		Records       []json.RawMessage
		Verifications []string
		Comparisons   []struct{ Candidate, Baseline, Result string }
		Warnings      []struct{ Code, Platform string }
		Review        json.RawMessage
	}
	Regressions struct {
		Apps    []readApp
		Records []json.RawMessage
		Queries []struct {
			ID, Query string
			Response  json.RawMessage
		}
	}
	Catalog struct {
		PublishedRevisionID string `json:"published_revision_id"`
		Version             int
		Suites              []struct {
			Digest         string
			SharedPackages []string `json:"shared_packages"`
		}
		SemanticVersions struct{ Valid, Invalid []string } `json:"semantic_versions"`
		Steps            []struct {
			ID      string
			Record  json.RawMessage
			Retry   string
			Publish *struct {
				RevisionID string `json:"revision_id"`
			}
			Delist       bool
			Verification json.RawMessage
			Version      int
		}
	}
	Manifests struct {
		ManifestText   string `json:"manifest_text"`
		ManifestDigest string `json:"manifest_digest"`
		Published      json.RawMessage
		Inputs         []struct {
			ID, Request string
			App         json.RawMessage
			Status      int
			Code        string
		}
	}
	ScopeCatalog struct{ With, Without json.RawMessage } `json:"scope_catalog"`
}

func loadReadVectors(t *testing.T) readVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_verification_read_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v readVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Reads.Steps) == 0 || len(v.Comparisons) == 0 || len(v.Regressions.Queries) == 0 ||
		len(v.Catalog.Steps) == 0 || len(v.Manifests.Inputs) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// records are base_record with the members of each raw record.
func (v readVectors) records(t *testing.T, raw ...json.RawMessage) []storedVerification {
	t.Helper()
	var out []storedVerification
	for _, r := range raw {
		doc := map[string]any{}
		if json.Unmarshal(v.BaseRecord, &doc) != nil || json.Unmarshal(r, &doc) != nil {
			t.Fatalf("bad record %s", r)
		}
		b, err := json.Marshal(doc)
		if err != nil {
			t.Fatal(err)
		}
		var rec storedVerification
		if err := json.Unmarshal(b, &rec); err != nil {
			t.Fatal(err)
		}
		out = append(out, rec)
	}
	return out
}

func parseTime(s string) time.Time {
	at, err := time.Parse(time.RFC3339Nano, s)
	if err != nil {
		panic(err)
	}
	return at
}

// latestFirst is "Order" in verification.proto.
func latestFirst(a, b storedVerification) int {
	return cmp.Or(parseTime(b.CreatedAt).Compare(parseTime(a.CreatedAt)), cmp.Compare(b.ID, a.ID))
}

func filter(records []storedVerification, keep func(storedVerification) bool) []storedVerification {
	var out []storedVerification
	for _, r := range records {
		if keep(r) {
			out = append(out, r)
		}
	}
	slices.SortFunc(out, latestFirst)
	return out
}

// latestPerPlatform has the latest record for each platform manifest and channel, in
// the order of Submission.verifications.
func latestPerPlatform(records []storedVerification) []storedVerification {
	key := func(r storedVerification) [3]string {
		return [3]string{r.Platform, r.PlatformManifestDigest, r.ShellChannel}
	}
	seen := map[[3]string]bool{}
	out := filter(records, func(storedVerification) bool { return true })
	out = slices.DeleteFunc(out, func(r storedVerification) bool {
		old := seen[key(r)]
		seen[key(r)] = true
		return old
	})
	slices.SortFunc(out, func(a, b storedVerification) int {
		x, y := key(a), key(b)
		return slices.Compare(x[:], y[:])
	})
	return out
}

func record(r storedVerification) *armoryv1.VerificationRecord {
	return &armoryv1.VerificationRecord{
		Id: r.ID, SubmissionId: r.SubmissionID, Revision: r.Revision, RunId: r.RunID, AttemptId: r.AttemptID,
		ReportType: r.ReportType, ReportDigest: r.ReportDigest, Outcome: r.Outcome, ShellChannel: r.ShellChannel,
		CreatedAt: r.CreatedAt,
	}
}

func summary(r storedVerification) *armoryv1.VerificationSummary {
	checks := map[string]bool{}
	for _, m := range r.MissingCoverage {
		checks[m.Check] = true
	}
	s := &armoryv1.VerificationSummary{
		Id: r.ID, Revision: r.Revision, Outcome: r.Outcome, ShellChannel: r.ShellChannel,
		ShellVersion: r.ShellVersion, ShellDigest: r.ShellDigest, SuiteVersion: r.SuiteVersion, SuiteDigest: r.SuiteDigest,
		Platform: r.Platform, PlatformManifestDigest: r.PlatformManifestDigest,
		MissingCoverageChecks: slices.Sorted(maps.Keys(checks)), CreatedAt: r.CreatedAt,
	}
	for _, kind := range r.Findings {
		switch kind {
		case "REPEATABLE_FAILURE":
			s.RepeatableFailureCount++
		case "VERSION_WARNING", "COMPONENT_DIAGNOSTIC":
			s.WarningCount++
		}
	}
	return s
}

// compare is the comparison of a candidate record with its baseline among all records.
func compare(candidate storedVerification, all []storedVerification) *armoryv1.VerificationComparison {
	inputs := func(r storedVerification) [6]string {
		return [6]string{r.SubmissionRevisionID, r.Platform, r.PlatformManifestDigest, r.SuiteDigest, r.JourneysDigest, r.FixturesDigest}
	}
	c := &armoryv1.VerificationComparison{Candidate: summary(candidate), Result: "not_compared"}
	baselines := filter(all, func(r storedVerification) bool {
		return r.ShellChannel == "stable" && inputs(r) == inputs(candidate)
	})
	if len(baselines) == 0 {
		return c
	}
	c.Baseline = summary(baselines[0])
	switch {
	case c.Baseline.Outcome != "passed":
		c.Result = "baseline_not_passed"
	case candidate.Outcome == "passed":
		c.Result = "unchanged"
	case candidate.Outcome == "failed":
		c.Result = "passed_to_failed"
	default:
		c.Result = "passed_to_inconclusive"
	}
	return c
}

func isRegression(c *armoryv1.VerificationComparison) bool {
	return c.Result == "passed_to_failed" || c.Result == "passed_to_inconclusive"
}

func ids(records []storedVerification) []string {
	out := []string{}
	for _, r := range records {
		out = append(out, r.ID)
	}
	return out
}

// verificationReads is Armory's side of "Reading results".
type verificationReads struct {
	readVectors
	stored []storedVerification
}

func (a *verificationReads) submission(id string) *readSubmission {
	for i, s := range a.Reads.State.Submissions {
		if s.ID == id {
			return &a.Reads.State.Submissions[i]
		}
	}
	return nil
}

func (a *verificationReads) mayRead(caller uint64, s *readSubmission) bool {
	if s == nil {
		return false
	}
	owner := s.Submitter
	if s.Status == "approved" {
		owner = 0
		for _, app := range a.Reads.State.Apps {
			if app.ID == s.AppID {
				owner = app.Owner
			}
		}
	}
	return caller == owner || slices.Contains(a.Reads.State.Admins, caller)
}

// view is Submission.verifications in a response to the caller, on any route.
func (a *verificationReads) view(caller uint64, id string) []storedVerification {
	s := a.submission(id)
	if !a.mayRead(caller, s) {
		return nil
	}
	return latestPerPlatform(filter(a.stored, func(r storedVerification) bool {
		return r.SubmissionID == id && r.Revision == s.Revision
	}))
}

// positive reads an optional positive integer of a query.
func positive(q url.Values, name string, absent uint32) (uint32, bool) {
	if !q.Has(name) {
		return absent, true
	}
	n, err := strconv.ParseUint(q.Get(name), 10, 32)
	return uint32(n), err == nil && n > 0
}

func pageOf[T any](items []T, page, limit uint32) []T {
	from := min(uint64(page-1)*uint64(limit), uint64(len(items)))
	return items[from:min(from+uint64(limit), uint64(len(items)))]
}

var (
	listPath     = regexp.MustCompile(`^/api/v1/(?:admin/)?submissions/([^/]+)/verifications$`)
	detailPath   = regexp.MustCompile(`^/api/v1/verifications/([^/]+)$`)
	evidencePath = regexp.MustCompile(`^/api/v1/verifications/([^/]+)/evidence/([^/]+)/url$`)
)

func (a *verificationReads) answer(s readStep) (int, string, proto.Message) {
	state := a.Reads.State
	u, err := url.Parse(s.Path)
	if err != nil {
		panic(err)
	}
	q := u.Query()
	evidence := evidencePath.FindStringSubmatch(u.Path)
	if want := map[bool]string{true: "POST", false: "GET"}[evidence != nil]; s.Method != want {
		return 405, "method_not_allowed", nil
	}
	if s.Method == "POST" && s.Origin != state.Origin {
		return 403, "origin_mismatch", nil
	}
	if s.Caller == nil {
		return 401, "unauthenticated", nil
	}
	admin := slices.Contains(state.Admins, *s.Caller)
	if strings.HasPrefix(u.Path, "/api/v1/admin/") {
		if !admin {
			return 403, "not_admin", nil
		}
	} else if slices.Contains(state.Blocked, *s.Caller) {
		return 403, "blocked", nil
	}

	if m := listPath.FindStringSubmatch(u.Path); m != nil {
		revision, ok1 := positive(q, "revision", 0)
		page, ok2 := positive(q, "page", 1)
		limit, ok3 := positive(q, "limit", state.DefaultLimit)
		channel := q.Get("shell_channel")
		if !ok1 || !ok2 || !ok3 || q.Has("shell_channel") && channel != "stable" && channel != "candidate" {
			return 400, "invalid_query", nil
		}
		if !a.mayRead(*s.Caller, a.submission(m[1])) {
			return 404, "not_found", nil
		}
		found := filter(a.stored, func(r storedVerification) bool {
			return r.SubmissionID == m[1] && (revision == 0 || r.Revision == revision) && (channel == "" || r.ShellChannel == channel)
		})
		response := &armoryv1.ListVerificationsResponse{Total: uint32(len(found)), Page: page, Limit: limit}
		for _, r := range pageOf(found, page, limit) {
			response.Items = append(response.Items, record(r))
		}
		return 200, "", response
	}

	if evidence != nil && u.RawQuery != "" {
		return 400, "invalid_query", nil
	}
	if evidence != nil && s.Body != "" {
		return 422, "invalid_request", nil
	}
	m := evidence
	if m == nil {
		m = detailPath.FindStringSubmatch(u.Path)
	}
	if m == nil {
		return 404, "not_found", nil
	}
	i := slices.IndexFunc(a.stored, func(r storedVerification) bool { return r.ID == m[1] })
	if i < 0 || !a.mayRead(*s.Caller, a.submission(a.stored[i].SubmissionID)) {
		return 404, "not_found", nil
	}
	r := a.stored[i]
	report := []byte(a.ReportTexts[r.ReportText])
	if len(report) == 0 || sha256Digest(report) != r.ReportDigest {
		return 500, "report_corrupt", nil
	}
	if evidence == nil {
		return 200, "", &armoryv1.GetVerificationResponse{Verification: record(r), Report: report}
	}
	inReport := parseReport(report).GetEvidence()
	j := slices.IndexFunc(inReport, func(e *scopev1.VerificationEvidence) bool { return e.GetId() == m[2] })
	if j < 0 {
		return 404, "not_found", nil
	}
	e := inReport[j].GetObject()
	if !slices.Contains(state.Bindings, evidenceBinding{
		attemptBinding: r.attemptBinding, EvidenceID: m[2],
		Store: e.GetStore(), Key: e.GetKey(), Digest: e.GetDigest(), SizeBytes: e.GetSizeBytes(), MediaType: e.GetMediaType(),
	}) {
		return 409, "evidence_unavailable", nil
	}
	expires := s.Now.Add(5 * time.Minute).Format(time.RFC3339)
	return 200, "", &armoryv1.EvidenceDownloadUrlResponse{
		Url:       "https://storage.example/" + e.GetStore() + "/" + e.GetKey() + "?expires=" + expires,
		ExpiresAt: expires, MediaType: e.GetMediaType(), SizeBytes: e.GetSizeBytes(), Digest: e.GetDigest(),
	}
}

func TestArmoryVerificationReadRequests(t *testing.T) {
	for _, r := range loadReadVectors(t).Requests {
		checkBinary(t, decodeStrict(t, "workfort.armory.v1."+r.Type, r.Body))
	}
}

func sameMessage(t *testing.T, id string, got proto.Message, want json.RawMessage) {
	t.Helper()
	msg := decodeStrict(t, string(got.ProtoReflect().Descriptor().FullName()), want)
	checkBinary(t, msg)
	if !proto.Equal(got, msg) {
		t.Errorf("%s:\n got %v\nwant %v", id, got, msg)
	}
}

func TestArmoryVerificationReads(t *testing.T) {
	v := loadReadVectors(t)
	armory := &verificationReads{readVectors: v, stored: v.records(t, v.Reads.State.Records...)}
	links := map[string]*armoryv1.EvidenceDownloadUrlResponse{}
	for _, s := range v.Reads.Steps {
		switch {
		case s.Transfer != nil:
			for _, app := range v.Reads.State.Apps {
				if app.ID == s.Transfer.AppID {
					app.Owner = s.Transfer.Owner
				}
			}
			continue
		case s.Follow != "":
			if got := s.Now.Before(parseTime(links[s.Follow].GetExpiresAt())); got != s.Works {
				t.Errorf("%s: works %v", s.ID, got)
			}
			continue
		case s.View != "":
			if got := ids(armory.view(*s.Caller, s.SubmissionID)); !slices.Equal(got, s.Verifications) {
				t.Errorf("%s: %v, want %v", s.ID, got, s.Verifications)
			}
			continue
		}
		if s.CacheControl != "no-store" {
			t.Errorf("%s: Cache-Control %q", s.ID, s.CacheControl)
		}
		status, code, response := armory.answer(s)
		if status != s.Status || code != s.Code || (response != nil) != (s.Response != nil) {
			t.Errorf("%s: %d %q, want %d %q", s.ID, status, code, s.Status, s.Code)
			continue
		}
		if response == nil {
			continue
		}
		want := s.Response
		if _, ok := response.(*armoryv1.GetVerificationResponse); ok {
			doc := map[string]any{}
			if err := json.Unmarshal(want, &doc); err != nil {
				t.Fatal(err)
			}
			doc["report"] = base64.StdEncoding.EncodeToString([]byte(v.ReportTexts[doc["report_text"].(string)]))
			delete(doc, "report_text")
			want, _ = json.Marshal(doc)
		}
		sameMessage(t, s.ID, response, want)
		if link, ok := response.(*armoryv1.EvidenceDownloadUrlResponse); ok {
			links[s.ID] = link
		}
	}
}

// readDetail is what a client does with a GetVerificationResponse before it shows it.
func readDetail(trusted trustedSuites, r *armoryv1.GetVerificationResponse) bool {
	return r.GetVerification().GetReportType() == "workfort.scope.v1.MicrofrontendVerificationReport" &&
		len(r.GetReport()) > 0 && sha256Digest(r.GetReport()) == r.GetVerification().GetReportDigest() &&
		trusted.valid(parseReport(r.GetReport()))
}

func TestArmoryVerificationReportBytes(t *testing.T) {
	v := loadReadVectors(t)
	trusted := loadTrustedSuites(t, loadVerificationVectors(t))
	text := v.ReportTexts["noncanonical"]
	i := slices.IndexFunc(v.Reads.State.Records, func(r json.RawMessage) bool { return strings.Contains(string(r), `"noncanonical"`) })
	stored := v.records(t, v.Reads.State.Records[i])[0]

	body, err := wire.Marshal(&armoryv1.GetVerificationResponse{Verification: record(stored), Report: []byte(text)})
	if err != nil {
		t.Fatal(err)
	}
	var got armoryv1.GetVerificationResponse
	if err := wire.Unmarshal(body, &got); err != nil {
		t.Fatal(err)
	}
	if string(got.GetReport()) != text {
		t.Error("the report changed")
	}
	if !readDetail(trusted, &got) {
		t.Error("the report is refused")
	}
	// What is stored about the report is what it says.
	r := parseReport(got.GetReport())
	if r.GetRun().GetRunId() != stored.RunID || r.GetTarget().GetRevision() != stored.Revision ||
		r.GetVerifier().GetSuiteDigest() != stored.SuiteDigest ||
		r.GetSubject().GetImage().GetPlatformManifestDigest() != stored.PlatformManifestDigest {
		t.Error("the record doesn't fit the report")
	}

	again, err := protojson.Marshal(r)
	if err != nil {
		t.Fatal(err)
	}
	for name, bad := range map[string][]byte{
		"written again": again, "one digit": []byte(v.ReportTexts["corrupt"]), "empty": {}, "absent": nil,
	} {
		if readDetail(trusted, &armoryv1.GetVerificationResponse{Verification: record(stored), Report: bad}) {
			t.Errorf("%s: a report with another digest is taken", name)
		}
	}
	got.Verification.ReportType = "workfort.scope.v2.Later"
	if readDetail(trusted, &got) {
		t.Error("an unknown type is taken")
	}
}

func TestArmoryVerificationComparisons(t *testing.T) {
	v := loadReadVectors(t)
	for _, c := range v.Comparisons {
		t.Run(c.ID, func(t *testing.T) {
			current := filter(v.records(t, c.Records...), func(r storedVerification) bool { return r.Revision == c.Revision })
			latest := latestPerPlatform(current)
			if got := ids(latest); !slices.Equal(got, c.Verifications) {
				t.Errorf("verifications %v, want %v", got, c.Verifications)
			}
			review := &armoryv1.AdminSubmissionReview{Submission: &armoryv1.Submission{}}
			warnings := []string{}
			for _, p := range c.Platforms {
				if !slices.ContainsFunc(latest, func(r storedVerification) bool { return r.ShellChannel == "stable" && r.Platform == p }) {
					warnings = append(warnings, "verification_missing "+p)
				}
			}
			for _, r := range latest {
				review.Submission.Verifications = append(review.Submission.Verifications, summary(r))
				if r.ShellChannel == "candidate" {
					comparison := compare(r, current)
					review.VerificationComparisons = append(review.VerificationComparisons, comparison)
					if isRegression(comparison) {
						warnings = append(warnings, "candidate_regression "+r.Platform)
					}
				} else if r.Outcome == "failed" {
					warnings = append(warnings, "verification_failed "+r.Platform)
				} else if r.Outcome != "passed" {
					warnings = append(warnings, "verification_inconclusive "+r.Platform)
				}
			}
			want := []string{}
			for _, w := range c.Warnings {
				want = append(want, w.Code+" "+w.Platform)
			}
			slices.Sort(want)
			slices.Sort(warnings)
			if !slices.Equal(warnings, want) {
				t.Errorf("warnings %v, want %v", warnings, want)
			}
			if len(review.VerificationComparisons) != len(c.Comparisons) {
				t.Fatalf("%d comparisons, want %d", len(review.VerificationComparisons), len(c.Comparisons))
			}
			for i, w := range c.Comparisons {
				got := review.VerificationComparisons[i]
				if got.GetCandidate().GetId() != w.Candidate || got.GetBaseline().GetId() != w.Baseline || got.GetResult() != w.Result ||
					(got.Baseline == nil) != (got.Result == "not_compared") {
					t.Errorf("comparison %v, want %v", got, w)
				}
			}
			if c.Review != nil {
				sameMessage(t, c.ID, review, c.Review)
			}
		})
	}
}

func TestArmoryCandidateRegressions(t *testing.T) {
	v := loadReadVectors(t)
	all := v.records(t, v.Regressions.Records...)
	for _, x := range v.Regressions.Queries {
		t.Run(x.ID, func(t *testing.T) {
			q, err := url.ParseQuery(x.Query)
			if err != nil {
				t.Fatal(err)
			}
			version := q.Get("shell_version")
			response := &armoryv1.ListCandidateRegressionsResponse{}
			response.Page, _ = positive(q, "page", 1)
			response.Limit, _ = positive(q, "limit", v.Reads.State.DefaultLimit)
			apps := map[string]string{}
			var candidates []storedVerification
			for _, app := range v.Regressions.Apps {
				if app.Status != "published" {
					continue
				}
				apps[app.PublishedRevisionID] = app.ID
				candidates = append(candidates, latestPerPlatform(filter(all, func(r storedVerification) bool {
					return r.SubmissionRevisionID == app.PublishedRevisionID && r.ShellChannel == "candidate" &&
						(version == "" || r.ShellVersion == version)
				}))...)
			}
			slices.SortFunc(candidates, latestFirst)
			var rows []*armoryv1.CandidateRegression
			for _, r := range candidates {
				c := compare(r, all)
				if c.Result == "not_compared" {
					response.NotCompared++
				}
				if isRegression(c) {
					rows = append(rows, &armoryv1.CandidateRegression{
						AppId: apps[r.SubmissionRevisionID], SubmissionId: r.SubmissionID, Revision: r.Revision, Comparison: c,
					})
				}
			}
			response.Total = uint32(len(rows))
			response.Items = pageOf(rows, response.Page, response.Limit)
			sameMessage(t, x.ID, response, x.Response)
		})
	}
}

var (
	// SemVer 2.0.0.
	semverRE   = regexp.MustCompile(`^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$`)
	platformRE = regexp.MustCompile(`^[a-z0-9]+/[a-z0-9_]+(/[a-z0-9.]+)?$`)
)

// project is CatalogApp.verification for a published revision; nil if it is absent.
func project(all []storedVerification, revisionID string, suites map[string][]string) *armoryv1.CatalogVerificationCompatibility {
	latest := latestPerPlatform(filter(all, func(r storedVerification) bool {
		return r.SubmissionRevisionID == revisionID && r.ShellChannel == "stable"
	}))
	slices.SortStableFunc(latest, func(a, b storedVerification) int {
		return cmp.Or(cmp.Compare(a.Platform, b.Platform), latestFirst(a, b))
	})
	out := &armoryv1.CatalogVerificationCompatibility{}
	for _, r := range latest {
		if !platformRE.MatchString(r.Platform) || !semverRE.MatchString(r.ShellVersion) || !semverRE.MatchString(r.SuiteVersion) {
			continue
		}
		entry := &armoryv1.CatalogPlatformVerification{
			Platform: r.Platform, Outcome: r.Outcome, ShellVersion: r.ShellVersion, SuiteVersion: r.SuiteVersion, VerifiedAt: r.CreatedAt,
		}
		packages := map[[2]string]bool{}
		for _, p := range r.SharedPackages {
			for _, version := range p.Loaded {
				if slices.Contains(suites[r.SuiteDigest], p.Name) && semverRE.MatchString(version) {
					packages[[2]string{p.Name, version}] = true
				}
			}
		}
		for _, p := range slices.SortedFunc(maps.Keys(packages), func(a, b [2]string) int { return slices.Compare(a[:], b[:]) }) {
			entry.SharedPackages = append(entry.SharedPackages, &armoryv1.CatalogVerifiedPackage{Name: p[0], LoadedVersion: p[1]})
		}
		missing := map[string]bool{}
		for _, m := range r.MissingCoverage {
			if m.Check == "source" || m.Check == "journeys" || slices.Contains(suiteChecks, m.Check) {
				missing[m.Check] = true
			} else {
				missing["other"] = true
			}
		}
		entry.MissingCoverage = slices.Sorted(maps.Keys(missing))
		out.Platforms = append(out.Platforms, entry)
	}
	if len(out.Platforms) == 0 {
		return nil
	}
	return out
}

func TestArmoryCatalogSemanticVersions(t *testing.T) {
	versions := loadReadVectors(t).Catalog.SemanticVersions
	if len(versions.Valid) == 0 || len(versions.Invalid) == 0 {
		t.Fatal("no vectors")
	}
	for _, x := range versions.Valid {
		if !semverRE.MatchString(x) {
			t.Errorf("%q is refused", x)
		}
	}
	for _, x := range versions.Invalid {
		if semverRE.MatchString(x) {
			t.Errorf("%q is taken", x)
		}
	}
}

func TestArmoryCatalogVerification(t *testing.T) {
	v := loadReadVectors(t)
	suites := map[string][]string{}
	for _, s := range v.Catalog.Suites {
		suites[s.Digest] = s.SharedPackages
	}
	published, version := v.Catalog.PublishedRevisionID, v.Catalog.Version
	var all []storedVerification
	var current *armoryv1.CatalogVerificationCompatibility
	projection := func() *armoryv1.CatalogVerificationCompatibility {
		if published == "" {
			return nil
		}
		return project(all, published, suites)
	}
	for _, s := range v.Catalog.Steps {
		switch {
		case s.Publish != nil:
			published = s.Publish.RevisionID
			version++
		case s.Delist:
			published = ""
			version++
		case s.Retry != "":
			if !slices.Contains(ids(all), s.Retry) {
				t.Fatalf("%s: no record %s", s.ID, s.Retry)
			}
		default:
			all = append(all, v.records(t, s.Record)...)
			if !proto.Equal(projection(), current) {
				version++
			}
		}
		current = projection()
		if version != s.Version {
			t.Errorf("%s: version %d, want %d", s.ID, version, s.Version)
		}
		if absent := string(s.Verification) == "null"; absent || current == nil {
			if !absent || current != nil {
				t.Errorf("%s: %v, want %s", s.ID, current, s.Verification)
			}
			continue
		}
		sameMessage(t, s.ID, current, s.Verification)
		// Nothing private is in it, in any member.
		for _, r := range all {
			private := []string{
				r.ID, r.SubmissionID, r.SubmissionRevisionID, r.RunID, r.AttemptID, r.ReportDigest, r.ShellDigest,
				r.SuiteDigest, r.PlatformManifestDigest, r.JourneysDigest, r.FixturesDigest,
			}
			for _, m := range r.MissingCoverage {
				private = append(private, m.Detail)
			}
			for _, x := range private {
				if strings.Contains(string(s.Verification), x) {
					t.Errorf("%s: %q is public", s.ID, x)
				}
			}
		}
	}
}

// The catalog's types have only the public facts. A field is added here only after a
// review of what it makes public.
func TestArmoryCatalogVerificationFields(t *testing.T) {
	for _, x := range []struct {
		msg  proto.Message
		want []string
	}{
		{&armoryv1.CatalogVerificationCompatibility{}, []string{"platforms"}},
		{&armoryv1.CatalogPlatformVerification{}, []string{
			"platform", "outcome", "shell_version", "suite_version", "shared_packages", "missing_coverage", "verified_at",
		}},
		{&armoryv1.CatalogVerifiedPackage{}, []string{"name", "loaded_version"}},
		// Nothing but the IDs in the path: no store, key or URL.
		{&armoryv1.CreateEvidenceDownloadUrlRequest{}, []string{"verification_id", "evidence_id"}},
	} {
		var got []string
		fields := x.msg.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			got = append(got, string(fields.Get(i).Name()))
		}
		if !slices.Equal(got, x.want) {
			t.Errorf("%T: %v, want %v", x.msg, got, x.want)
		}
	}
}

func TestArmoryManifestInput(t *testing.T) {
	m := loadReadVectors(t).Manifests
	if got := sha256Digest([]byte(m.ManifestText)); got != m.ManifestDigest {
		t.Errorf("digest %s, want %s", got, m.ManifestDigest)
	}
	var manifest armoryv1.CatalogApp
	if err := protojson.Unmarshal([]byte(m.ManifestText), &manifest); err != nil {
		t.Fatal(err)
	}
	if manifest.Verification != nil {
		t.Error("the stored manifest has a verification")
	}
	// What is published is the stored manifest and the verification beside it.
	published := decodeStrict(t, "workfort.armory.v1.CatalogApp", m.Published).(*armoryv1.CatalogApp)
	checkBinary(t, published)
	if published.Verification == nil {
		t.Error("no verification")
	}
	published.Verification = nil
	if !proto.Equal(published, &manifest) {
		t.Error("the published app differs from the manifest in more than the verification")
	}
	for _, x := range m.Inputs {
		// The key is what counts, so look at the JSON: ProtoJSON reads null as absent.
		var raw map[string]json.RawMessage
		if err := json.Unmarshal(x.App, &raw); err != nil {
			t.Fatal(err)
		}
		status, code := 201, ""
		if _, ok := raw["verification"]; ok {
			status, code = 422, "invalid_manifest"
		}
		if status != x.Status || code != x.Code {
			t.Errorf("%s: %d %q, want %d %q", x.ID, status, code, x.Status, x.Code)
		}
		body, err := json.Marshal(map[string]json.RawMessage{"app": x.App})
		if err != nil {
			t.Fatal(err)
		}
		var msg proto.Message = &armoryv1.CreateSubmissionRequest{}
		if x.Request == "UpdateSubmissionRequest" {
			msg = &armoryv1.UpdateSubmissionRequest{}
		}
		if err := protojson.Unmarshal(body, msg); err != nil {
			t.Errorf("%s: %v", x.ID, err)
		}
	}
}

// A reader that doesn't know the new field, such as today's Scope, reads the same apps.
func TestArmoryCatalogWithVerificationForOldReaders(t *testing.T) {
	c := loadReadVectors(t).ScopeCatalog
	with := decodeStrict(t, "workfort.armory.v1.Catalog", c.With).(*armoryv1.Catalog)
	without := decodeStrict(t, "workfort.armory.v1.Catalog", c.Without).(*armoryv1.Catalog)
	if with.Apps[0].Verification == nil || without.Apps[0].Verification != nil {
		t.Fatal("bad vector")
	}
	// Scope copies the members that it knows.
	known := func(raw json.RawMessage) (apps []map[string]any) {
		var doc struct{ Apps []map[string]any }
		if err := json.Unmarshal(raw, &doc); err != nil {
			t.Fatal(err)
		}
		for _, app := range doc.Apps {
			kept := map[string]any{}
			for _, key := range []string{
				"id", "name", "label", "version", "tagline", "description", "category", "author", "license", "repo_url",
				"docs_url", "icon_url", "min_voidable_ui", "min_scope_version", "commands", "container",
			} {
				kept[key] = app[key]
			}
			apps = append(apps, kept)
		}
		return apps
	}
	if !reflect.DeepEqual(known(c.With), known(c.Without)) {
		t.Error("an old reader sees another app")
	}
	with.Apps[0].Verification = nil
	if !proto.Equal(with, without) {
		t.Error("the catalogs differ in more than the new field")
	}
}
