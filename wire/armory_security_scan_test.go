package wire_test

import (
	"bytes"
	"cmp"
	"encoding/hex"
	"encoding/json"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
)

// scanPolicy has the names of enum values without their prefix.
type scanPolicy struct {
	Blocks []string
	Needs  map[string][]string
}

type scanSubmission struct {
	ID             string
	Revision       uint32
	Status         string
	TargetKind     string `json:"target_kind"`
	EntryDigest    string `json:"entry_digest"`
	Image          string
	Platforms      []string
	BundleDigest   string   `json:"bundle_digest"`
	PreviewDigests []string `json:"preview_digests"`
}

type scanVectors struct {
	Now         time.Time
	Policies    map[string]scanPolicy
	BaseReports map[string]json.RawMessage `json:"base_reports"`
	ReportCases []struct {
		ID, Base string
		Changes  []struct {
			Path  []any
			Value json.RawMessage
		}
		Valid  bool
		Status *string
	} `json:"report_cases"`
	ReportTexts map[string]string `json:"report_texts"`
	Encodings   []struct {
		ID, Base, Replace, With string
		WithHex                 string `json:"with_hex"`
		PrefixHex               string `json:"prefix_hex"`
	}
	Ingest struct {
		Submissions []scanSubmission
		Steps       []struct {
			ID         string
			Submission *scanSubmission
			ReportText string `json:"report_text"`
			ReportSize int    `json:"report_size"`
			Request    map[string]any
			Status     int
			Code       string
			Record     json.RawMessage
		}
	}
	Supersession []struct {
		ID    string
		Input struct {
			SubmissionID string `json:"submission_id"`
			Revision     uint32
			EntryDigest  string `json:"entry_digest"`
		}
		Records []json.RawMessage
		Current *string
	}
	Summaries []struct {
		ID         string
		ReportText string `json:"report_text"`
		Waiver     *scanWaiver
		Advisory   *scanAdvisory
		Scan       json.RawMessage `json:"security_scan"`
	}
	Catalogs []catalogEntryBody
}

type scanWaiver struct {
	EntryDigest string `json:"entry_digest"`
	Disclosure  string
}

type scanAdvisory struct{ ID, Summary string }

func loadScanVectors(t *testing.T) scanVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_security_scan_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v scanVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.ReportCases) == 0 || len(v.Encodings) == 0 || len(v.Ingest.Steps) == 0 || len(v.Supersession) == 0 ||
		len(v.Summaries) == 0 || len(v.Catalogs) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

var (
	openKeyRE = regexp.MustCompile(`^[a-z][a-z0-9_]{0,63}$`)
	codeRE    = regexp.MustCompile(`^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$`)
	urlRE     = regexp.MustCompile(`^[a-zA-Z][a-zA-Z0-9+.-]*://[^?#]*[@?#]`)
)

// scanTime is a time in the only form of a report; zero if s has another one.
func scanTime(s string) time.Time {
	at, err := time.Parse("2006-01-02T15:04:05Z", s)
	if err != nil || at.Format("2006-01-02T15:04:05Z") != s {
		return time.Time{}
	}
	return at
}

// enumsAreNames says whether every enum in raw is a string; ProtoJSON also reads numbers.
func enumsAreNames(raw []byte) bool {
	dec := json.NewDecoder(bytes.NewReader(raw))
	var doc any
	if dec.Decode(&doc) != nil {
		return false
	}
	var walk func(any) bool
	walk = func(v any) bool {
		switch v := v.(type) {
		case map[string]any:
			for k, x := range v {
				_, isString := x.(string)
				if slices.Contains([]string{"target_kind", "status", "severity", "reason"}, k) && !isString || !walk(x) {
					return false
				}
			}
		case []any:
			return !slices.ContainsFunc(v, func(x any) bool { return !walk(x) })
		}
		return true
	}
	return walk(doc)
}

