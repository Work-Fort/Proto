package wire_test

import (
	"cmp"
	"encoding/json"
	"maps"
	"os"
	"reflect"
	"slices"
	"strconv"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	factoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/factory/v1"
	"github.com/Work-Fort/Proto/wire"
)

const (
	retentionInvalid  = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_ARGUMENT
	retentionStale    = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_STALE_REVISION
	retentionDefault  = factoryv1.RetentionPolicySource_RETENTION_POLICY_SOURCE_DEFAULT
	retentionCustom   = factoryv1.RetentionPolicySource_RETENTION_POLICY_SOURCE_CUSTOM
	retentionSkipsMax = 100
	retentionDaysMax  = 36500
)

type retentionCall struct {
	At      time.Time           `json:"at"`
	Grants  []string            `json:"grants"`
	Before  []map[string]string `json:"before"`
	Request json.RawMessage     `json:"request"`
	Status  int                 `json:"status"`
	Type    string              `json:"type"`
	Body    json.RawMessage     `json:"body"`
	// Only in applies.
	TagsLeft []string `json:"tags_left"`
}

// retentionSnapshot is what a preview_token stands for, with all tags that the
// repository had.
type retentionSnapshot struct {
	Rule                json.RawMessage   `json:"rule"`
	Cutoff              *time.Time        `json:"cutoff"`
	RepositoryTags      []json.RawMessage `json:"repository_tags"`
	ExpiresAt           time.Time         `json:"expires_at"`
	Revision            string            `json:"revision"`
	FortDefaultRevision string            `json:"fort_default_revision"`
	Tags                []json.RawMessage `json:"tags"`
	Manifests           []json.RawMessage `json:"manifests"`
	QueuedGCBlobs       int64             `json:"queued_gc_blobs,string"`
	QueuedGCBlobBytes   int64             `json:"queued_gc_blob_bytes,string"`
}

type retentionSequence struct {
	ID    string          `json:"id"`
	Calls []retentionCall `json:"calls"`
}

type retentionVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Requests []struct {
		ID     string          `json:"id"`
		Route  string          `json:"route"`
		Type   string          `json:"type"`
		Body   json.RawMessage `json:"body"`
		Status int             `json:"status"`
		Error  string          `json:"error"`
		Field  string          `json:"field"`
	} `json:"requests"`
	Selections []struct {
		ID         string            `json:"id"`
		AsOf       time.Time         `json:"as_of"`
		Cutoff     *time.Time        `json:"cutoff"`
		Rule       json.RawMessage   `json:"rule"`
		Tags       []json.RawMessage `json:"tags"`
		Protected  []string          `json:"protected"`
		Candidates []string          `json:"candidates"`
	} `json:"selections"`
	PolicySequences []struct {
		ID    string `json:"id"`
		Steps []struct {
			Op     string          `json:"op"`
			Body   json.RawMessage `json:"body"`
			Status int             `json:"status"`
			Error  json.RawMessage `json:"error"`
			Policy json.RawMessage `json:"policy"`
		} `json:"steps"`
	} `json:"policy_sequences"`
	Previews []struct {
		ID        string          `json:"id"`
		SavedRule json.RawMessage `json:"saved_rule"`
		Calls     []retentionCall `json:"calls"`
	} `json:"previews"`
	Applies []struct {
		ID        string              `json:"id"`
		Snapshot  retentionSnapshot   `json:"snapshot"`
		Sequences []retentionSequence `json:"sequences"`
	} `json:"applies"`
	HiddenReferences struct {
		ManifestBytes int64             `json:"manifest_bytes,string"`
		Blobs         map[string]string `json:"blobs"`
		Scenarios     []struct {
			ID                  string          `json:"id"`
			ReferencedElsewhere []string        `json:"referenced_elsewhere"`
			Answers             []retentionCall `json:"answers"`
		} `json:"scenarios"`
	} `json:"hidden_references"`
}

