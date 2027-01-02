package wire_test

import (
	"bytes"
	"cmp"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
	"unicode"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
	scopev1 "github.com/Work-Fort/Proto/gen/go/workfort/scope/v1"
)

type verificationFile struct{ Path, Content string }

type verificationSubmission struct {
	ID       string
	Revision uint32
	Status   string
	Image    string
	Manifest string
}

type verificationVectors struct {
	FileSets []struct {
		ID     string
		Files  []verificationFile
		Digest *string
	} `json:"file_sets"`
	Requests []struct {
		ID   string
		Body json.RawMessage
	}
	Suites []struct {
		ID    string
		Valid bool
		Suite json.RawMessage
	}
	BaseReport json.RawMessage `json:"base_report"`
	Reports    []struct {
		ID      string
		Valid   bool
		Outcome *string
		Changes []struct {
			Path  []any
			Value json.RawMessage
		}
	}
	ReportTexts map[string]string `json:"report_texts"`
	Ingest      struct {
		Submissions []verificationSubmission
		Steps       []struct {
			ID         string
			Submission *verificationSubmission
			ReportText string `json:"report_text"`
			// Changes to the bytes of the text.
			ReportInsert *struct{ After, Hex string } `json:"report_insert"`
			ReportSize   int                          `json:"report_size"`
			Request      map[string]any
			Status       int
			Code         string
			Record       json.RawMessage
		}
	}
}

func loadVerificationVectors(t *testing.T) verificationVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/scope_microfrontend_verification.json")
	if err != nil {
		t.Fatal(err)
	}
	var v verificationVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.FileSets) == 0 || len(v.Requests) == 0 || len(v.Suites) == 0 || len(v.Reports) == 0 || len(v.Ingest.Steps) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// changed is doc with value set at path, or the member removed if value is nil.
func changed(t *testing.T, doc any, path []any, value json.RawMessage) any {
	t.Helper()
	if len(path) == 0 {
		var v any
		if err := json.Unmarshal(value, &v); err != nil {
			t.Fatal(err)
		}
		return v
	}
	remove := len(path) == 1 && value == nil
	switch d := doc.(type) {
	case map[string]any:
		key := path[0].(string)
		if _, ok := d[key]; !ok && (remove || len(path) > 1) {
			t.Fatalf("no member %q", key)
		}
		if remove {
			delete(d, key)
		} else {
			d[key] = changed(t, d[key], path[1:], value)
		}
		return d
	case []any:
		i := int(path[0].(float64))
		if remove {
			return slices.Delete(d, i, i+1)
		}
		if i == len(d) {
			d = append(d, nil)
		}
		d[i] = changed(t, d[i], path[1:], value)
		return d
	}
	t.Fatalf("no path %v", path)
	return nil
}

func sha256Digest(b []byte) string {
	sum := sha256.Sum256(b)
	return "sha256:" + hex.EncodeToString(sum[:])
}

var sha256DigestRE = regexp.MustCompile(`^sha256:[0-9a-f]{64}$`)