// parseScan reads a report as strictly as "Format of a report" demands.
func parseScan(raw []byte) *armoryv1.SecurityScanReport {
	var r armoryv1.SecurityScanReport
	if !utf8.Valid(raw) || protojson.Unmarshal(raw, &r) != nil || !enumsAreNames(raw) {
		return nil
	}
	return &r
}

func short(e protoreflect.Enum) string {
	d := e.Descriptor()
	zero := string(d.Values().Get(0).Name())
	v := d.Values().ByNumber(e.Number())
	if v == nil {
		return ""
	}
	return strings.TrimPrefix(string(v.Name()), strings.TrimSuffix(zero, "UNSPECIFIED"))
}

func uniqueStrings(s []string) bool {
	s = slices.Sorted(slices.Values(s))
	return len(slices.Compact(slices.Clone(s))) == len(s)
}

func validFinding(f *armoryv1.SecurityScanFinding) bool {
	within := func(s *string, limit int) bool {
		return s == nil || *s != "" && utf8.RuneCountInString(*s) <= limit
	}
	return codeRE.MatchString(f.GetCode()) && openKeyRE.MatchString(f.GetCategory()) && f.GetSeverity() != 0 &&
		within(&f.Summary, 500) && within(f.Component, 200) && within(f.Location, 500) &&
		within(f.Remediation, 500) && !urlRE.MatchString(f.GetLocation())
}

// validContent says whether the digests fit the kind of target (rule 3).
func validContent(r *armoryv1.SecurityScanReport) bool {
	container := r.GetTargetKind() == armoryv1.SecurityScanTargetKind_SECURITY_SCAN_TARGET_KIND_CONTAINER
	kinds, all := map[string]int{}, []string{}
	for _, c := range r.GetContentDigests() {
		if !sha256DigestRE.MatchString(c.GetDigest()) {
			return false
		}
		kinds[c.GetKind()]++
		all = append(all, c.GetKind()+" "+c.GetDigest())
	}
	var platforms []string
	for _, p := range r.GetPlatformDigests() {
		if p.GetPlatform() == "" || !sha256DigestRE.MatchString(p.GetPlatformManifestDigest()) {
			return false
		}
		platforms = append(platforms, p.GetPlatform())
	}
	if !uniqueStrings(all) || !uniqueStrings(platforms) || !container && len(platforms) > 0 {
		return false
	}
	n := len(all)
	switch r.GetTargetKind() {
	case armoryv1.SecurityScanTargetKind_SECURITY_SCAN_TARGET_KIND_CONTAINER:
		return n == kinds["image_index"] && n <= 1
	case armoryv1.SecurityScanTargetKind_SECURITY_SCAN_TARGET_KIND_WORKFLOW:
		return kinds["bundle"] == 1 && n == 1+kinds["preview_asset"]
	case armoryv1.SecurityScanTargetKind_SECURITY_SCAN_TARGET_KIND_REMOTE_MCP:
		return n == kinds["server_metadata"]
	}
	return false
}