func loadRetentionVectors(t *testing.T) retentionVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/factory_retention.json")
	if err != nil {
		t.Fatal(err)
	}
	var v retentionVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Requests) == 0 || len(v.Selections) == 0 || len(v.PolicySequences) == 0 ||
		len(v.Previews) == 0 || len(v.Applies) == 0 || len(v.HiddenReferences.Scenarios) < 2 {
		t.Fatal("missing vectors")
	}
	return v
}

func retentionDecode[M proto.Message](t *testing.T, raw json.RawMessage) M {
	t.Helper()
	var zero M
	m := decodeStrict(t, string(zero.ProtoReflect().Descriptor().FullName()), raw)
	checkBinary(t, m)
	return m.(M)
}

func retentionDecodeAll[M proto.Message](t *testing.T, raws []json.RawMessage) []M {
	t.Helper()
	var all []M
	for _, raw := range raws {
		all = append(all, retentionDecode[M](t, raw))
	}
	return all
}

func hasCriterion(r *factoryv1.RetentionRule) bool {
	return r.GetKeepLastTags() > 0 || r.GetMaxAgeDays() > 0
}

// savedRuleOK says whether a rule can be saved.
func savedRuleOK(r *factoryv1.RetentionRule) bool {
	return r != nil && r.KeepLastTags >= 0 && r.MaxAgeDays >= 0 && r.MaxAgeDays <= retentionDaysMax && (!r.Enabled || hasCriterion(r))
}

// previewRuleOK says whether a rule can be previewed.
func previewRuleOK(r *factoryv1.RetentionRule) bool {
	return savedRuleOK(r) && hasCriterion(r)
}

// retentionBadField applies the field rules of a request. It is empty if the
// request is accepted.
func retentionBadField(t *testing.T, m proto.Message) string {
	t.Helper()
	switch r := m.(type) {
	case *factoryv1.UpdateFortRetentionPolicyRequest:
		switch {
		case !savedRuleOK(r.Rule):
			return "rule"
		case r.ExpectedRevision <= 0:
			return "expected_revision"
		}
	case *factoryv1.UpdateRetentionPolicyRequest:
		custom := r.Source == retentionCustom
		switch {
		case !custom && r.Source != retentionDefault:
			return "source"
		case custom && !savedRuleOK(r.Rule), !custom && r.Rule != nil:
			return "rule"
		case r.ExpectedRevision <= 0:
			return "expected_revision"
		case custom && r.ExpectedFortDefaultRevision != 0, !custom && r.ExpectedFortDefaultRevision <= 0:
			return "expected_fort_default_revision"
		}
	case *factoryv1.PreviewRetentionRequest:
		if r.CandidateRule != nil && !previewRuleOK(r.CandidateRule) {
			return "candidate_rule"
		}
	case *factoryv1.ApplyRetentionRequest:
		switch {
		case r.PreviewToken == "":
			return "preview_token"
		case !r.Confirm:
			return "confirm"
		case !factoryKey(r.IdempotencyKey):
			return "idempotency_key"
		}
	default:
		t.Fatalf("no rules for %T", m)
	}
	return ""
}

// checkSkips checks the bounded list of what an apply skipped.
func checkSkips(t *testing.T, what string, total int64, list []string, truncated bool) {
	t.Helper()
	if len(list) != int(min(total, retentionSkipsMax)) || truncated != (total > retentionSkipsMax) || !slices.IsSorted(list) {
		t.Errorf("%s: %d of %d, truncated %v", what, len(list), total, truncated)
	}
}

