package wire_test

import (
	"cmp"
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	factoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/factory/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// orUnavailable is a value of the vectors, or the string "unavailable".
type orUnavailable[T any] struct {
	value       T
	unavailable bool
}

func (o *orUnavailable[T]) UnmarshalJSON(b []byte) error {
	if string(b) == `"unavailable"` {
		o.unavailable = true
		return nil
	}
	return json.Unmarshal(b, &o.value)
}

type buildDispatch struct {
	RepoID           string  `json:"repo_id"`
	NexusAuthority   string  `json:"nexus_authority"`
	BuildJobID       string  `json:"build_job_id"`
	Attempts         []int32 `json:"attempts"`
	OutputKey        string  `json:"output_key"`
	CommitSha        string  `json:"commit_sha"`
	WorkflowRef      string  `json:"workflow_ref"`
	WorkflowRevision string  `json:"workflow_revision"`
	BuilderIdentity  string  `json:"builder_identity"`
	FactoryID        string  `json:"factory_id"`
	NamespaceID      string  `json:"namespace_id"`
	ImageRepoID      string  `json:"image_repo_id"`
}

type buildReceiptCall struct {
	Caller                   string                  `json:"caller"`
	CombineGrants            []string                `json:"combine_grants"`
	FactoryGrants            orUnavailable[[]string] `json:"factory_grants"`
	Route                    string                  `json:"route"`
	Repo                     string                  `json:"repo"`
	Repositories             map[string]string       `json:"repositories"`
	ReceiptID                string                  `json:"receipt_id"`
	CommitSha                string                  `json:"commit_sha"`
	PageSize                 int                     `json:"page_size"`
	PageToken                string                  `json:"page_token"`
	Request                  json.RawMessage         `json:"request"`
	Now                      string                  `json:"now"`
	NexusAuthorities         map[string]string       `json:"nexus_authorities"`
	NexusJob                 orUnavailable[string]   `json:"nexus_job"`
	FactoryImages            orUnavailable[[]string] `json:"factory_images"`
	DeletedImageRepositories []string                `json:"deleted_image_repositories"`
	Status                   int                     `json:"status"`
	Type                     string                  `json:"type"`
	Body                     json.RawMessage         `json:"body"`
}

type buildReceiptSequence struct {
	ID    string             `json:"id"`
	Calls []buildReceiptCall `json:"calls"`
}

type buildReceiptVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Requests []struct {
		ID    string          `json:"id"`
		Type  string          `json:"type"`
		Body  json.RawMessage `json:"body"`
		Field string          `json:"field"`
	} `json:"requests"`
	Errors []struct {
		Status int             `json:"status"`
		Body   json.RawMessage `json:"body"`
	} `json:"errors"`
	World struct {
		Repositories     map[string]string          `json:"repositories"`
		NexusAuthorities map[string]string          `json:"nexus_authorities"`
		Dispatches       []buildDispatch            `json:"dispatches"`
		Jobs             map[string]json.RawMessage `json:"jobs"`
		Images           map[string]json.RawMessage `json:"images"`
	} `json:"world"`
	Sequences  []buildReceiptSequence `json:"sequences"`
	SameAnswer [][2]string            `json:"same_answer"`
}

func loadBuildReceiptVectors(t *testing.T) buildReceiptVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/build_receipts.json")
	if err != nil {
		t.Fatal(err)
	}
	var v buildReceiptVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Requests) == 0 || len(v.Errors) == 0 || len(v.Sequences) == 0 || len(v.SameAnswer) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

// buildReceiptStatus is the HTTP status of each code, as build_receipt.proto
// documents it.
var buildReceiptStatus = map[combinev1.BuildReceiptErrorCode]int{
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INVALID_ARGUMENT:          400,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_UNAUTHENTICATED:           401,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_PERMISSION_DENIED:         403,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_REPOSITORY_NOT_FOUND:      404,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_BUILD_NOT_FOUND:           404,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_RECEIPT_NOT_FOUND:         404,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_IDEMPOTENCY_CONFLICT:      409,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_OUTPUT_CONFLICT:           409,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_ATTEMPT_MISMATCH:          409,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_BUILD_NOT_DONE:            409,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISSING:          422,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISMATCH:         422,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_IMAGE_NOT_FOUND:           422,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INTERNAL:                  500,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_AUTHORIZATION_UNAVAILABLE: 503,
	combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_UNAVAILABLE:      503,
}