// scanStatus is the status that follows from a report ("Status"); false if the report
// breaks a rule of "Validity" other than the last.
func (v scanVectors) scanStatus(r *armoryv1.SecurityScanReport) (string, bool) {
	policy, trusted := v.Policies[r.GetPolicyVersion()]
	db, at := scanTime(r.GetDbVersion()), scanTime(r.GetScannedAt())
	if r == nil || r.GetSchemaVersion() != 1 || r.GetSubmissionId() == "" || r.GetSubmissionRevision() == 0 ||
		r.GetRunId() == "" || r.GetAttemptId() == "" || !sha256DigestRE.MatchString(r.GetEntryDigest()) ||
		!semverRE.MatchString(r.GetScannerVersion()) || !trusted || r.SeverityCounts == nil ||
		db.IsZero() || at.IsZero() || at.Before(db) || at.After(v.Now.Add(5*time.Minute)) || !validContent(r) {
		return "", false
	}

	var gaps, missing []string
	for _, m := range r.GetMissingCoverage() {
		if !openKeyRE.MatchString(m.GetCheck()) || m.GetReason() == 0 || m.Platform != nil &&
			(m.GetPlatform() == "" || short(r.GetTargetKind()) != "CONTAINER") {
			return "", false
		}
		gaps = append(gaps, m.GetCheck()+" "+m.GetPlatform())
		missing = append(missing, m.GetCheck())
	}
	done := r.GetCompletedChecks()
	if !uniqueStrings(gaps) || !uniqueStrings(done) || slices.ContainsFunc(done, func(c string) bool {
		return !openKeyRE.MatchString(c) || slices.Contains(missing, c)
	}) {
		return "", false
	}
	incomplete := false
	for _, c := range policy.Needs[short(r.GetTargetKind())] {
		if !slices.Contains(done, c) {
			if !slices.Contains(missing, c) {
				return "", false
			}
			incomplete = true
		}
	}

	listed := map[string]uint32{}
	for _, f := range r.GetFindings() {
		if !validFinding(f) {
			return "", false
		}
		listed[short(f.GetSeverity())]++
	}
	n := r.GetSeverityCounts()
	counts := map[string]uint32{"CRITICAL": n.GetCritical(), "HIGH": n.GetHigh(), "MEDIUM": n.GetMedium(), "LOW": n.GetLow(), "INFO": n.GetInfo()}
	blocked, found := false, false
	for severity, count := range counts {
		if count < listed[severity] || (severity == "CRITICAL" || severity == "HIGH") && count != listed[severity] {
			return "", false
		}
		found = found || count > 0
		blocked = blocked || count > 0 && slices.Contains(policy.Blocks, severity)
	}

	var ids []string
	for _, e := range r.GetBoundEvidence() {
		if e.GetEvidenceId() == "" || !openKeyRE.MatchString(e.GetKind()) || !sha256DigestRE.MatchString(e.GetDigest()) ||
			e.GetSizeBytes() == 0 || e.GetMediaType() == "" {
			return "", false
		}
		ids = append(ids, e.GetEvidenceId())
	}
	switch {
	case !uniqueStrings(ids):
		return "", false
	case blocked:
		return "FAILED", true
	case incomplete:
		return "INCONCLUSIVE", true
	case found:
		return "ADVISORIES", true
	}
	return "PASSED", true
}

func (v scanVectors) validScan(r *armoryv1.SecurityScanReport) bool {
	status, ok := v.scanStatus(r)
	return ok && status == short(r.GetStatus())
}

func TestArmorySecurityScanReports(t *testing.T) {
	v := loadScanVectors(t)
	for _, c := range v.ReportCases {
		t.Run(c.ID, func(t *testing.T) {
			var doc any
			if err := json.Unmarshal(v.BaseReports[c.Base], &doc); err != nil {
				t.Fatal(err)
			}
			for _, x := range c.Changes {
				doc = changed(t, doc, x.Path, x.Value)
			}
			body, err := json.Marshal(doc)
			if err != nil {
				t.Fatal(err)
			}
			r := parseScan(body)
			if r == nil {
				t.Fatal("not read")
			}
			checkBinary(t, r)
			status, ok := v.scanStatus(r)
			if ok != (c.Status != nil) || ok && status != *c.Status {
				t.Errorf("status %q, %v", status, ok)
			}
			if got := v.validScan(r); got != c.Valid {
				t.Errorf("valid %v, want %v", got, c.Valid)
			}
		})
	}
}

func TestArmorySecurityScanEncodings(t *testing.T) {
	v := loadScanVectors(t)
	for _, e := range v.Encodings {
		base := []byte(v.ReportTexts[e.Base])
		if !v.validScan(parseScan(base)) {
			t.Fatalf("%s: the base isn't valid", e.ID)
		}
		decode := func(s string) []byte {
			b, err := hex.DecodeString(s)
			if err != nil {
				t.Fatal(err)
			}
			return b
		}
		raw := slices.Concat(decode(e.PrefixHex), base)
		if e.Replace != "" {
			if bytes.Count(base, []byte(e.Replace)) != 1 {
				t.Fatalf("%s: bad replace", e.ID)
			}
			raw = bytes.Replace(raw, []byte(e.Replace), slices.Concat([]byte(e.With), decode(e.WithHex)), 1)
		}
		if bytes.Equal(raw, base) || parseScan(raw) != nil {
			t.Errorf("%s: read", e.ID)
		}
	}
}

