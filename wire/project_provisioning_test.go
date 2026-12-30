package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// provisioningFiles are the files of the provisioning contract
// (docs/project-provisioning.md).
var provisioningFiles = []protoreflect.FileDescriptor{
	commonv1.File_workfort_common_v1_delegation_proto,
	commonv1.File_workfort_common_v1_merge_policy_proto,
	commonv1.File_workfort_common_v1_provisioning_proto,
	flowv1.File_workfort_flow_v1_project_provisioning_proto,
	flowv1.File_workfort_flow_v1_publication_proto,
	hivev1.File_workfort_hive_v1_project_provisioning_proto,
	hivev1.File_workfort_hive_v1_agent_enrollment_proto,
	combinev1.File_workfort_combine_v1_import_source_proto,
	combinev1.File_workfort_combine_v1_repo_provisioning_proto,
	combinev1.File_workfort_combine_v1_workflow_action_proto,
	sharkfinv1.File_workfort_sharkfin_v1_channel_provisioning_proto,
	nexusv1.File_workfort_nexus_v1_keyed_create_api_proto,
	nexusv1.File_workfort_nexus_v1_drive_credential_api_proto,
}

func provisioningMessages() []protoreflect.MessageDescriptor {
	var all []protoreflect.MessageDescriptor
	for _, f := range provisioningFiles {
		for i := range f.Messages().Len() {
			all = append(all, f.Messages().Get(i))
		}
	}
	return all
}

const (
	previewContext   = "workfort.common.v1.DelegatedPreviewContext"
	executionContext = "workfort.common.v1.DelegatedExecutionContext"
	actionContext    = "workfort.common.v1.WorkflowActionContext"
)

// contextOf returns the full name of the type of the message's context field, or
// "" without one.
func contextOf(m protoreflect.MessageDescriptor) string {
	if f := m.Fields().ByName("context"); f != nil && f.Message() != nil {
		return string(f.Message().FullName())
	}
	return ""
}

// TestProvisioningContexts checks that a preview context can only be sent to a
// preview, and that whatever changes something has an idempotency key.
func TestProvisioningContexts(t *testing.T) {
	seen := map[string]int{}
	for _, m := range provisioningMessages() {
		name, ctx := string(m.Name()), contextOf(m)
		if ctx == "" {
			continue
		}
		seen[ctx]++
		if !strings.HasSuffix(name, "Request") {
			t.Errorf("%s has a context but is no request", name)
		}
		key := m.Fields().ByName("idempotency_key") != nil
		if preview := strings.HasPrefix(name, "Preview"); preview != (ctx == previewContext) {
			t.Errorf("%s takes a %s", name, ctx)
		}
		readOnly := strings.HasPrefix(name, "Preview") || strings.HasPrefix(name, "Get")
		if readOnly == key {
			t.Errorf("%s: read-only %v, has idempotency_key %v", name, readOnly, key)
		}
	}
	for _, c := range []string{previewContext, executionContext, actionContext} {
		if seen[c] == 0 {
			t.Errorf("no request takes a %s", c)
		}
	}

	fields := (&commonv1.WorkflowActionContext{}).ProtoReflect().Descriptor().Fields()
	for _, f := range []protoreflect.Name{"plan_id", "run_id", "step_id"} {
		if fields.ByName(f) != nil {
			t.Errorf("WorkflowActionContext has %s: actions after provisioning have no run", f)
		}
	}
	// What the server derives is never a field.
	for _, m := range provisioningMessages() {
		for _, f := range []protoreflect.Name{"idempotency_scope", "authenticated_caller", "approved_by", "on_behalf_of"} {
			if m.Fields().ByName(f) != nil {
				t.Errorf("%s has the field %s", m.Name(), f)
			}
		}
	}
}