func TestRetentionMessages(t *testing.T) {
	for _, v := range loadRetentionVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			switch r := m.(type) {
			case *factoryv1.FortRetentionPolicy:
				if !savedRuleOK(r.Rule) || r.Revision < 1 {
					t.Errorf("invalid policy %v", r)
				}
			case *factoryv1.RetentionPolicy:
				checkRetentionPolicy(t, r)
			case *factoryv1.RepositoryStorage:
				checkRetentionPolicy(t, r.RetentionPolicy)
				counts := []*int64{r.LiveBytes, r.PinnedBytes, r.ImmutableTagBytes, r.UnpinnedBytes, r.UnreferencedBytes, r.EstimatedReclaimableBytes, r.PinnedDigests, r.ProtectedTags}
				for i, c := range counts {
					if (c != nil) != (v.ID == "storage-known-zero") || c != nil && *c != 0 {
						t.Errorf("count %d is %v", i, c)
					}
				}
			case *factoryv1.PreviewRetentionResponse:
				if (r.PreviewToken == "") != (r.TotalTags+r.TotalManifests == 0) {
					t.Errorf("preview_token %q for %d tags and %d manifests", r.PreviewToken, r.TotalTags, r.TotalManifests)
				}
				if (r.Cutoff == nil) != (r.EffectiveRule.MaxAgeDays == 0) {
					t.Errorf("cutoff %v", r.Cutoff)
				}
			case *factoryv1.ApplyRetentionResponse:
				checkSkips(t, "skipped_tags", r.SkippedTagsTotal, r.SkippedTags, r.SkippedTagsTruncated)
				checkSkips(t, "skipped_manifests", r.SkippedManifestsTotal, r.SkippedManifests, r.SkippedManifestsTruncated)
				if (r.QueuedGcBlobs != nil) != (v.ID == "apply-known-zero") {
					t.Errorf("queued_gc_blobs is %v", r.QueuedGcBlobs)
				}
			}
		})
	}
}

func checkRetentionPolicy(t *testing.T, p *factoryv1.RetentionPolicy) {
	t.Helper()
	want := p.FortDefault
	if p.Source == retentionCustom {
		want = p.CustomRule
	}
	if (p.CustomRule != nil) != (p.Source == retentionCustom) || want == nil || !proto.Equal(p.EffectiveRule, want) ||
		p.Revision < 1 || p.FortDefaultRevision < 1 {
		t.Errorf("inconsistent policy %v", p)
	}
}

func TestRetentionRequests(t *testing.T) {
	routes := map[string]string{
		"PUT /api/v1/retention-policy":                                "UpdateFortRetentionPolicyRequest",
		"PUT /api/v1/repositories/{image_repo_id}/retention-policy":   "UpdateRetentionPolicyRequest",
		"POST /api/v1/repositories/{image_repo_id}/retention/preview": "PreviewRetentionRequest",
		"POST /api/v1/repositories/{image_repo_id}/retention/apply":   "ApplyRetentionRequest",
	}
	accepted := map[string]bool{}
	for _, v := range loadRetentionVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			if got := string(m.ProtoReflect().Descriptor().Name()); got != routes[v.Route] {
				t.Errorf("%s takes %s, not %s", v.Route, routes[v.Route], got)
			}
			field, status, code := retentionBadField(t, m), 200, ""
			if field != "" {
				status, code = 400, retentionInvalid.String()
			} else {
				accepted[v.Route] = true
			}
			if field != v.Field || status != v.Status || code != v.Error {
				t.Errorf("%d %s %q, want %d %s %q", status, code, field, v.Status, v.Error, v.Field)
			}
		})
	}
	if len(accepted) != len(routes) {
		t.Errorf("accepted requests for %d of %d routes", len(accepted), len(routes))
	}
}

// TestRetentionUnknownSource checks that a source from a newer version is never
// taken for a known one.
func TestRetentionUnknownSource(t *testing.T) {
	for _, value := range []string{`"FROM_THE_FUTURE"`, `99`} {
		var r factoryv1.UpdateRetentionPolicyRequest
		if err := wire.Unmarshal([]byte(`{"source":`+value+`,"rule":{},"expected_revision":"1"}`), &r); err != nil {
			t.Fatal(err)
		}
		if got := retentionBadField(t, &r); got != "source" {
			t.Errorf("source %s: refused field %q", value, got)
		}
	}
}