// scanIngest is Armory's side of security_scan.proto, without the credential.
type scanIngest struct {
	scanVectors
	submissions map[string]scanSubmission
	requests    map[[2]string]*armoryv1.IngestSecurityScanRequest
	records     map[[2]string]*armoryv1.SecurityScanRecord
}

// bindsScan says whether there is exactly one entry for each piece of evidence.
func bindsScan(bound []*armoryv1.BoundVerificationEvidence, evidence []*armoryv1.SecurityScanEvidence) bool {
	byID := map[string]*armoryv1.BoundVerificationEvidence{}
	for _, b := range bound {
		byID[b.GetEvidenceId()] = b
	}
	return len(byID) == len(bound) && len(bound) == len(evidence) &&
		!slices.ContainsFunc(evidence, func(e *armoryv1.SecurityScanEvidence) bool {
			b := byID[e.GetEvidenceId()]
			return b.GetStore() == "" || !relativePath(b.GetKey()) || b.GetDigest() != e.GetDigest() ||
				b.GetSizeBytes() != e.GetSizeBytes() || b.GetMediaType() != e.GetMediaType()
		})
}

// isOf says whether the report is about what the submission has.
func (v scanVectors) isOf(r *armoryv1.SecurityScanReport, s scanSubmission) bool {
	if short(r.GetTargetKind()) != s.TargetKind || r.GetEntryDigest() != s.EntryDigest {
		return false
	}
	content := map[string][]string{}
	for _, c := range r.GetContentDigests() {
		content[c.GetKind()] = append(content[c.GetKind()], c.GetDigest())
	}
	switch s.TargetKind {
	case "WORKFLOW":
		return slices.Equal(content["bundle"], []string{s.BundleDigest}) &&
			slices.Equal(slices.Sorted(slices.Values(content["preview_asset"])), slices.Sorted(slices.Values(s.PreviewDigests)))
	case "REMOTE_MCP":
		return true
	}
	read := map[string]string{}
	for _, p := range r.GetPlatformDigests() {
		if !slices.Contains(s.Platforms, p.GetPlatform()) {
			return false
		}
		read[p.GetPlatform()] = p.GetPlatformManifestDigest()
	}
	for _, m := range r.GetMissingCoverage() {
		if m.Platform != nil && !slices.Contains(s.Platforms, m.GetPlatform()) {
			return false
		}
	}
	for _, p := range s.Platforms {
		for _, c := range v.Policies[r.GetPolicyVersion()].Needs[s.TargetKind] {
			if read[p] == "" && !slices.ContainsFunc(r.GetMissingCoverage(), func(m *armoryv1.MissingSecurityCoverage) bool {
				return m.GetCheck() == c && (m.Platform == nil || m.GetPlatform() == p)
			}) {
				return false
			}
		}
	}
	_, pinned, _ := strings.Cut(s.Image, "@")
	switch index := content["image_index"]; {
	case pinned == "":
		return false
	case len(index) == 1:
		return index[0] == pinned
	case len(read) == 0:
		return true
	}
	return len(r.GetPlatformDigests()) == 1 && r.GetPlatformDigests()[0].GetPlatformManifestDigest() == pinned
}