// TestProvisioningConditionalCleanup checks that every conditional cleanup has
// the same guards, that none can be switched off, and that the matching create
// returns the revision.
func TestProvisioningConditionalCleanup(t *testing.T) {
	creates := map[string]string{
		"ConditionalDeleteAgentRequest":            "ProvisionAgentResponse",
		"ConditionalDeleteProjectRequest":          "ProvisionProjectResponse",
		"ConditionalDeleteRepoRequest":             "ProvisionRepoResponse",
		"ConditionalDeleteRepoWebhookRequest":      "ProvisionRepoWebhookResponse",
		"ConditionalArchiveChannelRequest":         "ProvisionChannelResponse",
		"ConditionalDeleteFlowProjectRequest":      "ProvisionFlowProjectResponse",
		"ConditionalDeleteWorkflowInstanceRequest": "ProvisionWorkflowInstanceResponse",
		"ConditionalDeleteDriveRequest":            "CreateDriveResponse",
		"ConditionalDeleteVmRequest":               "CreateVmResponse",
	}
	byName := map[string]protoreflect.MessageDescriptor{}
	for _, m := range provisioningMessages() {
		byName[string(m.Name())] = m
		if n := string(m.Name()); strings.HasPrefix(n, "Conditional") && strings.HasSuffix(n, "Request") && creates[n] == "" {
			t.Errorf("%s is missing in this test", n)
		}
	}
	for req, resp := range creates {
		m := byName[req]
		if m == nil || byName[resp] == nil {
			t.Errorf("%s or %s doesn't exist", req, resp)
			continue
		}
		for name, kind := range map[protoreflect.Name]protoreflect.Kind{
			"idempotency_key":          protoreflect.StringKind,
			"expected_idempotency_key": protoreflect.StringKind,
			"expected_revision":        protoreflect.Int64Kind,
		} {
			if f := m.Fields().ByName(name); f == nil || f.Kind() != kind {
				t.Errorf("%s: %s is missing or not a %s", req, name, kind)
			}
		}
		for i := range m.Fields().Len() {
			if f := m.Fields().Get(i); f.Kind() == protoreflect.BoolKind {
				t.Errorf("%s.%s: a caller can't switch a check off", req, f.Name())
			}
		}
		if f := byName[resp].Fields().ByName("revision"); f == nil || f.Kind() != protoreflect.Int64Kind {
			t.Errorf("%s has no int64 revision", resp)
		}
	}
}

// TestProvisioningGrants checks that every write to a forge carries the grant and
// the revision that Combine checks.
func TestProvisioningGrants(t *testing.T) {
	for _, m := range []proto.Message{
		&combinev1.PublishForkBranchRequest{},
		&combinev1.CreateUpstreamPullRequestRequest{},
		&combinev1.UpdateUpstreamPullRequestRequest{},
		&combinev1.WorkflowMergeRequest{},
	} {
		d := m.ProtoReflect().Descriptor()
		if d.Fields().ByName("publish_grant_id") == nil && d.Fields().ByName("forge_grant_id") == nil {
			t.Errorf("%s names no grant", d.Name())
		}
		if f := d.Fields().ByName("expected_grant_revision"); f == nil || f.Kind() != protoreflect.Int64Kind {
			t.Errorf("%s has no int64 expected_grant_revision", d.Name())
		}
	}
}

// TestProvisioningStepRetry checks that a retry can't change what the person
// confirmed: that takes a ProjectStepConfirmation.
func TestProvisioningStepRetry(t *testing.T) {
	fields := (&flowv1.RetryProjectStepRequest{}).ProtoReflect().Descriptor().Fields()
	if fields.Len() != 1 || fields.ByName("idempotency_key") == nil {
		t.Errorf("RetryProjectStepRequest has more than an idempotency_key: %d fields", fields.Len())
	}
}

// TestProjectLeadFields pins the fields that say who leads a project. An older
// service or reader has none of them, and must read that as "no Lead".
func TestProjectLeadFields(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		name protoreflect.Name
		num  protoreflect.FieldNumber
	}{
		{&hivev1.DirectoryProject{}, "lead_agent_ids", 5},
		{&hivev1.PlannedAgent{}, "is_project_lead", 5},
		{&hivev1.PreviewProjectProvisioningResponse{}, "project_lead_assignment_supported", 7},
		{&hivev1.ProvisionAgentRequest{}, "is_project_lead", 7},
		{&hivev1.ProvisionAgentResponse{}, "project_lead_assigned", 3},
		{&hivev1.ProjectLeadsResponse{}, "revision", 3},
		{&hivev1.SetProjectLeadsRequest{}, "expected_revision", 2},
		{&hivev1.SetProjectLeadsRequest{}, "clear_all", 3},
		{&flowv1.AgentChoice{}, "is_project_lead", 5},
	} {
		r := c.msg.ProtoReflect()
		f := r.Descriptor().Fields().ByName(c.name)
		if f == nil || f.Number() != c.num {
			t.Errorf("%s.%s is not field %d", r.Descriptor().Name(), c.name, c.num)
			continue
		}
		if err := wire.Unmarshal([]byte(`{}`), c.msg); err != nil {
			t.Fatal(err)
		}
		if r.Has(f) {
			t.Errorf("%s.%s is set in an empty body", r.Descriptor().Name(), c.name)
		}
	}
}