// compareAge compares two times in full. An unknown one is the oldest.
func compareAge(a, b *timestamppb.Timestamp) int {
	if a == nil || b == nil {
		return cmp.Compare(btoi(a != nil), btoi(b != nil))
	}
	return a.AsTime().Compare(b.AsTime())
}

func btoi(b bool) int {
	if b {
		return 1
	}
	return 0
}

// oldestFirst is the order of candidates in a preview.
func oldestFirst(a, b *factoryv1.RetentionTagCandidate) int {
	return cmp.Or(compareAge(a.UpdatedAt, b.UpdatedAt), cmp.Compare(a.Tag, b.Tag))
}

// retentionSelect gives the tags that a rule doesn't keep, in list order. tags are
// all tags of the repository; cutoff is nil without an age criterion.
func retentionSelect(rule *factoryv1.RetentionRule, cutoff *time.Time, tags []*factoryv1.RetentionTagCandidate, protected func(*factoryv1.RetentionTagCandidate) bool) []*factoryv1.RetentionTagCandidate {
	newest := slices.Clone(tags)
	slices.SortFunc(newest, func(a, b *factoryv1.RetentionTagCandidate) int {
		return cmp.Or(compareAge(b.UpdatedAt, a.UpdatedAt), cmp.Compare(a.Tag, b.Tag))
	})
	newest = newest[:min(len(newest), int(rule.KeepLastTags))]
	out := slices.DeleteFunc(slices.Clone(tags), func(c *factoryv1.RetentionTagCandidate) bool {
		young := cutoff != nil && (c.UpdatedAt == nil || c.UpdatedAt.AsTime().After(*cutoff))
		return young || slices.Contains(newest, c) || protected(c)
	})
	slices.SortFunc(out, oldestFirst)
	return out
}

func tagNames(tags []*factoryv1.RetentionTagCandidate) []string {
	names := []string{}
	for _, c := range tags {
		names = append(names, c.Tag)
	}
	return names
}

// TestRetentionSelections computes the candidate tags from the rule.
func TestRetentionSelections(t *testing.T) {
	for _, v := range loadRetentionVectors(t).Selections {
		t.Run(v.ID, func(t *testing.T) {
			rule := retentionDecode[*factoryv1.RetentionRule](t, v.Rule)
			if !previewRuleOK(rule) {
				t.Fatal("the rule can't be previewed")
			}
			var cutoff *time.Time
			if rule.MaxAgeDays > 0 {
				// Days of 24 hours in UTC. Unlike a time.Duration this can't overflow.
				at := v.AsOf.UTC().AddDate(0, 0, -int(rule.MaxAgeDays))
				cutoff = &at
			}
			if (v.Cutoff != nil) != (cutoff != nil) || cutoff != nil && (!v.Cutoff.Equal(*cutoff) || timestamppb.New(*cutoff).CheckValid() != nil) {
				t.Errorf("cutoff %v, want %v", v.Cutoff, cutoff)
			}
			tags := retentionDecodeAll[*factoryv1.RetentionTagCandidate](t, v.Tags)
			got := tagNames(retentionSelect(rule, cutoff, tags, func(c *factoryv1.RetentionTagCandidate) bool {
				return slices.Contains(v.Protected, c.Digest)
			}))
			if !slices.Equal(got, v.Candidates) {
				t.Errorf("candidates %v, want %v", got, v.Candidates)
			}
		})
	}
}