// verifyRequestField names the first field that breaks a rule.
func verifyRequestField(r *combinev1.VerifyBuildReceiptRequest) string {
	switch {
	case r.IdempotencyKey == "" || len(r.IdempotencyKey) > 128:
		return "idempotency_key"
	case r.BuildJobId == "":
		return "build_job_id"
	case r.Attempt < 1:
		return "attempt"
	case r.OutputKey == "":
		return "output_key"
	}
	return ""
}

func TestBuildReceiptMessages(t *testing.T) {
	for _, v := range loadBuildReceiptVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			if r, ok := m.(*combinev1.BuildReceipt); ok {
				hex, prefixed := strings.CutPrefix(r.Digest, "sha256:")
				if !fullCommit.MatchString(r.CommitSha) || !fullCommit.MatchString(r.WorkflowRevision) || !prefixed || !hexSHA256.MatchString(hex) {
					t.Errorf("not immutable: %v", r)
				}
			}
		})
	}
}

func TestBuildReceiptRequests(t *testing.T) {
	for _, v := range loadBuildReceiptVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			r := decodeStrict(t, v.Type, v.Body).(*combinev1.VerifyBuildReceiptRequest)
			checkBinary(t, r)
			if got := verifyRequestField(r); got != v.Field {
				t.Errorf("refused for %q, want %q", got, v.Field)
			}
		})
	}
	// The request says where to look and nothing about what is found there.
	descriptor := (&combinev1.VerifyBuildReceiptRequest{}).ProtoReflect().Descriptor().Fields()
	var fields []string
	for i := range descriptor.Len() {
		fields = append(fields, string(descriptor.Get(i).Name()))
	}
	if want := []string{"idempotency_key", "build_job_id", "attempt", "output_key"}; !slices.Equal(fields, want) {
		t.Errorf("request fields %v, want %v", fields, want)
	}
}

func TestBuildReceiptErrors(t *testing.T) {
	seen := map[combinev1.BuildReceiptErrorCode]bool{}
	for _, v := range loadBuildReceiptVectors(t).Errors {
		e := decodeStrict(t, "workfort.combine.v1.BuildReceiptError", v.Body).(*combinev1.BuildReceiptError)
		checkBinary(t, e)
		seen[e.Code] = true
		if buildReceiptStatus[e.Code] != v.Status {
			t.Errorf("%s: status %d, want %d", e.Code, v.Status, buildReceiptStatus[e.Code])
		}
		switch e.Code {
		case combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INVALID_ARGUMENT,
			combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISSING,
			combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISMATCH:
			if e.Field == "" {
				t.Errorf("%s without field", e.Code)
			}
		default:
			if e.Field != "" {
				t.Errorf("%s with field %q", e.Code, e.Field)
			}
		}
	}
	for n, name := range combinev1.BuildReceiptErrorCode_name {
		if n != 0 && !seen[combinev1.BuildReceiptErrorCode(n)] {
			t.Errorf("no vector has %s", name)
		}
	}
}

// receiptRefusal is an answer without a receipt.
type receiptRefusal struct {
	code  combinev1.BuildReceiptErrorCode
	field string
}

type receiptPosition struct {
	caller, repoID, commit string
	last                   *combinev1.BuildReceipt
}

type receiptReplay struct {
	request *combinev1.VerifyBuildReceiptRequest
	status  int
	receipt *combinev1.BuildReceipt
}

// receiptModel is a small Combine that follows the rules of
// build_receipt.proto.
type receiptModel struct {
	dispatches []buildDispatch
	jobs       map[string]*nexusv1.Job
	images     map[string]*factoryv1.ImageManifest
	names      map[string]string
	nexuses    map[string]string
	receipts   []*combinev1.BuildReceipt
	replays    map[string]receiptReplay
	pages      map[string]receiptPosition
}

// mayRead says what the Factory with that ID answers about the caller's own
// registry:read. The other IDs are only unique within it.
func (c buildReceiptCall) mayRead(factoryID, namespaceID, imageRepoID string) bool {
	grants := c.FactoryGrants.value
	repository := factoryID + "/" + imageRepoID
	return slices.Contains(grants, "namespace:"+factoryID+"/"+namespaceID) ||
		slices.Contains(grants, "repository:"+repository) && !slices.Contains(c.DeletedImageRepositories, repository)
}