func (a *scanIngest) post(q *armoryv1.IngestSecurityScanRequest) (int, string, *armoryv1.SecurityScanRecord) {
	if q.GetSubmissionId() == "" || q.GetExpectedRevision() == 0 || q.GetRunId() == "" || q.GetAttemptId() == "" ||
		q.GetReportType() == "" || len(q.GetReport()) == 0 || len(q.GetReport()) > maxReportBytes ||
		q.GetReportDigest() != sha256Digest(q.GetReport()) {
		return 422, "invalid_request", nil
	}
	sorted := proto.CloneOf(q)
	slices.SortFunc(sorted.BoundEvidence, func(a, b *armoryv1.BoundVerificationEvidence) int {
		return strings.Compare(a.GetEvidenceId(), b.GetEvidenceId())
	})
	key := [2]string{q.GetRunId(), q.GetAttemptId()}
	if first := a.requests[key]; first != nil {
		if proto.Equal(first, sorted) {
			return 200, "", a.records[key]
		}
		return 409, "conflicting_retry", nil
	}
	if q.GetReportType() != string((&armoryv1.SecurityScanReport{}).ProtoReflect().Descriptor().FullName()) {
		return 422, "unsupported_report", nil
	}
	r := parseScan(q.GetReport())
	s, ok := a.submissions[q.GetSubmissionId()]
	switch {
	case !a.validScan(r):
		return 422, "invalid_report", nil
	case r.GetSubmissionId() != q.GetSubmissionId() || r.GetSubmissionRevision() != q.GetExpectedRevision() ||
		r.GetRunId() != q.GetRunId() || r.GetAttemptId() != q.GetAttemptId():
		return 422, "binding_mismatch", nil
	case len(q.GetBoundEvidence()) > 0 && !bindsScan(q.GetBoundEvidence(), r.GetBoundEvidence()):
		return 422, "evidence_mismatch", nil
	case !ok:
		return 404, "", nil
	case s.Revision != q.GetExpectedRevision():
		return 409, "stale_revision", nil
	case s.Status != "pending" && s.Status != "approved":
		return 409, "submission_closed", nil
	case !a.isOf(r, s):
		return 422, "subject_mismatch", nil
	}
	a.requests[key] = sorted
	a.records[key] = &armoryv1.SecurityScanRecord{
		SubmissionId: q.GetSubmissionId(), Revision: q.GetExpectedRevision(), EntryDigest: r.GetEntryDigest(),
		RunId: q.GetRunId(), AttemptId: q.GetAttemptId(), ReportType: q.GetReportType(), ReportDigest: q.GetReportDigest(),
		Status: strings.ToLower(short(r.GetStatus())), ScannerVersion: r.GetScannerVersion(),
		PolicyVersion: r.GetPolicyVersion(), DbVersion: r.GetDbVersion(), ScannedAt: r.GetScannedAt(),
	}
	return 201, "", a.records[key]
}

func TestArmorySecurityScanIngest(t *testing.T) {
	v := loadScanVectors(t)
	armory := scanIngest{v, map[string]scanSubmission{}, map[[2]string]*armoryv1.IngestSecurityScanRequest{}, map[[2]string]*armoryv1.SecurityScanRecord{}}
	for _, s := range v.Ingest.Submissions {
		armory.submissions[s.ID] = s
	}
	created := 0
	for _, s := range v.Ingest.Steps {
		if s.Submission != nil {
			armory.submissions[s.Submission.ID] = *s.Submission
			continue
		}
		report := []byte(v.ReportTexts[s.ReportText])
		if len(report) == 0 {
			t.Fatalf("%s: no report %q", s.ID, s.ReportText)
		}
		s.Request["report"] = padded(t, report, s.ReportSize) // base64 in JSON
		body, err := json.Marshal(s.Request)
		if err != nil {
			t.Fatal(err)
		}
		q := &armoryv1.IngestSecurityScanRequest{}
		if err := protojson.Unmarshal(body, q); err != nil {
			t.Fatalf("%s: %v", s.ID, err)
		}
		checkBinary(t, q)
		status, code, record := armory.post(q)
		if status != s.Status || code != s.Code || (record != nil) != (s.Record != nil) {
			t.Errorf("%s: %d %q, want %d %q", s.ID, status, code, s.Status, s.Code)
			continue
		}
		if status == 201 {
			created++
		}
		if record == nil {
			continue
		}
		want := decodeStrict(t, "workfort.armory.v1.SecurityScanRecord", s.Record).(*armoryv1.SecurityScanRecord)
		checkBinary(t, &armoryv1.IngestSecurityScanResponse{SecurityScan: want})
		want.Id, want.CreatedAt = "", "" // examples
		if !proto.Equal(record, want) {
			t.Errorf("%s: record\n got %v\nwant %v", s.ID, record, want)
		}
	}
	if created == 0 || len(armory.records) != created {
		t.Errorf("%d records, want %d", len(armory.records), created)
	}
}