// TestRetentionPolicySequences runs changes of both policies against a small
// model of their revisions.
func TestRetentionPolicySequences(t *testing.T) {
	for _, seq := range loadRetentionVectors(t).PolicySequences {
		t.Run(seq.ID, func(t *testing.T) {
			p := &factoryv1.RetentionPolicy{
				FactoryId: "fac_01", ImageRepoId: "repo_01", Source: retentionDefault, Revision: 1,
				FortDefault: &factoryv1.RetentionRule{}, FortDefaultRevision: 1,
			}
			for i, s := range seq.Steps {
				var field string
				var current int64
				if s.Op == "update_fort" {
					r := retentionDecode[*factoryv1.UpdateFortRetentionPolicyRequest](t, s.Body)
					if r.ExpectedRevision != p.FortDefaultRevision {
						field, current = "expected_revision", p.FortDefaultRevision
					} else {
						p.FortDefault = r.Rule
						p.FortDefaultRevision++
					}
				} else {
					r := retentionDecode[*factoryv1.UpdateRetentionPolicyRequest](t, s.Body)
					if bad := retentionBadField(t, r); bad != "" {
						t.Fatalf("step %d: invalid %s", i, bad)
					}
					switch {
					case r.ExpectedRevision != p.Revision:
						field, current = "expected_revision", p.Revision
					case r.Source == retentionDefault && r.ExpectedFortDefaultRevision != p.FortDefaultRevision:
						field, current = "expected_fort_default_revision", p.FortDefaultRevision
					default:
						p.Source, p.CustomRule = r.Source, r.Rule
						p.Revision++
					}
				}
				p.EffectiveRule = p.FortDefault
				if p.CustomRule != nil {
					p.EffectiveRule = p.CustomRule
				}
				if want := retentionDecode[*factoryv1.RetentionPolicy](t, s.Policy); !proto.Equal(p, want) {
					t.Errorf("step %d: policy\n got %v\nwant %v", i, p, want)
				}
				if field == "" {
					if s.Status != 200 || s.Error != nil {
						t.Errorf("step %d is accepted, want %d", i, s.Status)
					}
					continue
				}
				e := retentionDecode[*factoryv1.FactoryError](t, s.Error)
				if s.Status != 409 || e.Code != retentionStale || e.Field != field || e.CurrentRevision != current {
					t.Errorf("step %d: %d %v, want stale %s, current %d", i, s.Status, e, field, current)
				}
			}
		})
	}
}

// TestRetentionPreviews checks that all pages are of one snapshot and give each
// candidate once, in order.
func TestRetentionPreviews(t *testing.T) {
	for _, seq := range loadRetentionVectors(t).Previews {
		t.Run(seq.ID, func(t *testing.T) {
			saved := retentionDecode[*factoryv1.RetentionRule](t, seq.SavedRule)
			var first *factoryv1.PreviewRetentionResponse
			var firstRule *factoryv1.RetentionRule
			var tags []*factoryv1.RetentionTagCandidate
			var manifests []*factoryv1.RetentionManifestCandidate
			next := ""
			for i, c := range seq.Calls {
				req := retentionDecode[*factoryv1.PreviewRetentionRequest](t, c.Request)
				rule := saved
				if req.CandidateRule != nil {
					rule = req.CandidateRule
				}
				if req.PageToken == "" {
					firstRule = req.CandidateRule
				}
				status, field := 200, ""
				switch {
				case !previewRuleOK(rule), !proto.Equal(req.CandidateRule, firstRule):
					status, field = 400, "candidate_rule"
				case req.PageToken != "" && !c.At.Before(first.ExpiresAt.AsTime()):
					status, field = 409, "page_token"
				}
				if status != c.Status {
					t.Fatalf("call %d: %d, want %d", i, status, c.Status)
				}
				if status != 200 {
					e := retentionDecode[*factoryv1.FactoryError](t, c.Body)
					if factoryStatus[e.Code] != status || e.Field != field || e.CurrentRevision != 0 {
						t.Errorf("call %d: %v, want field %s", i, e, field)
					}
					continue
				}
				got := retentionDecode[*factoryv1.PreviewRetentionResponse](t, c.Body)
				if req.PageToken != next {
					t.Errorf("call %d: page_token %q, want %q", i, req.PageToken, next)
				}
				if len(got.Tags)+len(got.Manifests) > int(req.PageSize) {
					t.Errorf("call %d: more than page_size", i)
				}
				if len(got.Tags) > 0 && len(manifests) > 0 {
					t.Errorf("call %d: tags after manifests", i)
				}
				tags, manifests, next = append(tags, got.Tags...), append(manifests, got.Manifests...), got.NextPageToken
				if (got.PreviewToken == "") != (req.CandidateRule != nil) {
					t.Errorf("call %d: preview_token %q", i, got.PreviewToken)
				}
				if !proto.Equal(got.EffectiveRule, rule) {
					t.Errorf("call %d: rule %v", i, got.EffectiveRule)
				}
				got.Tags, got.Manifests, got.NextPageToken = nil, nil, ""
				if first == nil {
					first = got
				} else if !proto.Equal(got, first) {
					t.Errorf("call %d is of another snapshot:\n got %v\nwant %v", i, got, first)
				}
			}
			if first == nil {
				return
			}
			var size int64
			for _, m := range manifests {
				size += m.SizeBytes
			}
			if next != "" || int64(len(tags)) != first.TotalTags || int64(len(manifests)) != first.TotalManifests || size != first.ManifestBytes {
				t.Errorf("pages have %d tags and %d manifests of %d bytes, totals are %v", len(tags), len(manifests), size, first)
			}
			if !slices.IsSortedFunc(tags, oldestFirst) || !slices.IsSortedFunc(manifests, func(a, b *factoryv1.RetentionManifestCandidate) int { return cmp.Compare(a.Digest, b.Digest) }) {
				t.Error("candidates are out of order")
			}
		})
	}
}