// evidence checks the job and the image against the dispatch record.
func (m *receiptModel) evidence(c buildReceiptCall, d buildDispatch, attempt int32) (digest, mediaType string, refusal *receiptRefusal) {
	missing := func(field string) (string, string, *receiptRefusal) {
		return "", "", &receiptRefusal{combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISSING, field}
	}
	mismatch := func(field string) (string, string, *receiptRefusal) {
		return "", "", &receiptRefusal{combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_MISMATCH, field}
	}
	refuse := func(code combinev1.BuildReceiptErrorCode) (string, string, *receiptRefusal) {
		return "", "", &receiptRefusal{code: code}
	}
	if !slices.Contains(d.Attempts, attempt) {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_ATTEMPT_MISMATCH)
	}
	// Only the Nexus of the record is asked, never another one that is configured.
	nexuses := m.nexuses
	if c.NexusAuthorities != nil {
		nexuses = c.NexusAuthorities
	}
	proven, configured := nexuses[d.NexusAuthority]
	if d.NexusAuthority == "" || !configured {
		return missing("nexus_authority")
	}
	if c.NexusJob.unavailable {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_UNAVAILABLE)
	}
	job := m.jobs[c.NexusJob.value]
	sink := job.GetSinkReceipt()
	image := sink.GetOciImage()
	switch {
	case proven != d.NexusAuthority:
		return mismatch("nexus_authority")
	case job == nil:
		return missing("job")
	case job.Id != d.BuildJobID:
		return mismatch("job.id")
	case job.Attempt != attempt:
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_ATTEMPT_MISMATCH)
	case job.State != "done":
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_BUILD_NOT_DONE)
	case job.ResolvedSourceCommit == "":
		return missing("resolved_source_commit")
	case job.ResolvedSourceCommit != d.CommitSha:
		return mismatch("resolved_source_commit")
	case sink == nil:
		return missing("sink_receipt")
	case sink.Type != "oci-image":
		return mismatch("sink_receipt.type")
	case image == nil:
		return missing("sink_receipt.oci_image")
	case !hexSHA256.MatchString(sink.Digest):
		return mismatch("sink_receipt.digest")
	}
	for _, f := range []struct{ name, got, want string }{
		{"registry_id", image.RegistryId, d.FactoryID},
		{"namespace_id", image.NamespaceId, d.NamespaceID},
		{"image_repo_id", image.ImageRepoId, d.ImageRepoID},
		{"output_key", image.OutputKey, d.OutputKey},
		{"media_type", image.MediaType, image.MediaType},
		{"manifest_digest", image.ManifestDigest, "sha256:" + sink.Digest},
	} {
		if f.got == "" {
			return missing("sink_receipt.oci_image." + f.name)
		}
		if f.got != f.want {
			return mismatch("sink_receipt.oci_image." + f.name)
		}
	}
	if c.FactoryImages.unavailable {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_EVIDENCE_UNAVAILABLE)
	}
	for _, key := range c.FactoryImages.value {
		stored := m.images[key]
		if stored.ImageRepoId != d.ImageRepoID || stored.Digest != image.ManifestDigest {
			continue
		}
		switch {
		case stored.FactoryId != d.FactoryID:
			return mismatch("factory_id")
		case stored.NamespaceId != d.NamespaceID:
			return mismatch("namespace_id")
		case stored.MediaType != image.MediaType:
			return mismatch("media_type")
		}
		return image.ManifestDigest, image.MediaType, nil
	}
	return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_IMAGE_NOT_FOUND)
}