func compareScans(a, b *armoryv1.SecurityScanRecord) int {
	return cmp.Or(
		compareSemver(a.GetPolicyVersion(), b.GetPolicyVersion()),
		compareSemver(a.GetScannerVersion(), b.GetScannerVersion()),
		scanTime(a.GetDbVersion()).Compare(scanTime(b.GetDbVersion())),
		scanTime(a.GetScannedAt()).Compare(scanTime(b.GetScannedAt())),
		strings.Compare(a.GetId(), b.GetId()),
	)
}

// The current scan depends on what was scanned with what, never on the order of arrival.
func TestArmorySecurityScanSupersession(t *testing.T) {
	v := loadScanVectors(t)
	for _, c := range v.Supersession {
		t.Run(c.ID, func(t *testing.T) {
			var records []*armoryv1.SecurityScanRecord
			for _, raw := range c.Records {
				r := decodeStrict(t, "workfort.armory.v1.SecurityScanRecord", raw).(*armoryv1.SecurityScanRecord)
				if _, trusted := v.Policies[r.GetPolicyVersion()]; trusted && r.GetSubmissionId() == c.Input.SubmissionID &&
					r.GetRevision() == c.Input.Revision && r.GetEntryDigest() == c.Input.EntryDigest {
					records = append(records, r)
				}
			}
			for range 2 {
				got, want := "", ""
				if len(records) > 0 {
					got = slices.MaxFunc(records, compareScans).GetId()
				}
				if c.Current != nil {
					want = *c.Current
				}
				if got != want {
					t.Errorf("current %q, want %q", got, want)
				}
				slices.Reverse(records)
			}
		})
	}
}

func catalogScan(r *armoryv1.SecurityScanReport, w *scanWaiver, a *scanAdvisory) *armoryv1.CatalogSecurityScan {
	s := &armoryv1.CatalogSecurityScan{
		Status: strings.ToLower(short(r.GetStatus())), ScannerVersion: r.GetScannerVersion(), PolicyVersion: r.GetPolicyVersion(),
		DbVersion: r.GetDbVersion(), ScannedAt: r.GetScannedAt(), SeverityCounts: r.GetSeverityCounts(),
	}
	for _, m := range r.GetMissingCoverage() {
		s.MissingCoverage = append(s.MissingCoverage, m.GetCheck())
	}
	slices.Sort(s.MissingCoverage)
	s.MissingCoverage = slices.Compact(s.MissingCoverage)
	if w != nil && s.Status == "failed" && w.EntryDigest == r.GetEntryDigest() {
		s.Waived, s.WaiverDisclosure = true, &w.Disclosure
	}
	s.InstallsPaused = s.GetSeverityCounts().GetCritical() > 0 && !s.Waived
	if a != nil {
		s.AdvisoryId, s.AdvisorySummary = &a.ID, &a.Summary
	}
	// The numbers of the severities go from CRITICAL to INFO.
	s.Findings = slices.SortedStableFunc(slices.Values(r.GetFindings()), func(a, b *armoryv1.SecurityScanFinding) int {
		return cmp.Compare(a.GetSeverity(), b.GetSeverity())
	})
	s.Findings = s.Findings[:min(len(s.Findings), 50)]
	return s
}