func TestProvisioningEnums(t *testing.T) {
	files := append(slices.Clone(provisioningFiles), sharkfinv1.File_workfort_sharkfin_v1_rest_api_proto)
	n := 0
	for _, f := range files {
		for i := range f.Enums().Len() {
			n++
			e := f.Enums().Get(i)
			if v := e.Values().ByNumber(0); v == nil || !strings.HasSuffix(string(v.Name()), "_UNSPECIFIED") {
				t.Errorf("%s has no UNSPECIFIED zero value", e.Name())
			}
		}
	}
	if n < 15 {
		t.Errorf("found only %d enums", n)
	}
}

// TestProvisioningSecrets checks that the only secrets are the known inputs, that
// they are marked, and that nothing in Flow and only one answer has one: the first
// answer of a keyed VM create that asked for an exec token. That a replay leaves it
// out is checked in TestExecTokenReplays.
func TestProvisioningSecrets(t *testing.T) {
	want := []string{
		"workfort.combine.v1.CreateForgeGrantRequest.token",
		"workfort.combine.v1.CreateImportSourceRequest.token",
		"workfort.hive.v1.SignAgentEnrollmentCSRRequest.enrollment_token",
		"workfort.nexus.v1.CreateVmResponse.exec_token",
		"workfort.nexus.v1.EnrollDriveCredentialRequest.enrollment_token",
	}
	var got []string
	for _, m := range provisioningMessages() {
		for i := range m.Fields().Len() {
			f := m.Fields().Get(i)
			opts, _ := f.Options().(*descriptorpb.FieldOptions)
			name := string(f.Name())
			if opts.GetDebugRedact() {
				got = append(got, string(f.FullName()))
				continue
			}
			paging := name == "page_token" || name == "next_page_token"
			if !paging && (strings.Contains(name, "token") || strings.Contains(name, "password") || strings.Contains(name, "private_key") || name == "key_pem") {
				t.Errorf("%s looks like a secret and isn't marked debug_redact", f.FullName())
			}
		}
	}
	slices.Sort(got)
	if !slices.Equal(got, want) {
		t.Errorf("secret fields:\n got %v\nwant %v", got, want)
	}
}

type contractVectors struct {
	Version     int    `json:"version"`
	Description string `json:"description"`
	// Only in ceremonies.json.
	SubjectDigests []subjectDigestExample `json:"subject_digests"`
	// Only in certificate_renewals.json.
	EntryDigests []renewalDigestExample `json:"entry_digests"`
	SigningKeys  []renewalSigningKey    `json:"signing_keys"`
	Vectors      []contractVector       `json:"vectors"`
}

type contractVector struct {
	ID       string         `json:"id"`
	Title    string         `json:"title"`
	Services []string       `json:"services"`
	Given    []string       `json:"given"`
	Steps    []contractStep `json:"steps"`
	// Only in usage_reports.json.
	Records *usageRecords `json:"records"`
}

type contractStep struct {
	Kind string `json:"kind"`
	// call
	Caller           string          `json:"caller"`
	Route            string          `json:"route"`
	RequestType      string          `json:"request_type"`
	Request          json.RawMessage `json:"request"`
	UnknownEnumValue bool            `json:"unknown_enum_value"`
	IfNoneMatch      string          `json:"if_none_match"`
	Expect           *struct {
		HTTPStatus   int             `json:"http_status"`
		ResponseType string          `json:"response_type"`
		Response     json.RawMessage `json:"response"`
		Effects      []string        `json:"effects"`
	} `json:"expect"`
	// event
	Description string `json:"description"`
	// message
	From        string          `json:"from"`
	MessageType string          `json:"message_type"`
	Message     json.RawMessage `json:"message"`
	// event and message
	Effects []string `json:"effects"`
}