// answer computes the answer of a call. newID and nextToken are what the vector
// has where Combine is free to choose.
func (m *receiptModel) answer(t *testing.T, c buildReceiptCall, newID, nextToken string) (int, proto.Message, *receiptRefusal) {
	refuse := func(code combinev1.BuildReceiptErrorCode, field string) (int, proto.Message, *receiptRefusal) {
		return buildReceiptStatus[code], nil, &receiptRefusal{code, field}
	}
	if c.Caller == "" {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_UNAUTHENTICATED, "")
	}
	names := m.names
	if c.Repositories != nil {
		names = c.Repositories
	}
	repoID, exists := names[c.Repo]
	if !exists || !slices.Contains(c.CombineGrants, "repo:read:"+repoID) {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_REPOSITORY_NOT_FOUND, "")
	}
	visible := slices.DeleteFunc(slices.Clone(m.receipts), func(r *combinev1.BuildReceipt) bool {
		return r.RepoId != repoID || !c.mayRead(r.FactoryId, r.NamespaceId, r.ImageRepoId)
	})
	switch c.Route {
	case "GET /api/v1/repos/{repo}/build-receipts/{receipt_id}":
		if c.FactoryGrants.unavailable {
			return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_AUTHORIZATION_UNAVAILABLE, "")
		}
		for _, r := range visible {
			if r.ReceiptId == c.ReceiptID {
				return 200, r, nil
			}
		}
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_RECEIPT_NOT_FOUND, "")

	case "GET /api/v1/repos/{repo}/build-receipts":
		if c.CommitSha != "" && !fullCommit.MatchString(c.CommitSha) {
			return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INVALID_ARGUMENT, "commit_sha")
		}
		at := receiptPosition{caller: c.Caller, repoID: repoID, commit: c.CommitSha}
		var after *combinev1.BuildReceipt
		if c.PageToken != "" {
			from := m.pages[c.PageToken]
			after, from.last = from.last, nil
			if after == nil || from != at {
				return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INVALID_ARGUMENT, "page_token")
			}
		}
		if c.FactoryGrants.unavailable {
			return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_AUTHORIZATION_UNAVAILABLE, "")
		}
		order := func(a, b *combinev1.BuildReceipt) int {
			return cmp.Or(b.VerifiedAt.AsTime().Compare(a.VerifiedAt.AsTime()), strings.Compare(a.ReceiptId, b.ReceiptId))
		}
		slices.SortFunc(visible, order)
		visible = slices.DeleteFunc(visible, func(r *combinev1.BuildReceipt) bool {
			return c.CommitSha != "" && r.CommitSha != c.CommitSha || after != nil && order(r, after) <= 0
		})
		page := &combinev1.ListBuildReceiptsResponse{Receipts: visible}
		if c.PageSize > 0 && len(visible) > c.PageSize {
			page.Receipts, page.NextPageToken = visible[:c.PageSize], nextToken
			if nextToken == "" {
				t.Error("more follows, but there is no next_page_token")
			}
			at.last = visible[c.PageSize-1]
			m.pages[nextToken] = at
		}
		return 200, page, nil

	case "POST /api/v1/repos/{repo}/build-receipts/verify":
	default:
		t.Fatalf("no model for %s", c.Route)
	}

	if !slices.Contains(c.CombineGrants, "build_receipt:verify:"+repoID) {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_PERMISSION_DENIED, "")
	}
	req := decodeStrict(t, "workfort.combine.v1.VerifyBuildReceiptRequest", c.Request).(*combinev1.VerifyBuildReceiptRequest)
	if field := verifyRequestField(req); field != "" {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_INVALID_ARGUMENT, field)
	}
	if c.FactoryGrants.unavailable {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_AUTHORIZATION_UNAVAILABLE, "")
	}
	at := slices.IndexFunc(m.dispatches, func(d buildDispatch) bool {
		return d.RepoID == repoID && d.BuildJobID == req.BuildJobId && d.OutputKey == req.OutputKey
	})
	if at < 0 || !c.mayRead(m.dispatches[at].FactoryID, m.dispatches[at].NamespaceID, m.dispatches[at].ImageRepoID) {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_BUILD_NOT_FOUND, "")
	}
	d := m.dispatches[at]
	key := c.Caller + " " + repoID + " " + req.IdempotencyKey
	if earlier, ok := m.replays[key]; ok {
		if !proto.Equal(earlier.request, req) {
			return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_IDEMPOTENCY_CONFLICT, "")
		}
		return earlier.status, earlier.receipt, nil
	}
	digest, mediaType, refusal := m.evidence(c, d, req.Attempt)
	if refusal != nil {
		return refuse(refusal.code, refusal.field)
	}
	status := 200
	at = slices.IndexFunc(m.receipts, func(r *combinev1.BuildReceipt) bool {
		return r.RepoId == repoID && r.BuildJobId == req.BuildJobId && r.Attempt == req.Attempt && r.OutputKey == req.OutputKey
	})
	if at < 0 {
		if newID == "" || slices.ContainsFunc(m.receipts, func(r *combinev1.BuildReceipt) bool { return r.ReceiptId == newID }) {
			t.Errorf("receipt_id %q isn't a new one", newID)
		}
		var now timestamppb.Timestamp
		if err := wire.Unmarshal([]byte(`"`+c.Now+`"`), &now); err != nil {
			t.Fatal(err)
		}
		status, at = 201, len(m.receipts)
		m.receipts = append(m.receipts, &combinev1.BuildReceipt{
			ReceiptId: newID, RepoId: repoID, CommitSha: d.CommitSha, BuildJobId: d.BuildJobID, Attempt: req.Attempt, OutputKey: d.OutputKey,
			WorkflowRef: d.WorkflowRef, WorkflowRevision: d.WorkflowRevision, BuilderIdentity: d.BuilderIdentity,
			FactoryId: d.FactoryID, NamespaceId: d.NamespaceID, ImageRepoId: d.ImageRepoID, Digest: digest, MediaType: mediaType, VerifiedAt: &now,
		})
	} else if m.receipts[at].Digest != digest || m.receipts[at].MediaType != mediaType {
		return refuse(combinev1.BuildReceiptErrorCode_BUILD_RECEIPT_ERROR_CODE_OUTPUT_CONFLICT, "")
	}
	m.replays[key] = receiptReplay{req, status, m.receipts[at]}
	return status, m.receipts[at], nil
}