// mayOnRepository says whether a caller has registry:read or registry:admin on the
// repository, from a grant on it, its namespace or the Factory.
func mayOnRepository(grants []string, permission string) bool {
	return slices.ContainsFunc([]string{"repository", "namespace", "factory"}, func(scope string) bool {
		return slices.Contains(grants, scope+":registry:admin") || slices.Contains(grants, scope+":registry:"+permission)
	})
}

// seesEffects says whether a caller may learn the effect of other repositories.
func seesEffects(grants []string) bool {
	return mayOnRepository(grants, "admin") &&
		(slices.Contains(grants, "factory:registry:admin") || slices.Contains(grants, "factory:registry:gc"))
}

// TestRetentionApplies runs applies against a small model of the checks, in the
// order that ApplyRetentionRequest gives.
func TestRetentionApplies(t *testing.T) {
	for _, v := range loadRetentionVectors(t).Applies {
		t.Run(v.ID, func(t *testing.T) { testRetentionApplies(t, v.Snapshot, v.Sequences) })
	}
}

func testRetentionApplies(t *testing.T, snap retentionSnapshot, sequences []retentionSequence) {
	rule := retentionDecode[*factoryv1.RetentionRule](t, snap.Rule)
	all := retentionDecodeAll[*factoryv1.RetentionTagCandidate](t, snap.RepositoryTags)
	tags := retentionDecodeAll[*factoryv1.RetentionTagCandidate](t, snap.Tags)
	manifests := retentionDecodeAll[*factoryv1.RetentionManifestCandidate](t, snap.Manifests)
	unprotected := func(*factoryv1.RetentionTagCandidate) bool { return false }
	if got, want := tagNames(retentionSelect(rule, snap.Cutoff, all, unprotected)), tagNames(tags); !slices.Equal(got, want) {
		t.Fatalf("the snapshot has candidates %v, the rule gives %v", want, got)
	}
	for _, seq := range sequences {
		t.Run(seq.ID, func(t *testing.T) {
			present := map[string]*factoryv1.RetentionTagCandidate{}
			gone, held := map[string]bool{}, map[string]bool{}
			for _, c := range all {
				present[c.Tag] = c
			}
			policyChanged := false
			type outcome struct {
				token string
				body  *factoryv1.ApplyRetentionResponse
			}
			recorded := map[string]outcome{}

			apply := func(c retentionCall, r *factoryv1.ApplyRetentionRequest) (*factoryv1.ApplyRetentionResponse, factoryv1.FactoryErrorCode) {
				if !mayOnRepository(c.Grants, "admin") {
					if mayOnRepository(c.Grants, "read") {
						return nil, factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_PERMISSION_DENIED
					}
					return nil, factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND
				}
				if retentionBadField(t, r) != "" {
					return nil, retentionInvalid
				}
				if old, ok := recorded[r.IdempotencyKey]; ok {
					if old.token != r.PreviewToken {
						return nil, factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_IDEMPOTENCY_CONFLICT
					}
					return old.body, 0
				}
				if policyChanged || !c.At.Before(snap.ExpiresAt) {
					return nil, retentionStale
				}
				out := &factoryv1.ApplyRetentionResponse{
					FactoryId: "fac_01", ImageRepoId: "repo_01",
					QueuedGcBlobs: &snap.QueuedGCBlobs, QueuedGcBlobBytes: &snap.QueuedGCBlobBytes,
				}
				// By the rule and cutoff of the snapshot, but the tags of now.
				eligible := tagNames(retentionSelect(rule, snap.Cutoff, slices.Collect(maps.Values(present)),
					func(c *factoryv1.RetentionTagCandidate) bool { return held[c.Tag] }))
				needed := maps.Clone(held)
				for _, now := range present {
					if !slices.ContainsFunc(tags, func(c *factoryv1.RetentionTagCandidate) bool { return c.Tag == now.Tag }) {
						needed[now.Digest] = true
					}
				}
				for _, cand := range tags {
					switch now, ok := present[cand.Tag]; {
					case ok && (!proto.Equal(now, cand) || !slices.Contains(eligible, cand.Tag)):
						return nil, retentionStale
					case !ok:
						out.SkippedTags = append(out.SkippedTags, cand.Tag)
						out.SkippedTagsTotal++
					default:
						out.DeletedTags++
					}
				}
				for _, cand := range manifests {
					switch {
					case !gone[cand.Digest] && needed[cand.Digest]:
						return nil, retentionStale
					case gone[cand.Digest]:
						out.SkippedManifests = append(out.SkippedManifests, cand.Digest)
						out.SkippedManifestsTotal++
					default:
						out.DeletedManifests++
						out.DeletedManifestBytes += cand.SizeBytes
					}
				}
				for _, cand := range tags {
					delete(present, cand.Tag)
				}
				for _, cand := range manifests {
					gone[cand.Digest] = true
				}
				recorded[r.IdempotencyKey] = outcome{r.PreviewToken, out}
				return out, 0
			}

			for i, c := range seq.Calls {
				for _, change := range c.Before {
					for what, value := range change {
						switch what {
						case "revision":
							policyChanged = policyChanged || value != snap.Revision
						case "fort_default_revision":
							policyChanged = policyChanged || value != snap.FortDefaultRevision
						case "tag":
							delete(present, value)
							if change["digest"] == "" {
								break
							}
							at, err := time.Parse(time.RFC3339Nano, change["updated_at"])
							if err != nil {
								t.Fatal(err)
							}
							present[value] = &factoryv1.RetentionTagCandidate{Tag: value, Digest: change["digest"], UpdatedAt: timestamppb.New(at)}
						case "digest", "updated_at":
						case "delete_manifest":
							gone[value] = true
						case "protect_tag", "need_manifest":
							held[value] = true
						default:
							t.Fatalf("unknown change %s", what)
						}
					}
				}
				body, code := apply(c, retentionDecode[*factoryv1.ApplyRetentionRequest](t, c.Request))
				if left := slices.Sorted(maps.Keys(present)); !slices.Equal(left, c.TagsLeft) {
					t.Errorf("call %d leaves tags %v, want %v", i, left, c.TagsLeft)
				}
				got := decodeStrict(t, c.Type, c.Body)
				checkBinary(t, got)
				if code != 0 {
					e, ok := got.(*factoryv1.FactoryError)
					if !ok || e.Code != code || c.Status != factoryStatus[code] {
						t.Fatalf("call %d: %d %v, want %s", i, c.Status, got, code)
					}
					if (e.Field == "preview_token") != (code == retentionStale) || e.CurrentRevision != 0 {
						t.Errorf("call %d: %v", i, e)
					}
					continue
				}
				want := proto.Clone(body).(*factoryv1.ApplyRetentionResponse)
				if !seesEffects(c.Grants) {
					want.QueuedGcBlobs, want.QueuedGcBlobBytes = nil, nil
				}
				if c.Status != 200 || !proto.Equal(got, want) {
					t.Errorf("call %d: %d\n got %v\nwant %v", i, c.Status, got, want)
				}
			}
		})
	}
}