func loadContractVectors(t *testing.T, name string) []contractVector {
	t.Helper()
	return loadContractFile(t, name).Vectors
}

func loadContractFile(t *testing.T, name string) contractVectors {
	t.Helper()
	f, err := os.Open("../contract-tests/" + name)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	dec := json.NewDecoder(f)
	dec.DisallowUnknownFields()
	var v contractVectors
	if err := dec.Decode(&v); err != nil {
		t.Fatal(err)
	}
	if v.Version != 1 {
		t.Fatalf("version %d", v.Version)
	}
	return v
}

// decodeStrict decodes raw as the named type, without ignoring anything, and
// checks that it is written back unchanged.
func decodeStrict(t *testing.T, typ string, raw json.RawMessage) proto.Message {
	t.Helper()
	mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
	if err != nil {
		t.Fatalf("%s: %v", typ, err)
	}
	m := mt.New().Interface()
	if err := protojson.Unmarshal(raw, m); err != nil {
		t.Fatalf("%s: %v", typ, err)
	}
	out, err := wire.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	var got, want any
	if json.Unmarshal(out, &got) != nil || json.Unmarshal(raw, &want) != nil || !reflect.DeepEqual(got, want) {
		t.Errorf("%s changes on the wire:\n got %s\nwant %s", typ, out, raw)
	}
	return m
}

// provisioningStatus is the HTTP status of each code, as provisioning.proto
// documents it.
var provisioningStatus = map[commonv1.ProvisioningErrorCode]int{
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_IDEMPOTENCY_CONFLICT:  409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_RESOURCE_NAME_TAKEN:   409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_OPERATION_IN_PROGRESS: 409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_OUTCOME_UNKNOWN:       409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_SOURCE_NOT_PUBLIC:     422,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_IMPORT_REF_INVALID:    422,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_INVALID_CONTEXT:       400,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_DELEGATION_DENIED:     403,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_RESOURCE_CHANGED:      409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_RESOURCE_IN_USE:       409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_PLAN_EXPIRED:          409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_PLAN_CONSUMED:         409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_CONFIRMATION_REQUIRED: 409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_AUDIENCE_UNSUPPORTED:  422,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_HEAD_CHANGED:          409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_POLICY_REVISION_STALE: 409,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_MERGE_POLICY_DENIED:   403,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_CONSENT_MISSING:       403,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_UNAVAILABLE:           503,
	commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_LIMIT_EXCEEDED:        422,
}