// relativePath is the form of a path in "Digests".
func relativePath(p string) bool {
	if strings.Contains(p, `\`) || strings.ContainsFunc(p, unicode.IsControl) {
		return false
	}
	for s := range strings.SplitSeq(p, "/") {
		if s == "" || s == "." || s == ".." {
			return false
		}
	}
	return true
}

// fileSetDigest is the digest of a set of files; "" if it has none.
func fileSetDigest(files []verificationFile) string {
	files = slices.Clone(files)
	slices.SortFunc(files, func(a, b verificationFile) int { return cmp.Compare(a.Path, b.Path) })
	var lines strings.Builder
	for i, f := range files {
		if !relativePath(f.Path) || i > 0 && files[i-1].Path == f.Path {
			return ""
		}
		lines.WriteString(strings.TrimPrefix(sha256Digest([]byte(f.Content)), "sha256:") + "  " + f.Path + "\n")
	}
	if len(files) == 0 {
		return ""
	}
	return sha256Digest([]byte(lines.String()))
}

// knownEnums reports whether every enum value in m, at any level, is defined.
func knownEnums(m protoreflect.Message) bool {
	ok := true
	m.Range(func(fd protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		check := func(v protoreflect.Value) {
			switch {
			case fd.Enum() != nil:
				ok = ok && fd.Enum().Values().ByNumber(v.Enum()) != nil
			case fd.Message() != nil:
				ok = ok && knownEnums(v.Message())
			}
		}
		if fd.IsList() {
			for i := range v.List().Len() {
				check(v.List().Get(i))
			}
		} else {
			check(v)
		}
		return ok
	})
	return ok
}

// parseReport reads a report as strictly as "Format of a report" demands.
func parseReport(raw []byte) *scopev1.MicrofrontendVerificationReport {
	var r scopev1.MicrofrontendVerificationReport
	if protojson.Unmarshal(raw, &r) != nil || !knownEnums(r.ProtoReflect()) {
		return nil
	}
	return &r
}

var suiteChecks = []string{
	"mount", "unmount", "navigate_away_and_back", "deep_link", "keyboard_focus", "live_theme_switch",
	"console_errors", "network_errors", "horizontal_overflow", "overlay_stacking", "shared_packages",
}

func validSubject(s *scopev1.MicrofrontendSubject) bool {
	digests := []string{s.GetManifestDigest()}
	switch a := s.GetArtifact().(type) {
	case *scopev1.MicrofrontendSubject_Image:
		digests = append(digests, a.Image.GetPlatformManifestDigest())
		if a.Image.IndexDigest != nil {
			digests = append(digests, a.Image.GetIndexDigest())
		}
		if a.Image.GetPlatform() == "" {
			return false
		}
	case *scopev1.MicrofrontendSubject_BundleDigest:
		digests = append(digests, a.BundleDigest)
	default:
		return false
	}
	if s.JourneysDigest != nil {
		digests = append(digests, s.GetJourneysDigest())
	}
	if s.FixturesDigest != nil {
		digests = append(digests, s.GetFixturesDigest())
	}
	return !slices.ContainsFunc(digests, func(d string) bool { return !sha256DigestRE.MatchString(d) })
}

func validVerifier(v *scopev1.MicrofrontendVerifier) bool {
	return v.GetShellVersion() != "" && sha256DigestRE.MatchString(v.GetShellDigest()) &&
		v.GetShellChannel() != scopev1.ShellChannel_SHELL_CHANNEL_UNSPECIFIED &&
		v.GetSuiteVersion() != "" && sha256DigestRE.MatchString(v.GetSuiteDigest()) &&
		(v.VerifierImageDigest == nil || sha256DigestRE.MatchString(v.GetVerifierImageDigest()))
}

func validRun(r *scopev1.MicrofrontendVerificationRun, target *scopev1.MicrofrontendVerificationTarget) bool {
	return r.GetRunId() != "" && r.GetAttemptId() != "" &&
		(target == nil || target.GetKind() != "" && target.GetId() != "" && target.GetRevision() > 0)
}

// trustedSuites are the suites of a receiver, by digest.
type trustedSuites map[string]*scopev1.MicrofrontendVerificationSuite

// mandatoryByID is the check and the sorted kinds of evidence of each case; false
// if an entry isn't complete or not unique.
func mandatoryByID(cases []*scopev1.MandatoryVerificationCase) (map[string][]string, bool) {
	byID := map[string][]string{}
	for _, m := range cases {
		kinds := slices.Sorted(slices.Values(m.GetEvidenceKinds()))
		if m.GetCaseId() == "" || byID[m.GetCaseId()] != nil || m.GetCheck() == "" || len(kinds) == 0 ||
			kinds[0] == "" || len(slices.Compact(slices.Clone(kinds))) != len(kinds) {
			return nil, false
		}
		byID[m.GetCaseId()] = append([]string{m.GetCheck()}, kinds...)
	}
	return byID, true
}

func validSuite(s *scopev1.MicrofrontendVerificationSuite) bool {
	mandatory, ok := mandatoryByID(s.GetMandatoryCases())
	checks := map[string]bool{}
	for _, m := range mandatory {
		checks[m[0]] = true
	}
	packages := slices.Sorted(slices.Values(s.GetSharedPackages()))
	return ok && s.GetSchemaVersion() == 1 && s.GetSuiteVersion() != "" && sha256DigestRE.MatchString(s.GetSuiteDigest()) &&
		!slices.ContainsFunc(suiteChecks, func(c string) bool { return !checks[c] }) &&
		!slices.Contains(packages, "") && len(slices.Compact(slices.Clone(packages))) == len(packages) &&
		slices.Contains(packages, "@voidable/ui") && slices.Contains(packages, "@voidable/theme")
}

func loadTrustedSuites(t *testing.T, v verificationVectors) trustedSuites {
	t.Helper()
	trusted := trustedSuites{}
	for _, x := range v.Suites {
		s := decodeStrict(t, "workfort.scope.v1.MicrofrontendVerificationSuite", x.Suite).(*scopev1.MicrofrontendVerificationSuite)
		checkBinary(t, s)
		if got := validSuite(s); got != x.Valid {
			t.Errorf("suite %s: valid %v, want %v", x.ID, got, x.Valid)
		}
		if x.Valid {
			trusted[s.GetSuiteDigest()] = s
		}
	}
	return trusted
}

// outcome is the outcome that follows from a report ("Outcome"); false if the
// report breaks a rule of "Validity" other than the last.
func (trusted trustedSuites) outcome(r *scopev1.MicrofrontendVerificationReport) (scopev1.VerificationOutcome, bool) {
	const (
		passed       = scopev1.VerificationOutcome_VERIFICATION_OUTCOME_PASSED
		failed       = scopev1.VerificationOutcome_VERIFICATION_OUTCOME_FAILED
		inconclusive = scopev1.VerificationOutcome_VERIFICATION_OUTCOME_INCONCLUSIVE
	)
	env := r.GetEnvironment()
	if r == nil || r.GetSchemaVersion() != 1 || !validRun(r.GetRun(), r.GetTarget()) ||
		!validSubject(r.GetSubject()) || !validVerifier(r.GetVerifier()) ||
		env.GetBrowserName() == "" || env.GetBrowserVersion() == "" ||
		!env.GetStartedAt().IsValid() || !env.GetFinishedAt().IsValid() ||
		env.GetFinishedAt().AsTime().Before(env.GetStartedAt().AsTime()) {
		return 0, false
	}
	suite := trusted[r.GetVerifier().GetSuiteDigest()]
	if suite == nil {
		return 0, false
	}
	demanded, _ := mandatoryByID(suite.GetMandatoryCases())
	if claimed, ok := mandatoryByID(r.GetMandatoryCases()); !ok || !reflect.DeepEqual(claimed, demanded) {
		return 0, false
	}

	cases := map[string]*scopev1.VerificationCase{}
	source, journeys := false, false
	for _, c := range r.GetCases() {
		if c.GetId() == "" || cases[c.GetId()] != nil || c.GetCheck() == "" || c.GetOrigin() == 0 || c.GetStatus() == 0 {
			return 0, false
		}
		cases[c.GetId()] = c
		if c.GetOrigin() == scopev1.VerificationCaseOrigin_VERIFICATION_CASE_ORIGIN_JOURNEY {
			if r.GetSubject().JourneysDigest == nil {
				return 0, false
			}
			journeys = true
		} else if c.GetCheck() == "source" {
			source = true
		}
	}

	missing, gap := map[string]bool{}, false
	for _, m := range r.GetMissingCoverage() {
		if m.GetCheck() == "" || m.GetReason() == 0 || cases[m.GetCaseId()] != nil {
			return 0, false
		}
		notDeclared := m.GetReason() == scopev1.MissingCoverageReason_MISSING_COVERAGE_REASON_NOT_DECLARED
		harmless := false
		switch m.GetCheck() {
		case "source":
			source = true
			harmless = m.GetReason() == scopev1.MissingCoverageReason_MISSING_COVERAGE_REASON_SOURCE_UNAVAILABLE
		case "journeys":
			if notDeclared != (r.GetSubject().JourneysDigest == nil) {
				return 0, false
			}
			journeys, harmless = true, notDeclared
		}
		gap = gap || !harmless
		if m.CaseId != nil {
			missing[m.GetCaseId()] = true
		}
	}
	if !source || !journeys {
		return 0, false
	}

	evidence, kinds := map[string]bool{}, map[[2]string]bool{}
	for _, e := range r.GetEvidence() {
		o := e.GetObject()
		if e.GetId() == "" || evidence[e.GetId()] || e.GetKind() == "" || e.CaseId != nil && cases[e.GetCaseId()] == nil ||
			o.GetStore() == "" || !relativePath(o.GetKey()) || !sha256DigestRE.MatchString(o.GetDigest()) ||
			o.GetSizeBytes() == 0 || o.GetMediaType() == "" {
			return 0, false
		}
		evidence[e.GetId()] = true
		kinds[[2]string{e.GetCaseId(), e.GetKind()}] = true
	}

	failures := map[string]bool{}
	for _, f := range r.GetFindings() {
		if f.GetKind() == 0 || f.GetCode() == "" || f.GetMessage() == "" || f.CaseId != nil && cases[f.GetCaseId()] == nil ||
			slices.ContainsFunc(f.GetEvidenceIds(), func(id string) bool { return !evidence[id] }) {
			return 0, false
		}
		if f.GetKind() == scopev1.VerificationFindingKind_VERIFICATION_FINDING_KIND_REPEATABLE_FAILURE {
			if f.CaseId == nil || f.GetTries() < 2 || f.GetSeen() != f.GetTries() {
				return 0, false
			}
			failures[f.GetCaseId()] = true
		}
	}

	anyFailed, anyInconclusive, sharedFailed := false, gap, false
	for id, c := range cases {
		isFailed := c.GetStatus() == scopev1.VerificationCaseStatus_VERIFICATION_CASE_STATUS_FAILED
		if isFailed != failures[id] {
			return 0, false
		}
		anyFailed = anyFailed || isFailed
		sharedFailed = sharedFailed || isFailed && c.GetCheck() == "shared_packages"
		anyInconclusive = anyInconclusive || c.GetStatus() == scopev1.VerificationCaseStatus_VERIFICATION_CASE_STATUS_INCONCLUSIVE
	}

	widths := map[uint32]bool{}
	for _, m := range suite.GetMandatoryCases() {
		id := m.GetCaseId()
		c := cases[id]
		if c == nil {
			if !missing[id] {
				return 0, false
			}
			anyInconclusive = true
			continue
		}
		if c.GetCheck() != m.GetCheck() || c.GetOrigin() != scopev1.VerificationCaseOrigin_VERIFICATION_CASE_ORIGIN_SUITE {
			return 0, false
		}
		widths[c.GetViewportWidth()] = true
		for _, k := range m.GetEvidenceKinds() {
			anyInconclusive = anyInconclusive || !kinds[[2]string{id, k}]
		}
	}

	packages := map[string]bool{}
	for _, p := range r.GetSharedPackages() {
		if p.GetName() == "" || packages[p.GetName()] || len(p.GetLoaded()) > 1 && !sharedFailed ||
			slices.ContainsFunc(p.GetLoaded(), func(l *scopev1.LoadedSharedPackage) bool { return l.GetVersion() == "" }) {
			return 0, false
		}
		packages[p.GetName()] = true
	}
	for _, name := range suite.GetSharedPackages() {
		anyInconclusive = anyInconclusive || !packages[name]
	}

	switch {
	case anyFailed:
		return failed, true
	case anyInconclusive || !widths[390] || !widths[1440]:
		return inconclusive, true
	}
	return passed, true
}

func (trusted trustedSuites) valid(r *scopev1.MicrofrontendVerificationReport) bool {
	outcome, ok := trusted.outcome(r)
	return ok && outcome == r.GetOutcome()
}

func TestVerificationFileSets(t *testing.T) {
	for _, v := range loadVerificationVectors(t).FileSets {
		t.Run(v.ID, func(t *testing.T) {
			want := ""
			if v.Digest != nil {
				want = *v.Digest
			}
			if got := fileSetDigest(v.Files); got != want {
				t.Errorf("digest %q, want %q", got, want)
			}
		})
	}
}

func TestVerificationRequests(t *testing.T) {
	for _, v := range loadVerificationVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			r := decodeStrict(t, "workfort.scope.v1.MicrofrontendVerificationRequest", v.Body).(*scopev1.MicrofrontendVerificationRequest)
			checkBinary(t, r)
			if r.GetSchemaVersion() != 1 || !validRun(r.GetRun(), r.GetTarget()) || !validSubject(r.GetSubject()) || !validVerifier(r.GetVerifier()) {
				t.Error("invalid")
			}
		})
	}
}

func TestVerificationReports(t *testing.T) {
	vectors := loadVerificationVectors(t)
	trusted := loadTrustedSuites(t, vectors)
	for _, v := range vectors.Reports {
		t.Run(v.ID, func(t *testing.T) {
			var doc any
			if err := json.Unmarshal(vectors.BaseReport, &doc); err != nil {
				t.Fatal(err)
			}
			for _, c := range v.Changes {
				doc = changed(t, doc, c.Path, c.Value)
			}
			body, err := json.Marshal(doc)
			if err != nil {
				t.Fatal(err)
			}
			r := parseReport(body)
			if got := trusted.valid(r); got != v.Valid {
				t.Fatalf("valid %v, want %v", got, v.Valid)
			}
			outcome, ok := trusted.outcome(r)
			if ok != (v.Outcome != nil) {
				t.Fatalf("an outcome follows: %v", ok)
			}
			if got := strings.TrimPrefix(outcome.String(), "VERIFICATION_OUTCOME_"); ok && got != *v.Outcome {
				t.Errorf("outcome %s, want %s", got, *v.Outcome)
			}
			if !v.Valid {
				return
			}
			checkBinary(t, decodeStrict(t, "workfort.scope.v1.MicrofrontendVerificationReport", body))
		})
	}
}

// verificationIngest is Armory's side of verification.proto, without the
// credential.
type verificationIngest struct {
	suites      trustedSuites
	submissions map[string]verificationSubmission
	requests    map[[2]string]*armoryv1.IngestVerificationRequest
	records     map[[2]string]*armoryv1.VerificationRecord
}

const maxReportBytes = 1 << 20

func (a *verificationIngest) post(q *armoryv1.IngestVerificationRequest) (int, string, *armoryv1.VerificationRecord) {
	if q.GetSubmissionId() == "" || q.GetExpectedRevision() == 0 || q.GetRunId() == "" || q.GetAttemptId() == "" ||
		q.GetReportType() == "" || len(q.GetReport()) == 0 || len(q.GetReport()) > maxReportBytes ||
		q.GetReportDigest() != sha256Digest(q.GetReport()) {
		return 422, "invalid_request", nil
	}
	key := [2]string{q.GetRunId(), q.GetAttemptId()}
	if first := a.requests[key]; first != nil {
		if proto.Equal(byEvidenceID(first), byEvidenceID(q)) {
			return 200, "", a.records[key]
		}
		return 409, "conflicting_retry", nil
	}
	if q.GetReportType() != "workfort.scope.v1.MicrofrontendVerificationReport" {
		return 422, "unsupported_report", nil
	}
	r := parseReport(q.GetReport())
	if !a.suites.valid(r) {
		return 422, "invalid_report", nil
	}
	if r.GetRun().GetRunId() != q.GetRunId() || r.GetRun().GetAttemptId() != q.GetAttemptId() ||
		r.GetTarget().GetKind() != "armory.submission" || r.GetTarget().GetId() != q.GetSubmissionId() ||
		r.GetTarget().GetRevision() != q.GetExpectedRevision() {
		return 422, "binding_mismatch", nil
	}
	if len(q.GetBoundEvidence()) > 0 && !bindsAll(q.GetBoundEvidence(), r.GetEvidence()) {
		return 422, "evidence_mismatch", nil
	}
	s, ok := a.submissions[q.GetSubmissionId()]
	switch {
	case !ok:
		return 404, "", nil
	case s.Revision != q.GetExpectedRevision():
		return 409, "stale_revision", nil
	case s.Status != "pending" && s.Status != "approved":
		return 409, "submission_closed", nil
	}
	image := r.GetSubject().GetImage()
	tested := image.GetPlatformManifestDigest()
	if image != nil && image.IndexDigest != nil {
		tested = image.GetIndexDigest()
	}
	if _, pinned, _ := strings.Cut(s.Image, "@"); pinned == "" || pinned != tested ||
		sha256Digest([]byte(s.Manifest)) != r.GetSubject().GetManifestDigest() {
		return 422, "subject_mismatch", nil
	}
	a.requests[key] = q
	a.records[key] = &armoryv1.VerificationRecord{
		SubmissionId: q.GetSubmissionId(), Revision: q.GetExpectedRevision(),
		RunId: q.GetRunId(), AttemptId: q.GetAttemptId(),
		ReportType: q.GetReportType(), ReportDigest: q.GetReportDigest(),
		Outcome:      strings.ToLower(strings.TrimPrefix(r.GetOutcome().String(), "VERIFICATION_OUTCOME_")),
		ShellChannel: strings.ToLower(strings.TrimPrefix(r.GetVerifier().GetShellChannel().String(), "SHELL_CHANNEL_")),
	}
	return 201, "", a.records[key]
}

func TestVerificationIngest(t *testing.T) {
	vectors := loadVerificationVectors(t)
	armory := verificationIngest{
		suites:      loadTrustedSuites(t, vectors),
		submissions: map[string]verificationSubmission{},
		requests:    map[[2]string]*armoryv1.IngestVerificationRequest{},
		records:     map[[2]string]*armoryv1.VerificationRecord{},
	}
	for _, s := range vectors.Ingest.Submissions {
		armory.submissions[s.ID] = s
	}
	created := 0
	for _, v := range vectors.Ingest.Steps {
		if v.Submission != nil {
			armory.submissions[v.Submission.ID] = *v.Submission
			continue
		}
		report := []byte(vectors.ReportTexts[v.ReportText])
		if len(report) == 0 {
			t.Fatalf("%s: no report %q", v.ID, v.ReportText)
		}
		if x := v.ReportInsert; x != nil {
			b, err := hex.DecodeString(x.Hex)
			if err != nil || len(b) == 0 || bytes.Count(report, []byte(x.After)) != 1 {
				t.Fatalf("%s: bad report_insert", v.ID)
			}
			report = bytes.Replace(report, []byte(x.After), append([]byte(x.After), b...), 1)
		}
		if v.ReportSize > 0 {
			report = append(report, bytes.Repeat([]byte(" "), v.ReportSize-len(report))...)
		}
		v.Request["report"] = report // base64 in JSON
		body, err := json.Marshal(v.Request)
		if err != nil {
			t.Fatal(err)
		}
		// Not decodeStrict: an empty run_id isn't written again.
		q := &armoryv1.IngestVerificationRequest{}
		if err := protojson.Unmarshal(body, q); err != nil {
			t.Fatalf("%s: %v", v.ID, err)
		}
		checkBinary(t, q)
		if !bytes.Equal(q.GetReport(), report) {
			t.Errorf("%s: the report changed", v.ID)
		}
		status, code, record := armory.post(q)
		if status != v.Status || code != v.Code || (record != nil) != (v.Record != nil) {
			t.Errorf("%s: %d %q, want %d %q", v.ID, status, code, v.Status, v.Code)
			continue
		}
		if record == nil {
			continue
		}
		if status == 201 {
			created++
		}
		want := decodeStrict(t, "workfort.armory.v1.VerificationRecord", v.Record).(*armoryv1.VerificationRecord)
		checkBinary(t, &armoryv1.IngestVerificationResponse{Verification: want})
		want.Id, want.CreatedAt = "", "" // examples
		if !proto.Equal(record, want) {
			t.Errorf("%s: record\n got %v\nwant %v", v.ID, record, want)
		}
	}
	if len(armory.records) != created {
		t.Errorf("%d records, want %d", len(armory.records), created)
	}
}

// A publisher has no field to state a result in. verification and security_scan are only
// for Armory to write, and a manifest that has one is refused (TestArmoryManifestInput,
// TestArmoryEntryDigestRefusedInManifest).
func TestPublishersCannotStateVerification(t *testing.T) {
	seen := map[protoreflect.FullName]bool{}
	var walk func(protoreflect.MessageDescriptor)
	walk = func(md protoreflect.MessageDescriptor) {
		if seen[md.FullName()] {
			return
		}
		seen[md.FullName()] = true
		for i := range md.Fields().Len() {
			fd := md.Fields().Get(i)
			if slices.Contains([]protoreflect.FullName{
				"workfort.armory.v1.CatalogApp.verification",
				"workfort.armory.v1.CatalogApp.security_scan",
				"workfort.armory.v1.CatalogWorkflow.security_scan",
			}, fd.FullName()) {
				continue
			}
			for _, word := range []string{"scan", "verif", "report", "outcome", "verdict", "evidence", "attempt"} {
				if strings.Contains(string(fd.Name()), word) {
					t.Errorf("%s", fd.FullName())
				}
			}
			if fd.Message() != nil {
				walk(fd.Message())
			}
		}
	}
	for _, m := range []proto.Message{&armoryv1.Catalog{}, &armoryv1.CreateSubmissionRequest{}, &armoryv1.UpdateSubmissionRequest{}} {
		walk(m.ProtoReflect().Descriptor())
	}
	if !seen[(&armoryv1.CatalogApp{}).ProtoReflect().Descriptor().FullName()] {
		t.Error("CatalogApp not checked")
	}
}

// The scope package owns the report; the ingest request has it only as bytes.
func TestVerificationReportIsOpaqueToArmory(t *testing.T) {
	fd := (&armoryv1.IngestVerificationRequest{}).ProtoReflect().Descriptor().Fields().ByName("report")
	if fd.Kind() != protoreflect.BytesKind {
		t.Errorf("report is %v", fd.Kind())
	}
	name := string((&scopev1.MicrofrontendVerificationReport{}).ProtoReflect().Descriptor().FullName())
	for _, s := range loadVerificationVectors(t).Ingest.Steps {
		if s.Status == 201 && !reflect.DeepEqual(s.Request["report_type"], name) {
			t.Errorf("%s: report_type %v, want %s", s.ID, s.Request["report_type"], name)
		}
	}
}