// TestRetentionHiddenReferences checks that only callers with the right to it can
// tell whether another repository refers to the same blobs.
func TestRetentionHiddenReferences(t *testing.T) {
	v := loadRetentionVectors(t).HiddenReferences
	restricted := func(answers []retentionCall) []any {
		var out []any
		for _, a := range answers {
			if !seesEffects(a.Grants) {
				var body any
				if err := json.Unmarshal(a.Body, &body); err != nil {
					t.Fatal(err)
				}
				out = append(out, []any{a.Grants, a.Type, body})
			}
		}
		return out
	}
	base := restricted(v.Scenarios[0].Answers)
	if len(base) == 0 {
		t.Fatal("no restricted answers")
	}
	for _, s := range v.Scenarios {
		t.Run(s.ID, func(t *testing.T) {
			if got := restricted(s.Answers); !reflect.DeepEqual(got, base) {
				t.Errorf("restricted answers differ:\n got %v\nwant %v", got, base)
			}
			var blobs, blobBytes int64
			for digest, size := range v.Blobs {
				if slices.Contains(s.ReferencedElsewhere, digest) {
					continue
				}
				n, err := strconv.ParseInt(size, 10, 64)
				if err != nil {
					t.Fatal(err)
				}
				blobs++
				blobBytes += n
			}
			gated := map[protoreflect.Name]int64{
				"estimated_reclaimable_bytes": v.ManifestBytes + blobBytes,
				"queued_gc_blobs":             blobs,
				"queued_gc_blob_bytes":        blobBytes,
			}
			for i, a := range s.Answers {
				m := decodeStrict(t, a.Type, a.Body)
				checkBinary(t, m)
				found := 0
				for name, want := range gated {
					fd := m.ProtoReflect().Descriptor().Fields().ByName(name)
					if fd == nil {
						continue
					}
					found++
					if has := m.ProtoReflect().Has(fd); has != seesEffects(a.Grants) {
						t.Errorf("answer %d for %v: %s sent %v", i, a.Grants, name, has)
					} else if got := m.ProtoReflect().Get(fd).Int(); has && got != want {
						t.Errorf("answer %d: %s is %d, want %d", i, name, got, want)
					}
				}
				if found == 0 {
					t.Errorf("answer %d has no gated field", i)
				}
			}
		})
	}
}

// TestRetentionTimestamps guards the vectors' notation of an unknown age.
func TestRetentionTimestamps(t *testing.T) {
	unknown, err := wire.Marshal(&factoryv1.RetentionTagCandidate{Tag: "a"})
	if err != nil {
		t.Fatal(err)
	}
	epoch, err := wire.Marshal(&factoryv1.RetentionTagCandidate{Tag: "a", UpdatedAt: &timestamppb.Timestamp{}})
	if err != nil {
		t.Fatal(err)
	}
	if string(unknown) != `{"tag":"a"}` || string(epoch) == string(unknown) {
		t.Errorf("unknown age %s, epoch %s", unknown, epoch)
	}
}