// TestProvisioningVectors checks the vectors against the types: what they mean
// is for each service to test.
func TestProvisioningVectors(t *testing.T) {
	if got, want := len(provisioningStatus), commonv1.ProvisioningErrorCode(0).Descriptor().Values().Len()-1; got != want {
		t.Errorf("%d codes have a status, want %d", got, want)
	}
	seen := map[string]bool{}
	for _, v := range loadContractVectors(t, "project_provisioning.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
			}
		})
	}
	// The cases that the reviews of the contract asked for (wi_5324a993). Removing
	// one needs that review again.
	for _, id := range []string{
		"start-double-click", "start-replay-after-expiry", "start-new-after-expiry", "start-audience-drift",
		"idempotent-replay", "idempotency-key-mismatch", "resource-name-taken", "unknown-outcome-reconciles",
		"preview-context-on-mutation", "lead-publishes-as-lead", "delegation-stale-permission",
		"delegation-issuer-mismatch", "delegation-cross-team-project", "audience-unspecified", "audience-unknown",
		"older-service-fails-closed", "older-service-unconditional-delete",
		"cleanup-concurrent-change", "cleanup-concurrent-use", "cleanup-wrong-key",
		"stream-gap-refresh",
		"import-anonymous-no-credentials", "import-private-normal-checks", "import-revoked-while-running",
		"import-audience-changed", "grant-departure-while-queued", "import-replay-after-token-deleted",
		"import-read-is-not-publish", "import-ref-one-error", "consent-revoked-before-pr",
		"publication-target-drift", "approval-stale-head", "upstream-event-duplicate",
		"upstream-merge-squash-or-rebase", "merge-human-only-ceiling", "merge-human-only-background-lead",
		"merge-retry-changed-head", "upstream-only-no-merge-or-trunk-push",
		"enroll-crash-after-issue-recovered", "enroll-crash-after-issue-unknown", "enroll-node-mismatch-redeem",
		"enroll-node-mismatch-receive", "enroll-cancel-revokes-first", "enroll-old-host-denied",
		"enroll-expired-certificate-old-session", "enroll-empty-token",
		"team-created-first", "team-missing-in-directory",
		"audience-drift-channel", "channel-members-preview", "cleanup-archive-uuid-mismatch",
		"import-confirm-and-resume", "import-resume-audience-changed-again", "import-resume-replay",
		"import-cancel-after-publish", "import-resume-after-cancel", "import-resume-after-expiry",
		"import-withdrawn-while-waiting", "import-replacement-blocked", "import-limit-exceeded",
		"step-confirmation-stale", "step-retry-is-not-confirmation",
		"grant-new-repository", "grant-fork-verified", "grant-other-name", "grant-pending-expired",
		"grant-revision-stale", "grant-owner-only", "queued-write-checked-again",
		"publication-revoked-sync-stays", "merge-grant-no-way-around-human-only", "merge-forge-needs-grant",
		"first-push", "first-push-race", "first-push-never-to-a-fork", "repo-trunk-push-refused",
		"repo-audience-digest", "repo-audience-members-refused", "repo-audience-refused",
		"cleanup-emptied-is-still-used", "cleanup-refused-keeps-certificate", "cleanup-dev-before-lead",
		"cleanup-project-kept-for-archived-channel", "agent-handle-of-new-project", "agent-runtime-over-policy",
		// Project Leads (wi_4facae19).
		"lead-assigned-with-agent", "lead-older-hive-blocked-in-preview", "lead-older-hive-ignores-assignment",
		"lead-assignment-needs-own-right", "lead-no-self-assignment", "lead-set-stale-revision",
		"lead-replay-restores-nothing", "lead-of-sibling-project-denied", "lead-ends-with-project-move",
		"lead-ends-with-team-membership", "lead-ends-when-disabled",
		"lead-set-needs-project-id", "lead-clear-needs-clear-all", "lead-revision-advances-on-empty-move",
		"lead-cleanup-same-run", "lead-cleanup-kept-after-edit", "lead-removed-changes-etag",
		"lead-directory-unavailable",
		// Agents as actors (wi_2a67c26d).
		"agent-issuer-wrong-kind", "agent-issuer-spoofed", "agent-issuer-unauthorized-delegator",
		"agent-credential-restrictions-refused", "agent-identity-not-inferred", "agent-issuer-no-fallback",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
}

// contractErrorTypes are the bodies of refusals, ProvisioningError aside.
var contractErrorTypes = []string{
	"workfort.combine.v1.ApiError",
	"workfort.common.v1.Problem",
	"workfort.flow.v1.CeremonyError",
	"workfort.flow.v1.HoldConflict",
	"workfort.issuer.v1.CertificateRenewalError",
	"workfort.pylon.v1.AdminError",
	"workfort.pylon.v1.CeremonyOriginError",
}