// TestBuildReceiptSequences computes each answer from the state at the time of
// the call.
func TestBuildReceiptSequences(t *testing.T) {
	v := loadBuildReceiptVectors(t)
	jobs := map[string]*nexusv1.Job{}
	for key, raw := range v.World.Jobs {
		jobs[key] = decodeStrict(t, "workfort.nexus.v1.Job", raw).(*nexusv1.Job)
	}
	images := map[string]*factoryv1.ImageManifest{}
	for key, raw := range v.World.Images {
		images[key] = decodeStrict(t, "workfort.factory.v1.ImageManifest", raw).(*factoryv1.ImageManifest)
	}
	records := map[[3]string]bool{}
	for _, d := range v.World.Dispatches {
		key := [3]string{d.RepoID, d.BuildJobID, d.OutputKey}
		if records[key] {
			t.Errorf("two dispatch records for %v", key)
		}
		records[key] = true
	}
	for _, seq := range v.Sequences {
		t.Run(seq.ID, func(t *testing.T) {
			m := &receiptModel{
				dispatches: v.World.Dispatches, jobs: jobs, images: images, names: v.World.Repositories, nexuses: v.World.NexusAuthorities,
				replays: map[string]receiptReplay{}, pages: map[string]receiptPosition{},
			}
			for i, c := range seq.Calls {
				if key := c.NexusJob.value; key != "" && jobs[key] == nil {
					t.Fatalf("call %d: no job %q", i, key)
				}
				for _, key := range c.FactoryImages.value {
					if images[key] == nil {
						t.Fatalf("call %d: no image %q", i, key)
					}
				}
				got := decodeStrict(t, c.Type, c.Body)
				checkBinary(t, got)
				var newID, nextToken string
				switch b := got.(type) {
				case *combinev1.BuildReceipt:
					newID = b.ReceiptId
				case *combinev1.ListBuildReceiptsResponse:
					nextToken = b.NextPageToken
				}
				status, want, refusal := m.answer(t, c, newID, nextToken)
				if refusal != nil {
					e, ok := got.(*combinev1.BuildReceiptError)
					if !ok || e.Code != refusal.code || e.Field != refusal.field || e.Message == "" || c.Status != status {
						t.Errorf("call %d: %d %v, want %d %v", i, c.Status, got, status, *refusal)
					}
				} else if c.Status != status || !proto.Equal(got, want) {
					t.Errorf("call %d: %d %v, want %d %v", i, c.Status, got, status, want)
				}
			}
		})
	}
}

// TestBuildReceiptSameAnswer checks that hidden can't be told from missing.
func TestBuildReceiptSameAnswer(t *testing.T) {
	v := loadBuildReceiptVectors(t)
	last := func(id string) buildReceiptCall {
		at := slices.IndexFunc(v.Sequences, func(s buildReceiptSequence) bool { return s.ID == id })
		if at < 0 {
			t.Fatalf("no sequence %s", id)
		}
		calls := v.Sequences[at].Calls
		return calls[len(calls)-1]
	}
	for _, pair := range v.SameAnswer {
		a, b := last(pair[0]), last(pair[1])
		if a.Status < 400 || a.Status != b.Status || a.Type != b.Type || !proto.Equal(decodeStrict(t, a.Type, a.Body), decodeStrict(t, b.Type, b.Body)) {
			t.Errorf("%s and %s have different answers", pair[0], pair[1])
		}
	}
}