func TestArmorySecurityScanSummaries(t *testing.T) {
	v := loadScanVectors(t)
	for _, c := range v.Summaries {
		r := parseScan([]byte(v.ReportTexts[c.ReportText]))
		if !v.validScan(r) {
			t.Fatalf("%s: invalid report", c.ID)
		}
		got := catalogScan(r, c.Waiver, c.Advisory)
		checkBinary(t, got)
		// Written as in catalog.json: with the zeros and with waived.
		if out := writeCatalogJSON(t, got); !sameJSON(t, out, c.Scan) {
			t.Errorf("%s:\n got %s\nwant %s", c.ID, out, c.Scan)
		}
	}
}

// A scan changes no entry_digest and nothing else in an entry.
func TestArmorySecurityScanOutsideEntryDigest(t *testing.T) {
	v := loadScanVectors(t)
	appKeys, workflowKeys := loadCatalogEntryVectors(t).ManifestKeys["app"], loadWorkflowVectors(t).ManifestKeys
	if slices.Contains(appKeys, "security_scan") || slices.Contains(workflowKeys["workflow"], "security_scan") {
		t.Fatal("security_scan is in the digest")
	}
	var before *armoryv1.Catalog
	seen, paused := map[string]bool{}, map[bool]bool{}
	for _, c := range v.Catalogs {
		var catalog armoryv1.Catalog
		if err := protojson.Unmarshal(c.Body, &catalog); err != nil {
			t.Fatal(err)
		}
		checkBinary(t, &catalog)
		if out := writeCatalogJSON(t, &catalog); !sameJSON(t, out, c.Body) {
			t.Errorf("%s changes:\n got %s\nwant %s", c.ID, out, c.Body)
		}
		app, workflow := catalog.Apps[0], catalog.Workflows[0]
		if got := sha256Digest([]byte(canonicalEntry(t, appKeys, writeCatalogJSON(t, app)))); got != app.GetEntryDigest() {
			t.Errorf("%s: app digest %s, want %s", c.ID, got, app.GetEntryDigest())
		}
		if got := sha256Digest([]byte(canonicalWorkflow(t, workflowKeys, writeCatalogJSON(t, workflow)))); got != workflow.GetEntryDigest() {
			t.Errorf("%s: workflow digest %s, want %s", c.ID, got, workflow.GetEntryDigest())
		}
		if scanned := c.ID != "unscanned"; (app.SecurityScan != nil) != scanned || (workflow.SecurityScan != nil) != scanned {
			t.Errorf("%s: wrong scans", c.ID)
		}
		seen[app.GetSecurityScan().GetStatus()] = true
		paused[app.GetSecurityScan().GetInstallsPaused()] = true
		app.SecurityScan, workflow.SecurityScan, catalog.UpdatedAt = nil, nil, ""
		if before == nil {
			before = &catalog
		} else if !proto.Equal(before, &catalog) {
			t.Errorf("%s: more than the scan differs", c.ID)
		}
	}
	if !seen[""] || !seen["passed"] || !seen["failed"] {
		t.Errorf("statuses %v", seen)
	}
	if !paused[true] || !paused[false] {
		t.Errorf("paused %v", paused)
	}
}

// The two kinds of results never mix: neither has a field of the other's type.
func TestArmorySecurityScanIsNoVerification(t *testing.T) {
	for _, m := range []proto.Message{&armoryv1.CatalogVerificationCompatibility{}, &armoryv1.VerificationRecord{}, &armoryv1.CatalogSecurityScan{}, &armoryv1.SecurityScanReport{}, &armoryv1.SecurityScanRecord{}} {
		d := m.ProtoReflect().Descriptor()
		for i := range d.Fields().Len() {
			f := d.Fields().Get(i)
			other := "Verif"
			if strings.Contains(string(d.Name()), "Verif") {
				other = "Scan"
			}
			if f.Message() != nil && strings.Contains(string(f.Message().Name()), other) {
				t.Errorf("%s has a %s", f.FullName(), f.Message().Name())
			}
		}
	}
}