func checkContractStep(t *testing.T, i int, s contractStep) {
	t.Helper()
	switch s.Kind {
	case "event":
		if s.Description == "" {
			t.Errorf("step %d: an event needs a description", i)
		}
	case "message":
		decodeStrict(t, s.MessageType, s.Message)
	case "call":
		if s.Caller == "" || s.Route == "" || s.Expect == nil || s.Expect.HTTPStatus == 0 {
			t.Fatalf("step %d: a call needs caller, route and expect.http_status", i)
		}
		ok := s.Expect.HTTPStatus < 300
		if s.UnknownEnumValue {
			// A tolerant reader gets UNSPECIFIED, which the server refuses.
			var m sharkfinv1.ProvisionChannelRequest
			if err := wire.Unmarshal(s.Request, &m); err != nil {
				t.Fatal(err)
			}
			if got := m.GetChannel().GetAudienceMode(); got != sharkfinv1.ChannelAudienceMode_CHANNEL_AUDIENCE_MODE_UNSPECIFIED {
				t.Errorf("step %d: read as %s", i, got)
			}
		} else if s.RequestType != "" {
			m := decodeStrict(t, s.RequestType, s.Request)
			checkActor(t, i, m, s.Expect.ResponseType, s.Expect.Response)
			if ok {
				checkComplete(t, m)
			}
			if r, is := m.(*hivev1.SetProjectLeadsRequest); is && ok {
				if !strings.HasPrefix(s.Route, "PUT /v1/projects/prj_") {
					t.Errorf("step %d: %s changes Leads without a project ID", i, s.Route)
				}
				if r.GetClearAll() != (len(r.GetLeadAgentIds()) == 0) {
					t.Errorf("step %d: clear_all is %v with %d Leads", i, r.GetClearAll(), len(r.GetLeadAgentIds()))
				}
			}
		}
		if s.Expect.ResponseType == "" {
			if ok || (s.Expect.HTTPStatus != 404 && s.Expect.HTTPStatus != 405) {
				t.Errorf("step %d: only a route that doesn't exist has no response", i)
			}
			return
		}
		m := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response)
		if d, is := m.(*hivev1.TeamDirectory); is && d.GetEtag() == s.IfNoneMatch {
			t.Errorf("step %d: a directory with the ETag of If-None-Match is a 304", i)
		}
		if e, is := m.(*commonv1.ProvisioningError); is {
			if want := provisioningStatus[e.Code]; want != s.Expect.HTTPStatus {
				t.Errorf("step %d: %s has status %d, want %d", i, e.Code, s.Expect.HTTPStatus, want)
			}
		} else if ok == slices.Contains(contractErrorTypes, s.Expect.ResponseType) {
			t.Errorf("step %d: %s with status %d", i, s.Expect.ResponseType, s.Expect.HTTPStatus)
		}
	default:
		t.Errorf("step %d: unknown kind %q", i, s.Kind)
	}
}

// agentIssuer is WorkflowActionContext.actor_issuer of every agent.
const agentIssuer = "urn:workfort:hive:agents"

// checkActor checks that the issuer for agents goes with agents only, and that a
// call that breaks this is refused with DELEGATION_DENIED.
func checkActor(t *testing.T, i int, m proto.Message, responseType string, response json.RawMessage) {
	t.Helper()
	var matches bool
	switch r := m.(type) {
	case interface {
		GetContext() *commonv1.WorkflowActionContext
	}:
		isAgent := r.GetContext().GetActorKind() == commonv1.ActingPrincipalKind_ACTING_PRINCIPAL_KIND_AGENT
		matches = isAgent == (r.GetContext().GetActorIssuer() == agentIssuer)
	case interface {
		GetContext() *commonv1.DelegatedExecutionContext
	}:
		matches = r.GetContext().GetActorIssuer() != agentIssuer
	case interface {
		GetContext() *commonv1.DelegatedPreviewContext
	}:
		matches = r.GetContext().GetActorIssuer() != agentIssuer
	default:
		return
	}
	if matches {
		return
	}
	refusal, is := decodeStrict(t, responseType, response).(*commonv1.ProvisioningError)
	if !is || refusal.GetCode() != commonv1.ProvisioningErrorCode_PROVISIONING_ERROR_CODE_DELEGATION_DENIED {
		t.Errorf("step %d: kind and issuer of the actor don't match, but it isn't refused with DELEGATION_DENIED", i)
	}
}

// checkComplete checks that a request that succeeds has every required field of
// its context and guards.
func checkComplete(t *testing.T, m proto.Message) {
	t.Helper()
	r := m.ProtoReflect()
	fields := r.Descriptor().Fields()
	required := []protoreflect.Name{
		"idempotency_key", "expected_idempotency_key", "expected_revision", "expected_audience_digest",
		"requested_audience",
	}
	// A merge in Combine itself needs no grant.
	if m, is := m.(*combinev1.WorkflowMergeRequest); !is || m.GetForgeGrantId() != "" {
		required = append(required, "expected_grant_revision")
	}
	for _, name := range required {
		if f := fields.ByName(name); f != nil && !r.Has(f) {
			t.Errorf("%s has no %s", r.Descriptor().Name(), name)
		}
	}
	if contextOf(r.Descriptor()) == "" {
		return
	}
	ctx := r.Get(fields.ByName("context")).Message()
	cf := ctx.Descriptor().Fields()
	for i := range cf.Len() {
		if !ctx.Has(cf.Get(i)) {
			t.Errorf("%s: context has no %s", r.Descriptor().Name(), cf.Get(i).Name())
		}
	}
}
