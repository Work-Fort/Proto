package wire_test

import (
	"encoding/json"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	policyv1 "github.com/Work-Fort/Proto/gen/go/workfort/policy/v1"
	uplinkv1 "github.com/Work-Fort/Proto/gen/go/workfort/uplink/v1"
	"github.com/Work-Fort/Proto/wire"
)

type uplinkCase struct {
	ID     string `json:"id"`
	Caller struct {
		Kind      string `json:"kind"`
		Principal string `json:"principal"`
	} `json:"caller"`
	Op             string `json:"op"`
	MailboxID      string `json:"mailbox_id"`
	Allowed        bool   `json:"allowed"`
	DirectoryStale bool   `json:"directory_stale"`
	BundlesStale   bool   `json:"bundles_stale"`
	// Permissions that the caller has lost.
	Revoked []string `json:"revoked"`
}

type uplinkSenderLookup struct {
	uplinkCase
	Request  json.RawMessage `json:"request"`
	TokenOf  string          `json:"token_of"`
	Error    string          `json:"error"`
	IDs      []string        `json:"ids"`
	NextPage bool            `json:"next_page"`
}

type uplinkCaller struct {
	Actor     json.RawMessage `json:"actor"`
	Read      bool            `json:"read"`
	Draft     bool            `json:"draft"`
	Send      bool            `json:"send"`
	Approve   bool            `json:"approve"`
	Authorize bool            `json:"authorize"`
	inactive  bool            // an agent that isn't ACTIVE any more
}

type uplinkIdentity struct {
	Address        string `json:"address"`
	DisplayName    string `json:"display_name"`
	ReplyToAddress string `json:"reply_to_address"`
}

type uplinkStep struct {
	Op           string          `json:"op"`
	Caller       string          `json:"caller"`
	Request      json.RawMessage `json:"request"`
	Error        string          `json:"error"`
	Draft        json.RawMessage `json:"draft"`
	Submission   json.RawMessage `json:"submission"`
	AttachmentID string          `json:"attachment_id"`
	SizeBytes    int64           `json:"size_bytes,string"`
	SHA256       string          `json:"sha256"`
	StoredSHA256 string          `json:"stored_sha256"`
	Right        string          `json:"right"`
	IdentityID   string          `json:"identity_id"`
	Identity     uplinkIdentity  `json:"identity"`

	Authorization  json.RawMessage `json:"authorization"`
	Usage          json.RawMessage `json:"usage"`
	DirectoryStale bool            `json:"directory_stale"`
	Accepted       *[]string       `json:"accepted"`  // nil in a dispatch: all of them
	NotTaken       []string        `json:"not_taken"` // the others stay unknown
}

type uplinkVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	RefusedBodies []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"refused_bodies"`
	EnumRequests []struct {
		ID    string          `json:"id"`
		Type  string          `json:"type"`
		Valid bool            `json:"valid"`
		Body  json.RawMessage `json:"body"`
	} `json:"enum_requests"`
	AbsentFields map[string][]string `json:"absent_fields"`
	DomainProofs []struct {
		ID       string          `json:"id"`
		Outbound bool            `json:"outbound"`
		Inbound  bool            `json:"inbound"`
		Body     json.RawMessage `json:"body"`
	} `json:"domain_proofs"`
	DomainUpdates []struct {
		ID      string          `json:"id"`
		Before  json.RawMessage `json:"before"`
		Request json.RawMessage `json:"request"`
		After   json.RawMessage `json:"after"`
		Error   string          `json:"error"`
	} `json:"domain_updates"`
	MailboxUpdates []struct {
		ID              string          `json:"id"`
		PolicyAdmin     bool            `json:"policy_admin"`
		ActiveElsewhere []string        `json:"active_elsewhere"`
		Before          json.RawMessage `json:"before"`
		Request         json.RawMessage `json:"request"`
		After           json.RawMessage `json:"after"`
		Error           string          `json:"error"`
	} `json:"mailbox_updates"`
	SendChoices []struct {
		ID    string          `json:"id"`
		Valid bool            `json:"valid"`
		Body  json.RawMessage `json:"body"`
		// Only where the request has another case.
		Canonical *struct {
			ReplyToAddress   string   `json:"reply_to_address"`
			AllowedAddresses []string `json:"allowed_addresses"`
		} `json:"canonical"`
	} `json:"send_choices"`
	Authorization struct {
		Capabilities json.RawMessage   `json:"capabilities"`
		Directory    json.RawMessage   `json:"directory"`
		Mailboxes    []json.RawMessage `json:"mailboxes"`
		Policy       json.RawMessage   `json:"policy"`
		Bundles      json.RawMessage   `json:"bundles"`
		Cases        []uplinkCase      `json:"cases"`
		// The identities in the order of the list.
		SenderIdentities []json.RawMessage    `json:"sender_identities"`
		SenderLookups    []uplinkSenderLookup `json:"sender_lookups"`
	} `json:"authorization"`
	Deliveries []struct {
		ID    string          `json:"id"`
		Valid bool            `json:"valid"`
		Body  json.RawMessage `json:"body"`
	} `json:"deliveries"`
	Isolation []struct {
		ID         string `json:"id"`
		Deliveries []struct {
			Hidden []string        `json:"hidden"`
			Body   json.RawMessage `json:"body"`
		} `json:"deliveries"`
	} `json:"isolation"`
	Drafts struct {
		Identities map[string]uplinkIdentity `json:"identities"`
		Callers    map[string]uplinkCaller   `json:"callers"`
		Scenarios  []struct {
			ID    string          `json:"id"`
			Draft json.RawMessage `json:"draft"`
			Steps []uplinkStep    `json:"steps"`
			// Only in scenarios with send authorizations.
			Mailbox        json.RawMessage   `json:"mailbox"`
			Authorizations []json.RawMessage `json:"authorizations"`
			Used           uplinkUsed        `json:"used"`
		} `json:"scenarios"`
	} `json:"drafts"`
	Submissions []struct {
		ID    string          `json:"id"`
		Retry []string        `json:"retry"`
		Body  json.RawMessage `json:"body"`
	} `json:"submissions"`
	RecipientEvents []struct {
		ID     string            `json:"id"`
		Before []json.RawMessage `json:"before"`
		Event  struct {
			Addresses []string `json:"addresses"`
			State     string   `json:"state"`
		} `json:"event"`
		After []json.RawMessage `json:"after"`
	} `json:"recipient_events"`
}

func loadUplinkVectors(t *testing.T) uplinkVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/uplink_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v uplinkVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"messages": len(v.Messages), "refused_bodies": len(v.RefusedBodies), "enum_requests": len(v.EnumRequests),
		"absent_fields": len(v.AbsentFields), "domain_proofs": len(v.DomainProofs), "domain_updates": len(v.DomainUpdates),
		"mailbox_updates": len(v.MailboxUpdates), "cases": len(v.Authorization.Cases), "sender_lookups": len(v.Authorization.SenderLookups), "deliveries": len(v.Deliveries),
		"send_choices": len(v.SendChoices), "isolation": len(v.Isolation), "drafts": len(v.Drafts.Scenarios), "submissions": len(v.Submissions),
		"recipient_events": len(v.RecipientEvents),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func uplinkEqual(t *testing.T, what string, got, want proto.Message) {
	t.Helper()
	if !proto.Equal(got, want) {
		t.Errorf("%s:\n got %v\nwant %v", what, got, want)
	}
}

// TestUplinkMessages also checks that the vectors have every message of the
// package.
func TestUplinkMessages(t *testing.T) {
	v := loadUplinkVectors(t)
	types := map[protoreflect.FullName]bool{}
	read := func(typ string, raw json.RawMessage) {
		m := decodeStrict(t, typ, raw)
		checkBinary(t, m)
		markTypes(m.ProtoReflect(), types)
	}
	const p = "workfort.uplink.v1."
	for _, m := range v.Messages {
		read(m.Type, m.Body)
	}
	for _, m := range v.EnumRequests {
		if m.Valid {
			read(m.Type, m.Body)
		}
	}
	for _, m := range v.Deliveries {
		read(p+"Delivery", m.Body)
	}
	for _, u := range v.MailboxUpdates {
		read(p+"UpdateMailboxRequest", u.Request)
	}
	for _, u := range v.DomainUpdates {
		read(p+"UpdateDomainRequest", u.Request)
	}
	requests := map[string]string{
		"update": "UpdateDraftRequest", "request_review": "RequestDraftReviewRequest", "submit": "SubmitDraftRequest",
		"upload_intent": "CreateDraftAttachmentUploadIntentRequest", "finalize": "FinalizeDraftAttachmentRequest",
		"delete_attachment": "DeleteDraftAttachmentRequest", "delete": "DeleteDraftRequest",
		"submit_authorized": "SubmitAuthorizedDraftRequest", "authorize": "CreateAgentSendAuthorizationRequest",
		"update_authorization": "UpdateAgentSendAuthorizationRequest", "revoke_authorization": "RevokeAgentSendAuthorizationRequest",
	}
	for _, s := range v.Drafts.Scenarios {
		for _, step := range s.Steps {
			if typ := requests[step.Op]; typ != "" {
				read(p+typ, step.Request)
			}
			if step.Submission != nil {
				read(p+"Submission", step.Submission)
			}
		}
	}
	for _, f := range []protoreflect.FileDescriptor{
		uplinkv1.File_workfort_uplink_v1_admin_proto, uplinkv1.File_workfort_uplink_v1_mail_proto,
		uplinkv1.File_workfort_uplink_v1_events_proto, uplinkv1.File_workfort_uplink_v1_preferences_proto,
	} {
		for i := range f.Messages().Len() {
			if name := f.Messages().Get(i).FullName(); !types[name] {
				t.Errorf("no vector has a %s", name)
			}
		}
	}
}

// TestUplinkQuarantineInspectAndRelease reads what a Fort admin sees of a quarantined
// message, and both ways out of quarantine.
func TestUplinkQuarantineInspectAndRelease(t *testing.T) {
	bodies := map[string]json.RawMessage{}
	for _, v := range loadUplinkVectors(t).Messages {
		bodies[v.ID] = v.Body
	}
	item := readAccess[*uplinkv1.ListQuarantinedItemsResponse](t, bodies["quarantine"]).Items[0]
	if item.From.GetAddress() != "kim@example.org" || len(item.To) != 2 || item.Subject != "Plans" {
		t.Errorf("item %v", item)
	}
	m := readAccess[*uplinkv1.QuarantinedMessage](t, bodies["quarantine-message"])
	uplinkEqual(t, "item", m.Item, item)
	if m.BodyText == "" || len(m.Cc) != 1 || len(m.Attachments) != 1 || len(m.ClaimedRecipients) != int(item.ClaimedRecipientsCount) {
		t.Errorf("message %v", m)
	}
	for id, target := range map[string]string{"quarantine-reprocess": "", "quarantine-release": "mbx_team"} {
		r := readAccess[*uplinkv1.ReprocessQuarantinedRequest](t, bodies[id])
		if r.TargetMailboxId != target || r.ExpectedRevision != item.Revision || r.IdempotencyKey == "" {
			t.Errorf("%s: %v", id, r)
		}
	}
}

// TestUplinkDraftBodyHTML checks that body_html is absent when nobody set it, and comes
// through unchanged, beside body_text, when somebody did.
func TestUplinkDraftBodyHTML(t *testing.T) {
	bodies := map[string]json.RawMessage{}
	for _, v := range loadUplinkVectors(t).Messages {
		bodies[v.ID] = v.Body
	}
	html := proto.String("<p>Hello <b>Kim</b></p>")
	type draft interface {
		proto.Message
		GetBodyText() string
	}
	check := func(id string, m draft, got, want *string) {
		t.Helper()
		if m.GetBodyText() != "Hello" || (got == nil) != (want == nil) || got != nil && *got != *want {
			t.Errorf("%s: %v", id, m)
		}
	}
	for suffix, want := range map[string]*string{"": nil, "-html": html} {
		create := readAccess[*uplinkv1.CreateDraftRequest](t, bodies["draft-create"+suffix])
		check("draft-create"+suffix, create, create.BodyHtml, want)
		update := readAccess[*uplinkv1.UpdateDraftRequest](t, bodies["draft-update"+suffix])
		check("draft-update"+suffix, update, update.BodyHtml, want)
		d := readAccess[*uplinkv1.Draft](t, bodies["draft"+suffix])
		check("draft"+suffix, d, d.BodyHtml, want)
	}
}

// TestUplinkDeliveryListFields checks the optional snippet and starred_only: absent, set,
// and starred_only false.
func TestUplinkDeliveryListFields(t *testing.T) {
	bodies := map[string]json.RawMessage{}
	for _, v := range loadUplinkVectors(t).Messages {
		bodies[v.ID] = v.Body
	}
	for id, want := range map[string]*string{
		"delivery-summary": nil, "delivery-summary-snippet": proto.String("Hello Kim, <b> is only text here"),
	} {
		m := readAccess[*uplinkv1.DeliverySummary](t, bodies[id])
		if (m.Snippet == nil) != (want == nil) || m.GetSnippet() != (&uplinkv1.DeliverySummary{Snippet: want}).GetSnippet() {
			t.Errorf("%s: %v", id, m)
		}
	}
	for id, want := range map[string]*bool{
		"deliveries-query": nil, "deliveries-query-starred": proto.Bool(true), "deliveries-query-starred-false": proto.Bool(false),
	} {
		m := readAccess[*uplinkv1.ListDeliveriesRequest](t, bodies[id])
		if (m.StarredOnly == nil) != (want == nil) || want != nil && *m.StarredOnly != *want {
			t.Errorf("%s: %v", id, m)
		}
	}
}

// TestUplinkDeliveryImportant checks is_important and important_only: absent, true and false
// stay different on the wire.
func TestUplinkDeliveryImportant(t *testing.T) {
	bodies := map[string]json.RawMessage{}
	for _, v := range loadUplinkVectors(t).Messages {
		bodies[v.ID] = v.Body
	}
	for suffix, want := range map[string]*bool{
		"": nil, "-important": proto.Bool(true), "-important-false": proto.Bool(false),
	} {
		for id, got := range map[string]*bool{
			"delivery":         readAccess[*uplinkv1.Delivery](t, bodies["delivery"+suffix]).IsImportant,
			"delivery-summary": readAccess[*uplinkv1.DeliverySummary](t, bodies["delivery-summary"+suffix]).IsImportant,
			"deliveries-query": readAccess[*uplinkv1.ListDeliveriesRequest](t, bodies["deliveries-query"+suffix]).ImportantOnly,
			"delivery-patch":   readAccess[*uplinkv1.UpdateDeliveryRequest](t, bodies["delivery-patch"+suffix]).IsImportant,
		} {
			if (got == nil) != (want == nil) || got != nil && *got != *want {
				t.Errorf("%s%s: wrong value or presence", id, suffix)
			}
		}
	}
}

// TestUplinkPreferences checks that never saved, none folded and folded sections are
// told apart.
func TestUplinkPreferences(t *testing.T) {
	bodies := map[string]json.RawMessage{}
	for _, v := range loadUplinkVectors(t).Messages {
		bodies[v.ID] = v.Body
	}
	const (
		important = uplinkv1.PriorityInboxSection_PRIORITY_INBOX_SECTION_IMPORTANT
		starred   = uplinkv1.PriorityInboxSection_PRIORITY_INBOX_SECTION_STARRED
		rest      = uplinkv1.PriorityInboxSection_PRIORITY_INBOX_SECTION_REST
	)
	for _, c := range []struct {
		id     string
		saved  bool
		folded []uplinkv1.PriorityInboxSection
	}{
		{"preferences-never-saved", false, nil},
		{"preferences-none-folded", true, nil},
		{"preferences", true, []uplinkv1.PriorityInboxSection{important, rest}},
	} {
		p := readAccess[*uplinkv1.UserPreferences](t, bodies[c.id])
		if (p.UpdatedAt != nil) != c.saved || !slices.Equal(p.FoldedPrioritySections, c.folded) {
			t.Errorf("%s: %v", c.id, p)
		}
	}
	for id, want := range map[string][]uplinkv1.PriorityInboxSection{
		"preferences-put": {important, starred, rest}, "preferences-put-none": nil,
	} {
		if r := readAccess[*uplinkv1.UpdateUserPreferencesRequest](t, bodies[id]); !slices.Equal(r.FoldedPrioritySections, want) {
			t.Errorf("%s: %v", id, r)
		}
	}
}

func TestUplinkRefusedBodies(t *testing.T) {
	for _, v := range loadUplinkVectors(t).RefusedBodies {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
		if err != nil {
			t.Fatal(err)
		}
		if err := protojson.Unmarshal(v.Body, mt.New().Interface()); err == nil {
			t.Errorf("%s: read without an error", v.ID)
		}
	}
}

func TestUplinkAbsentFields(t *testing.T) {
	for typ, names := range loadUplinkVectors(t).AbsentFields {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
		if err != nil {
			t.Fatal(err)
		}
		for _, name := range names {
			if mt.Descriptor().Fields().ByName(protoreflect.Name(name)) != nil {
				t.Errorf("%s has %s", typ, name)
			}
		}
	}
}

// uplinkEnumsValid is the check that a server makes after it has decoded a
// request: every enum that is sent, or required, is a known value and not
// UNSPECIFIED, also in a list. Enums in requests without presence are the required
// ones.
func uplinkEnumsValid(m protoreflect.Message) bool {
	fields := m.Descriptor().Fields()
	for i := range fields.Len() {
		f := fields.Get(i)
		if f.Enum() == nil || f.HasPresence() && !m.Has(f) {
			continue
		}
		known := func(v protoreflect.Value) bool {
			return v.Enum() != 0 && f.Enum().Values().ByNumber(v.Enum()) != nil
		}
		if f.IsList() {
			list := m.Get(f).List()
			for j := range list.Len() {
				if !known(list.Get(j)) {
					return false
				}
			}
		} else if !known(m.Get(f)) {
			return false
		}
	}
	return true
}

func TestUplinkEnumRequests(t *testing.T) {
	for _, v := range loadUplinkVectors(t).EnumRequests {
		mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
		if err != nil {
			t.Fatal(err)
		}
		m := mt.New()
		if err := protojson.Unmarshal(v.Body, m.Interface()); err != nil {
			t.Errorf("%s: %v", v.ID, err)
		} else if got := uplinkEnumsValid(m); got != v.Valid {
			t.Errorf("%s: valid %v", v.ID, got)
		}
	}
}

func uplinkProven(d *uplinkv1.Domain, connection string, status uplinkv1.DomainVerificationStatus, revision int64, p *uplinkv1.DomainBindingProof) bool {
	return connection != "" && status == uplinkv1.DomainVerificationStatus_DOMAIN_VERIFICATION_STATUS_VERIFIED && p != nil &&
		p.Domain == d.Domain && p.ConnectionId == connection && p.BindingRevision == revision
}

func uplinkOutboundProven(d *uplinkv1.Domain) bool {
	v := d.GetOutboundVerification()
	return uplinkProven(d, d.OutboundConnectionId, v.GetStatus(), v.GetBindingRevision(), v.GetProof())
}

func uplinkInboundProven(d *uplinkv1.Domain) bool {
	v := d.GetInboundVerification()
	return v.GetEnvelopeRoutingVerified() && uplinkProven(d, d.InboundConnectionId, v.GetStatus(), v.GetBindingRevision(), v.GetProof())
}

func TestUplinkDomainProofs(t *testing.T) {
	for _, v := range loadUplinkVectors(t).DomainProofs {
		d := readAccess[*uplinkv1.Domain](t, v.Body)
		if out, in := uplinkOutboundProven(d), uplinkInboundProven(d); out != v.Outbound || in != v.Inbound {
			t.Errorf("%s: outbound %v, inbound %v", v.ID, out, in)
		}
	}
}

func uplinkRevision(expected, current int64) string {
	switch {
	case expected < 1:
		return "invalid_request"
	case expected != current:
		return "revision_conflict"
	}
	return ""
}

func uplinkUpdateDomain(before *uplinkv1.Domain, r *uplinkv1.UpdateDomainRequest) (*uplinkv1.Domain, string) {
	if code := uplinkRevision(r.ExpectedRevision, before.Revision); code != "" {
		return nil, code
	}
	d := proto.CloneOf(before)
	const unverified = uplinkv1.DomainVerificationStatus_DOMAIN_VERIFICATION_STATUS_UNVERIFIED
	if r.OutboundConnectionId != nil && *r.OutboundConnectionId != d.OutboundConnectionId {
		d.OutboundConnectionId = *r.OutboundConnectionId
		d.OutboundVerification = &uplinkv1.OutboundDomainVerification{Status: unverified, BindingRevision: d.OutboundVerification.BindingRevision + 1}
	}
	if r.InboundConnectionId != nil && *r.InboundConnectionId != d.InboundConnectionId {
		d.InboundConnectionId = *r.InboundConnectionId
		d.InboundVerification = &uplinkv1.InboundDomainVerification{Status: unverified, BindingRevision: d.InboundVerification.BindingRevision + 1}
	}
	if !proto.Equal(d, before) {
		d.Revision++
	}
	return d, ""
}

func TestUplinkDomainUpdates(t *testing.T) {
	for _, v := range loadUplinkVectors(t).DomainUpdates {
		t.Run(v.ID, func(t *testing.T) {
			before := readAccess[*uplinkv1.Domain](t, v.Before)
			got, code := uplinkUpdateDomain(before, readAccess[*uplinkv1.UpdateDomainRequest](t, v.Request))
			if code != v.Error {
				t.Fatalf("error %q, want %q", code, v.Error)
			}
			if code != "" {
				return
			}
			uplinkEqual(t, "after", got, readAccess[*uplinkv1.Domain](t, v.After))
			if got.OutboundConnectionId != before.OutboundConnectionId && uplinkOutboundProven(got) ||
				got.InboundConnectionId != before.InboundConnectionId && uplinkInboundProven(got) {
				t.Error("a proof outlived its binding")
			}
		})
	}
}

func uplinkUpdateMailbox(before *uplinkv1.Mailbox, r *uplinkv1.UpdateMailboxRequest, admin bool, elsewhere []string) (*uplinkv1.Mailbox, string) {
	if code := uplinkRevision(r.ExpectedRevision, before.Revision); code != "" {
		return nil, code
	}
	m := proto.CloneOf(before)
	if r.Name != nil {
		if *r.Name == "" {
			return nil, "invalid_request"
		}
		m.Name = *r.Name
	}
	if r.Sensitive != nil && *r.Sensitive != before.Sensitive {
		switch {
		case before.Sensitive:
			return nil, "sensitive_downgrade"
		case before.MailboxClass != uplinkv1.MailboxClass_MAILBOX_CLASS_HUMAN:
			return nil, "invalid_request"
		case !admin:
			return nil, "permission_denied"
		}
		m.Sensitive = true
	}
	if r.Addresses != nil {
		if before.Sensitive && !admin {
			return nil, "permission_denied"
		}
		for _, a := range r.Addresses.Values {
			if slices.Contains(elsewhere, a) {
				return nil, "address_in_use"
			}
		}
		m.Addresses = r.Addresses.Values
	}
	if r.OutboundLimits != nil {
		m.OutboundLimits = r.OutboundLimits
	}
	if !proto.Equal(m, before) {
		m.Revision++
	}
	return m, ""
}

func TestUplinkMailboxUpdates(t *testing.T) {
	for _, v := range loadUplinkVectors(t).MailboxUpdates {
		t.Run(v.ID, func(t *testing.T) {
			before := readAccess[*uplinkv1.Mailbox](t, v.Before)
			got, code := uplinkUpdateMailbox(before, readAccess[*uplinkv1.UpdateMailboxRequest](t, v.Request), v.PolicyAdmin, v.ActiveElsewhere)
			if code != v.Error {
				t.Fatalf("error %q, want %q", code, v.Error)
			}
			if code == "" {
				uplinkEqual(t, "after", got, readAccess[*uplinkv1.Mailbox](t, v.After))
			}
		})
	}
}

// uplinkPolicy is a reference evaluator for the rules under "Permissions" in
// admin.proto.
type uplinkPolicy struct {
	capabilities map[string]*policyv1.Capability
	directory    *hivev1.PrincipalDirectory
	policy       *policyv1.Policy
	bundles      *policyv1.ListBundlesResponse
	c            uplinkCase
	mailbox      *uplinkv1.Mailbox
}

const (
	uplinkRead      = "uplink:mailbox:read"
	uplinkSensitive = "uplink:mailbox:read_sensitive"
	uplinkDraft     = "uplink:mailbox:draft"
	uplinkSend      = "uplink:mailbox:send"
	uplinkApprove   = "uplink:mailbox:approve_send"
	uplinkAuthorize = "uplink:mailbox:authorize_send"
	uplinkManage    = "uplink:mailbox:manage"
	uplinkProvider  = "uplink:provider:manage"
)

// entry is the caller in a fresh directory.
func (p *uplinkPolicy) entry() *hivev1.DirectoryPrincipal {
	if !p.c.DirectoryStale {
		for _, e := range p.directory.Principals {
			if e.Kind == p.c.Caller.Kind && e.Principal == p.c.Caller.Principal {
				return e
			}
		}
	}
	return nil
}

func (p *uplinkPolicy) self() string { return p.c.Caller.Kind + ":" + p.c.Caller.Principal }

// direct reports whether a rule names the caller, the permission and the mailbox.
func (p *uplinkPolicy) direct(permission string) bool {
	for _, r := range p.policy.Rules {
		if !slices.Contains(r.Principals, p.self()) {
			continue
		}
		for _, g := range r.Grants {
			if g.Permission == permission && len(g.Scope) == 1 && g.Scope["mailbox"] == p.mailbox.Id {
				return true
			}
		}
	}
	return false
}

// matches reports whether principals name the user, also through a group or a
// team.
func (p *uplinkPolicy) matches(principals []string) bool {
	for _, name := range principals {
		if name == p.self() || name == "*" {
			return true
		}
		if team, ok := strings.CutPrefix(name, "team:"); ok && slices.Contains(p.entry().GetTeams(), team) {
			return true
		}
		if group, ok := strings.CutPrefix(name, "group:"); ok {
			for _, g := range p.policy.Groups {
				if g.Name == group && slices.Contains(g.Members, p.self()) {
					return true
				}
			}
		}
	}
	return false
}

func (p *uplinkPolicy) inScope(scope map[string]string) bool {
	for key, value := range scope {
		if key != "mailbox" || value != p.mailbox.Id {
			return false
		}
	}
	return true
}

func uplinkNames(granted, permission string, privileged bool) bool {
	g, w := strings.Split(granted, ":"), strings.Split(permission, ":")
	return len(g) == 3 && g[2] == w[2] && (g[0] == w[0] || g[0] == "*") && (g[1] == w[1] || g[1] == "*" && !privileged)
}

// uplinkOpenTo reports whether a direct grant can let the agent into the mailbox: its
// own AGENT one, or a HUMAN one, where the grant is what the owner chose.
func uplinkOpenTo(m *uplinkv1.Mailbox, agentID string) bool {
	switch m.MailboxClass {
	case uplinkv1.MailboxClass_MAILBOX_CLASS_AGENT:
		return m.AssignedAgentId == agentID
	case uplinkv1.MailboxClass_MAILBOX_CLASS_HUMAN:
		return true
	}
	return false
}

func (p *uplinkPolicy) granted(permission string) bool {
	if slices.Contains(p.c.Revoked, permission) {
		return false
	}
	if p.c.Caller.Kind == "agent" {
		return uplinkOpenTo(p.mailbox, p.c.Caller.Principal) &&
			(permission == uplinkRead || permission == uplinkSensitive || permission == uplinkDraft) && p.direct(permission) &&
			p.entry().GetAgentAccessState() == hivev1.AgentAccessState_AGENT_ACCESS_STATE_ACTIVE
	}
	if p.c.Caller.Kind != "user" {
		return false
	}
	capability := p.capabilities[permission]
	if capability.ExplicitOnly {
		return p.direct(permission)
	}
	for _, r := range p.policy.Rules {
		for _, g := range r.Grants {
			if (g.Permission == "*" && len(g.Scope) == 0 || uplinkNames(g.Permission, permission, capability.Privileged)) &&
				p.inScope(g.Scope) && p.matches(r.Principals) {
				return true
			}
		}
	}
	if capability.Privileged && p.c.BundlesStale {
		return false
	}
	for _, a := range slices.Concat(p.policy.BundleAssignments, p.bundles.Assignments) {
		for _, b := range p.bundles.Bundles {
			if b.Name != a.Bundle || !p.matches(a.Principals) {
				continue
			}
			for _, g := range b.Grants {
				if uplinkNames(g.Permission, permission, capability.Privileged) && p.inScope(g.Scope) && p.inScope(a.Scope) &&
					(!capability.Privileged || len(g.Scope)+len(a.Scope) == 0) {
					return true
				}
			}
		}
	}
	return false
}

func (p *uplinkPolicy) allowed(op string) bool {
	read := uplinkRead
	if p.mailbox.Sensitive {
		read = uplinkSensitive
	}
	switch op {
	case "manage":
		return p.granted(uplinkManage)
	case "read":
		return p.granted(read)
	case "draft":
		return p.granted(read) && p.granted(uplinkDraft)
	case "send":
		return p.allowed("see_draft") && p.granted(uplinkSend)
	case "approve":
		return p.granted(read) && p.granted(uplinkSend) && p.granted(uplinkApprove)
	case "authorize_send":
		return p.granted(read) && p.granted(uplinkAuthorize)
	case "see_draft", "MAILBOX_EVENT_KIND_DRAFT_CREATED", "MAILBOX_EVENT_KIND_DRAFT_UPDATED", "MAILBOX_EVENT_KIND_DRAFT_DELETED":
		return p.granted(read) && (p.granted(uplinkDraft) || p.granted(uplinkApprove))
	}
	return uplinkv1.MailboxEventKind_value[op] != 0 && p.granted(read)
}

// loadUplinkPolicy returns the evaluator without a case, and the mailboxes.
func loadUplinkPolicy(t *testing.T) (uplinkPolicy, map[string]*uplinkv1.Mailbox) {
	t.Helper()
	v := loadUplinkVectors(t).Authorization
	p := uplinkPolicy{
		capabilities: map[string]*policyv1.Capability{},
		directory:    readAccess[*hivev1.PrincipalDirectory](t, v.Directory),
		policy:       readAccess[*policyv1.Policy](t, v.Policy),
		bundles:      readAccess[*policyv1.ListBundlesResponse](t, v.Bundles),
	}
	for _, c := range readAccess[*policyv1.ListCapabilitiesResponse](t, v.Capabilities).Capabilities {
		p.capabilities[c.Name] = c
		if c.ExplicitOnly && !c.Privileged {
			t.Errorf("%s is explicit_only and not privileged", c.Name)
		}
	}
	mailboxes := map[string]*uplinkv1.Mailbox{}
	for _, raw := range v.Mailboxes {
		m := readAccess[*uplinkv1.Mailbox](t, raw)
		mailboxes[m.Id] = m
	}
	return p, mailboxes
}

func TestUplinkAuthorization(t *testing.T) {
	p, mailboxes := loadUplinkPolicy(t)
	for _, c := range loadUplinkVectors(t).Authorization.Cases {
		t.Run(c.ID, func(t *testing.T) {
			p := p
			p.c, p.mailbox = c, mailboxes[c.MailboxID]
			if p.mailbox == nil {
				t.Fatalf("no mailbox %q", c.MailboxID)
			}
			if got := p.allowed(c.Op); got != c.Allowed {
				t.Errorf("allowed %v, want %v", got, c.Allowed)
			}
		})
	}
}

// uplinkSenderToken is what a page_token of the sender list is bound to, and where
// the next page starts.
type uplinkSenderToken struct {
	caller, mailboxID string
	pageSize          int32
	admin             bool
	next              int
}

// uplinkSenders is a reference server for GET /v1/sender-identities.
func uplinkSenders(p uplinkPolicy, mailboxes map[string]*uplinkv1.Mailbox, all []*uplinkv1.SenderIdentity,
	r *uplinkv1.ListSenderIdentitiesRequest, token *uplinkSenderToken,
) (ids []string, next *uplinkSenderToken, code string) {
	p.mailbox = &uplinkv1.Mailbox{}
	admin := p.granted(uplinkProvider)
	if !admin {
		if r.MailboxId == "" {
			return nil, nil, "permission_denied"
		}
		if p.mailbox = mailboxes[r.MailboxId]; p.mailbox == nil {
			return nil, nil, "not_found"
		}
		authorizes := p.allowed("authorize_send") && p.mailbox.MailboxClass != uplinkv1.MailboxClass_MAILBOX_CLASS_UNSPECIFIED
		if !p.allowed("read") || !p.granted(uplinkDraft) && !p.granted(uplinkSend) && !authorizes {
			return nil, nil, "not_found"
		}
	}
	bound := uplinkSenderToken{caller: p.self(), mailboxID: r.MailboxId, pageSize: r.PageSize, admin: admin}
	if token != nil {
		bound.next = token.next
		if *token != bound {
			return nil, nil, "invalid_request"
		}
	}
	for _, s := range all {
		if (r.MailboxId == "" || s.MailboxId == r.MailboxId) && (admin || s.Verified && s.GetEnabled()) {
			ids = append(ids, s.Id)
		}
	}
	ids = ids[bound.next:]
	if size := int(r.PageSize); size > 0 && len(ids) > size {
		ids = ids[:size]
		bound.next += size
		return ids, &bound, ""
	}
	return ids, nil, ""
}

func TestUplinkSenderLookups(t *testing.T) {
	v := loadUplinkVectors(t).Authorization
	p, mailboxes := loadUplinkPolicy(t)
	var all []*uplinkv1.SenderIdentity
	for _, raw := range v.SenderIdentities {
		all = append(all, readAccess[*uplinkv1.SenderIdentity](t, raw))
	}
	tokens := map[string]*uplinkSenderToken{}
	for _, l := range v.SenderLookups {
		var token *uplinkSenderToken
		if l.TokenOf != "" {
			if token = tokens[l.TokenOf]; token == nil {
				t.Fatalf("%s: %s gave no token", l.ID, l.TokenOf)
			}
		}
		p := p
		p.c = l.uplinkCase
		ids, next, code := uplinkSenders(p, mailboxes, all, readAccess[*uplinkv1.ListSenderIdentitiesRequest](t, l.Request), token)
		tokens[l.ID] = next
		if code != l.Error || !slices.Equal(ids, l.IDs) || (next != nil) != l.NextPage {
			t.Errorf("%s: %v, next page %v, error %q", l.ID, ids, next != nil, code)
		}
	}
}

// uplinkHref is the rule of BodyLink.href. The first class is printable ASCII
// without "/", "?", "#", "@" and "\\".
var uplinkHref = regexp.MustCompile(`^(?i:https?://[!-"$-.0->A-\[\]-~]+(?:[/?#][!-~]*)?|mailto:[!-~]+)$`)

func uplinkBlocksValid(blocks []*uplinkv1.BodyBlock, depth int) bool {
	for _, b := range blocks {
		ok := false
		switch b := b.Block.(type) {
		case *uplinkv1.BodyBlock_Paragraph:
			ok = uplinkSpansValid(b.Paragraph.Spans, depth+1)
		case *uplinkv1.BodyBlock_Quote:
			ok = uplinkBlocksValid(b.Quote.Blocks, depth+1)
		case *uplinkv1.BodyBlock_List:
			ok = !slices.ContainsFunc(b.List.Items, func(i *uplinkv1.BodyListItem) bool { return !uplinkBlocksValid(i.Blocks, depth+1) })
		}
		if !ok || depth > 8 {
			return false
		}
	}
	return true
}

func uplinkSpansValid(spans []*uplinkv1.BodySpan, depth int) bool {
	for _, s := range spans {
		ok := false
		switch s := s.Span.(type) {
		case *uplinkv1.BodySpan_Text:
			ok = true
		case *uplinkv1.BodySpan_Emphasis:
			ok = uplinkSpansValid(s.Emphasis.Spans, depth+1)
		case *uplinkv1.BodySpan_Link:
			ok = uplinkHref.MatchString(s.Link.Href)
		}
		if !ok || depth > 8 {
			return false
		}
	}
	return true
}

func TestUplinkDeliveries(t *testing.T) {
	for _, v := range loadUplinkVectors(t).Deliveries {
		d := readAccess[*uplinkv1.Delivery](t, v.Body)
		valid := uplinkBlocksValid(d.BodyBlocks, 1)
		switch d.Direction {
		case uplinkv1.MailDirection_MAIL_DIRECTION_INBOUND:
			valid = valid && len(d.Bcc) == 0 && d.SubmissionId == ""
		case uplinkv1.MailDirection_MAIL_DIRECTION_OUTBOUND:
			valid = valid && d.AuthSignals == nil && d.SubmissionId != ""
		default:
			valid = false
		}
		if valid != v.Valid {
			t.Errorf("%s: valid %v", v.ID, valid)
		}
	}
}

func TestUplinkIsolation(t *testing.T) {
	for _, v := range loadUplinkVectors(t).Isolation {
		for _, d := range v.Deliveries {
			raw, err := wire.Marshal(readAccess[*uplinkv1.Delivery](t, d.Body))
			if err != nil {
				t.Fatal(err)
			}
			if len(d.Hidden) == 0 {
				t.Errorf("%s: nothing is hidden", v.ID)
			}
			for _, s := range d.Hidden {
				if strings.Contains(string(raw), s) {
					t.Errorf("%s: shows %s", v.ID, s)
				}
			}
		}
	}
}

type uplinkObject struct {
	size   int64
	sha256 string
}

type uplinkUpload struct {
	caller   string
	revision int64
	ref      *uplinkv1.AttachmentRef
}

type uplinkRun struct {
	request    proto.Message
	submission *uplinkv1.Submission
}

// uplinkDrafts is a reference server for one draft, by the rules of mail.proto.
type uplinkDrafts struct {
	t          *testing.T
	callers    map[string]uplinkCaller
	identities map[string]uplinkIdentity
	draft      *uplinkv1.Draft
	ownReplyTo []*uplinkv1.EmailAddress
	hashes     map[string]string // content to snapshot_hash
	storage    map[string]uplinkObject
	uploads    map[string]uplinkUpload
	pinned     map[string]uplinkObject
	finalized  map[string]int64 // attachment to the revision that added it
	runs       map[string]uplinkRun
	submission *uplinkv1.Submission
	submitter  string
	called     bool            // the provider, for the submission
	unknown    map[string]bool // recipients that the provider may have
	deleted    bool

	mailbox        *uplinkv1.Mailbox // nil: not looked at
	authorizations map[string]*uplinkv1.AgentSendAuthorization
	used           map[string]uplinkUsed
}

func (s *uplinkDrafts) actor(name string) *commonv1.ActorRef {
	return readAccess[*commonv1.ActorRef](s.t, s.callers[name].Actor)
}

// content is what snapshot_hash covers.
func (s *uplinkDrafts) content(d *uplinkv1.Draft) string {
	raw, err := wire.Marshal(&uplinkv1.Draft{
		From: d.From, ReplyTo: d.ReplyTo, To: d.To, Cc: d.Cc, Bcc: d.Bcc, Subject: d.Subject, BodyText: d.BodyText, BodyHtml: d.BodyHtml,
		InReplyToDeliveryId: d.InReplyToDeliveryId, Attachments: withoutIDs(d.Attachments),
	})
	if err != nil {
		s.t.Fatal(err)
	}
	return string(raw)
}

func withoutIDs(refs []*uplinkv1.AttachmentRef) []*uplinkv1.AttachmentRef {
	var out []*uplinkv1.AttachmentRef
	for _, r := range refs {
		r = proto.CloneOf(r)
		r.Id = ""
		out = append(out, r)
	}
	return out
}

// resolve fills in what the draft takes from its sender identity.
func (s *uplinkDrafts) resolve(d *uplinkv1.Draft) {
	id := s.identities[d.SenderIdentityId]
	d.From = &uplinkv1.EmailAddress{Address: uplinkCanonical(id.Address), DisplayName: id.DisplayName}
	d.ReplyTo = s.ownReplyTo
	if len(d.ReplyTo) == 0 && id.ReplyToAddress != "" {
		d.ReplyTo = []*uplinkv1.EmailAddress{{Address: uplinkCanonical(id.ReplyToAddress)}}
	}
}

// change commits d as a new revision. The hash of new content is the one that the
// vector has; it must be new too.
func (s *uplinkDrafts) change(d *uplinkv1.Draft, step uplinkStep) {
	s.resolve(d)
	d.Revision++
	d.Status = uplinkv1.DraftStatus_DRAFT_STATUS_EDITING
	d.SnapshotHash = s.hash(d, readAccess[*uplinkv1.Draft](s.t, step.Draft).SnapshotHash)
	s.draft = d
}

func (s *uplinkDrafts) hash(d *uplinkv1.Draft, next string) string {
	content := s.content(d)
	if known, ok := s.hashes[content]; ok {
		return known
	}
	for _, used := range s.hashes {
		if used == next {
			s.t.Errorf("%s stands for two contents", next)
		}
	}
	s.hashes[content] = next
	return next
}

func (s *uplinkDrafts) run(step uplinkStep) string {
	c := s.callers[step.Caller]
	d := proto.CloneOf(s.draft)
	submitted := d.Status == uplinkv1.DraftStatus_DRAFT_STATUS_SUBMITTED
	switch step.Op {
	case "put":
		s.storage[step.AttachmentID] = uplinkObject{step.SizeBytes, step.SHA256}
		return ""
	case "revoke":
		for name, right := range map[string]*bool{"send": &c.Send, "approve": &c.Approve, "authorize": &c.Authorize, "read": &c.Read, "draft": &c.Draft} {
			if name == step.Right {
				*right = false
			}
		}
		c.inactive = c.inactive || step.Right == "active"
		s.callers[step.Caller] = c
		return ""
	case "identity":
		s.identities[step.IdentityID] = step.Identity
		s.change(d, step)
		return ""
	case "dispatch":
		s.dispatch(step)
		return ""
	case "reconcile":
		s.reconcile(step)
		return ""
	case "authorize", "update_authorization", "revoke_authorization":
		return s.authorize(step, c)
	case "usage":
		want := readAccess[*uplinkv1.AgentSendAuthorizationUsage](s.t, step.Usage)
		used := s.used[want.AuthorizationId]
		uplinkEqual(s.t, "usage", &uplinkv1.AgentSendAuthorizationUsage{
			AuthorizationId: want.AuthorizationId, HourlyUsed: &used.Hourly, DailyUsed: &used.Daily,
		}, want)
		return ""
	}
	if !s.opens(step.Caller) || s.deleted {
		return "not_found"
	}
	switch step.Op {
	case "get":
		return ""
	case "download_link":
		o, ok := s.pinned[step.AttachmentID]
		if !ok {
			return "not_found"
		}
		if o.sha256 != step.StoredSHA256 {
			s.t.Errorf("the link is for %s", o.sha256)
		}
		return ""
	case "submit":
		return s.submit(step, c, d)
	case "submit_authorized":
		return s.submitAuthorized(step, d)
	}
	if !c.Draft || !uplinkMayChange(s.actor(step.Caller), d.Author) {
		return "permission_denied"
	}
	upload, uploaded := s.uploads[step.AttachmentID]
	if step.Op == "finalize" {
		if !uploaded {
			return "not_found"
		}
		if upload.caller != step.Caller {
			return "permission_denied"
		}
	}
	if submitted {
		return "state_conflict"
	}
	switch step.Op {
	case "update":
		r := readAccess[*uplinkv1.UpdateDraftRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		for _, a := range slices.Concat(r.ReplyTo, r.To, r.Cc, r.Bcc) {
			if a.Address = uplinkCanonical(a.Address); !uplinkAddress(a.Address) {
				return "invalid_request"
			}
		}
		s.ownReplyTo = r.ReplyTo
		d.SenderIdentityId, d.To, d.Cc, d.Bcc = r.SenderIdentityId, r.To, r.Cc, r.Bcc
		d.Subject, d.BodyText, d.BodyHtml, d.InReplyToDeliveryId = r.Subject, r.BodyText, r.BodyHtml, r.InReplyToDeliveryId
		s.change(d, step)
	case "delete":
		r := readAccess[*uplinkv1.DeleteDraftRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		s.deleted = true
	case "request_review":
		r := readAccess[*uplinkv1.RequestDraftReviewRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		if r.ExpectedSnapshotHash != d.SnapshotHash {
			return "snapshot_conflict"
		}
		if d.Status != uplinkv1.DraftStatus_DRAFT_STATUS_EDITING {
			return "state_conflict"
		}
		d.Revision++
		d.Status = uplinkv1.DraftStatus_DRAFT_STATUS_PENDING_REVIEW
		s.draft = d
	case "upload_intent":
		r := readAccess[*uplinkv1.CreateDraftAttachmentUploadIntentRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		s.uploads[step.AttachmentID] = uplinkUpload{step.Caller, d.Revision, &uplinkv1.AttachmentRef{
			Id: step.AttachmentID, Filename: r.Filename, MediaType: r.MediaType, SizeBytes: r.SizeBytes, Sha256: r.Sha256,
		}}
	case "finalize":
		r := readAccess[*uplinkv1.FinalizeDraftAttachmentRequest](s.t, step.Request)
		if at := s.finalized[step.AttachmentID]; at != 0 && at == d.Revision && r.ExpectedRevision == at-1 {
			return ""
		}
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		if upload.revision != d.Revision {
			return "revision_conflict"
		}
		o := s.storage[step.AttachmentID]
		if o.size != upload.ref.SizeBytes || o.sha256 != upload.ref.Sha256 {
			return "state_conflict"
		}
		s.pinned[step.AttachmentID] = o
		d.Attachments = append(d.Attachments, upload.ref)
		s.change(d, step)
		s.finalized[step.AttachmentID] = d.Revision
	case "delete_attachment":
		r := readAccess[*uplinkv1.DeleteDraftAttachmentRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
			return code
		}
		d.Attachments = slices.DeleteFunc(d.Attachments, func(a *uplinkv1.AttachmentRef) bool { return a.Id == step.AttachmentID })
		delete(s.pinned, step.AttachmentID)
		s.change(d, step)
	default:
		s.t.Fatalf("unknown op %q", step.Op)
	}
	return ""
}

func (c uplinkCaller) seesDrafts() bool { return c.Read && (c.Draft || c.Approve) }

// uplinkMayChange reports whether the caller may change drafts of the author, given
// the right to draft: an agent only its own.
func uplinkMayChange(caller, author *commonv1.ActorRef) bool {
	switch caller.GetKind() {
	case "user":
		return true
	case "agent":
		return author.GetKind() == "agent" && caller.Id != "" && author.Id == caller.Id
	}
	return false
}

// uplinkNeedsApproval holds for every author who isn't known to be a user.
func uplinkNeedsApproval(author *commonv1.ActorRef) bool { return author.GetKind() != "user" }

func (s *uplinkDrafts) maySend(c uplinkCaller, author *commonv1.ActorRef) bool {
	return c.seesDrafts() && c.Send && (c.Approve || !uplinkNeedsApproval(author))
}

func (s *uplinkDrafts) submit(step uplinkStep, c uplinkCaller, d *uplinkv1.Draft) string {
	r := readAccess[*uplinkv1.SubmitDraftRequest](s.t, step.Request)
	actor := s.actor(step.Caller)
	switch {
	case actor.Kind != "user" || !s.maySend(c, d.Author):
		return "permission_denied"
	case r.IdempotencyKey == "" || len(r.IdempotencyKey) > 255:
		return "invalid_request"
	}
	// Ignored, also when a repeat is compared.
	r.Confirm = false
	key := step.Caller + "\x00" + r.IdempotencyKey
	if run, ok := s.runs[key]; ok {
		if !proto.Equal(run.request, r) {
			return "idempotency_conflict"
		}
		return ""
	}
	if d.Status == uplinkv1.DraftStatus_DRAFT_STATUS_SUBMITTED {
		return "state_conflict"
	}
	if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
		return code
	}
	if r.ExpectedSnapshotHash != d.SnapshotHash {
		return "snapshot_conflict"
	}
	approval := uplinkNeedsApproval(d.Author)
	if approval && d.Status != uplinkv1.DraftStatus_DRAFT_STATUS_PENDING_REVIEW {
		return "state_conflict"
	}
	if len(uplinkRecipients(d)) == 0 {
		return "state_conflict"
	}
	s.queue(step.Caller, d)
	if approval {
		s.submission.ApprovedBy = actor
	}
	s.runs[key] = uplinkRun{r, s.submission}
	return ""
}

// queue makes the submission of a draft that passed every check.
func (s *uplinkDrafts) queue(caller string, d *uplinkv1.Draft) {
	d.Status = uplinkv1.DraftStatus_DRAFT_STATUS_SUBMITTED
	d.Revision++
	s.draft = d
	s.submission = &uplinkv1.Submission{
		Id: "sub_1", MailboxId: d.MailboxId, DraftId: d.Id, SenderIdentityId: d.SenderIdentityId, SubmittedBy: s.actor(caller),
		SnapshotHash: d.SnapshotHash, State: uplinkv1.SubmissionState_SUBMISSION_STATE_QUEUED, Revision: 1,
		CreatedAt: d.CreatedAt, UpdatedAt: d.UpdatedAt,
	}
	for _, r := range uplinkRecipients(d) {
		r.State, r.UpdatedAt = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_QUEUED, d.UpdatedAt
		s.submission.Recipients = append(s.submission.Recipients, r)
	}
	s.submission.RecipientCount = int32(len(s.submission.Recipients))
	s.submitter = caller
}

// uplinkRecipients is the canonical set of recipients: To, Cc and Bcc, each address
// once and with the header where it is first.
func uplinkRecipients(d *uplinkv1.Draft) (out []*uplinkv1.SubmissionRecipientOutcome) {
	seen := map[string]bool{}
	for kind, list := range [][]*uplinkv1.EmailAddress{d.To, d.Cc, d.Bcc} {
		for _, a := range list {
			address := uplinkCanonical(a.Address)
			if !seen[address] {
				seen[address] = true
				out = append(out, &uplinkv1.SubmissionRecipientOutcome{Address: address, HeaderKind: uplinkv1.RecipientHeaderKind(kind + 1)})
			}
		}
	}
	return out
}

// dispatch calls the provider for the recipients that may be sent to, or ends them
// when that isn't allowed any more. While it is unknown what the provider took, it does
// neither.
func (s *uplinkDrafts) dispatch(step uplinkStep) {
	sub := s.submission
	bound := sub.AgentAuthorization
	var open []*uplinkv1.SubmissionRecipientOutcome
	for _, r := range sub.Recipients {
		if r.State == uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_QUEUED ||
			r.State == uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DEFERRED {
			open = append(open, r)
		}
	}
	if len(open) == 0 || len(s.unknown) > 0 || bound != nil && step.DirectoryStale {
		return
	}
	sub.Revision++
	reason := uplinkv1.SubmissionFailureReason_SUBMISSION_FAILURE_REASON_UNSPECIFIED
	if bound == nil && !s.maySend(s.callers[s.submitter], s.draft.Author) || bound != nil && !s.agentMaySend(s.submitter, s.draft) {
		reason = uplinkv1.SubmissionFailureReason_SUBMISSION_FAILURE_REASON_POLICY_REVOKED
	} else if a := s.authorizations[bound.GetAuthorizationId()]; bound != nil && (!uplinkActive(a) || a.Revision != bound.AuthorizationRevision) {
		reason = uplinkv1.SubmissionFailureReason_SUBMISSION_FAILURE_REASON_AUTHORIZATION_REVOKED
	}
	if reason != 0 {
		for _, r := range open {
			r.State, r.FailureReason = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_FAILED_PERMANENT, reason
		}
		sub.State, sub.FailureReason = uplinkAggregate(sub.Recipients), reason
		if !s.called {
			sub.State = uplinkv1.SubmissionState_SUBMISSION_STATE_REVOKED_BEFORE_DISPATCH
			if bound != nil {
				s.reserve(bound.AuthorizationId, -int64(sub.RecipientCount))
			}
		}
		return
	}
	s.called = true
	s.unknown = map[string]bool{}
	for _, r := range open {
		if step.Accepted == nil || slices.Contains(*step.Accepted, r.Address) {
			r.State = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_ACCEPTED
		} else {
			s.unknown[r.Address] = true
		}
	}
	s.settle()
}

// reconcile takes in what the provider says that it took. It sends nothing, so it
// needs no authority.
func (s *uplinkDrafts) reconcile(step uplinkStep) {
	s.submission.Revision++
	for _, r := range s.submission.Recipients {
		accepted := step.Accepted != nil && slices.Contains(*step.Accepted, r.Address)
		if !s.unknown[r.Address] || !accepted && !slices.Contains(step.NotTaken, r.Address) {
			continue
		}
		delete(s.unknown, r.Address)
		if accepted {
			r.State = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_ACCEPTED
		}
	}
	s.settle()
}

func (s *uplinkDrafts) settle() {
	s.submission.State = uplinkAggregate(s.submission.Recipients)
	if len(s.unknown) > 0 {
		s.submission.State = uplinkv1.SubmissionState_SUBMISSION_STATE_AMBIGUOUS_RECONCILING
	}
}

// uplinkUsed is how many recipients count in the current windows.
type uplinkUsed struct {
	Hourly int64 `json:"hourly,string"`
	Daily  int64 `json:"daily,string"`
}

func (s *uplinkDrafts) reserve(id string, n int64) {
	u := s.used[id]
	s.used[id] = uplinkUsed{u.Hourly + n, u.Daily + n}
}

// opens reports whether the caller sees drafts. An agent also needs to be ACTIVE, in a
// mailbox that a grant can open to it.
func (s *uplinkDrafts) opens(name string) bool {
	c, actor := s.callers[name], s.actor(name)
	if actor.Kind == "agent" && (c.inactive || s.mailbox != nil && !uplinkOpenTo(s.mailbox, actor.Id)) {
		return false
	}
	return c.seesDrafts()
}

// letsIn reports whether the agent can get an authorization for the mailbox: it is the
// assigned one, or may read the HUMAN mailbox by its own grant.
func (s *uplinkDrafts) letsIn(agentID string) bool {
	if agentID == "" || !uplinkOpenTo(s.mailbox, agentID) {
		return false
	}
	if s.mailbox.MailboxClass == uplinkv1.MailboxClass_MAILBOX_CLASS_AGENT {
		return true
	}
	for name, c := range s.callers {
		if actor := s.actor(name); actor.Kind == "agent" && actor.Id == agentID && c.Read {
			return true
		}
	}
	return false
}

// agentMaySend reports whether the caller is an agent that may change this draft now.
func (s *uplinkDrafts) agentMaySend(name string, d *uplinkv1.Draft) bool {
	actor := s.actor(name)
	return actor.Kind == "agent" && s.opens(name) && s.callers[name].Draft && uplinkMayChange(actor, d.Author)
}

func uplinkActive(a *uplinkv1.AgentSendAuthorization) bool {
	return a.GetState() == uplinkv1.AgentSendAuthorizationState_AGENT_SEND_AUTHORIZATION_STATE_ACTIVE
}

// uplinkCanonical is an address in lowercase. It changes only A-Z: strings.ToLower
// would turn some other letters into ASCII, such as the Kelvin sign into a k.
func uplinkCanonical(address string) string {
	return strings.Map(func(r rune) rune {
		if 'A' <= r && r <= 'Z' {
			r += 'a' - 'A'
		}
		return r
	}, address)
}

var (
	uplinkLocalPart = regexp.MustCompile("^[a-z0-9!#$%&'+/=?^_`{|}~-]+(\\.[a-z0-9!#$%&'+/=?^_`{|}~-]+)*$")
	uplinkDomain    = regexp.MustCompile(`^([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z0-9]([a-z0-9-]*[a-z0-9])?$`)
)

// uplinkAddress reports whether it is one address in its canonical form.
func uplinkAddress(s string) bool {
	local, domain, _ := strings.Cut(s, "@")
	return uplinkLocalPart.MatchString(local) && uplinkDomain.MatchString(domain)
}

// uplinkAllowlist reports whether it has canonical addresses only, each once.
func uplinkAllowlist(list []string) bool {
	seen := map[string]bool{}
	for _, s := range list {
		if !uplinkAddress(s) || seen[s] {
			return false
		}
		seen[s] = true
	}
	return len(list) > 0
}

// uplinkCanonicalChoice puts the addresses of a request in the form that is stored.
func uplinkCanonicalChoice(replyTo *string, p *uplinkv1.AgentSendRecipientPolicy) {
	*replyTo = uplinkCanonical(*replyTo)
	for i, a := range p.GetAllowedAddresses() {
		p.AllowedAddresses[i] = uplinkCanonical(a)
	}
}

// uplinkChoiceValid reports whether a person said in full who may get mail and how
// much may be sent. Nothing that is missing, empty or 0 is a choice.
func uplinkChoiceValid(replyTo string, p *uplinkv1.AgentSendRecipientPolicy, l *uplinkv1.AgentSendLimitPolicy) bool {
	switch p.GetMode() {
	case uplinkv1.AgentSendRecipientMode_AGENT_SEND_RECIPIENT_MODE_ANY:
		if len(p.AllowedAddresses) > 0 {
			return false
		}
	case uplinkv1.AgentSendRecipientMode_AGENT_SEND_RECIPIENT_MODE_ALLOWLIST:
		if !uplinkAllowlist(p.AllowedAddresses) {
			return false
		}
	default:
		return false
	}
	switch l.GetMode() {
	case uplinkv1.AgentSendLimitMode_AGENT_SEND_LIMIT_MODE_UNLIMITED:
		if uplinkLimited(l) {
			return false
		}
	case uplinkv1.AgentSendLimitMode_AGENT_SEND_LIMIT_MODE_LIMITED:
		if !uplinkLimited(l) || l.HourlyRecipientLimit != nil && *l.HourlyRecipientLimit < 1 ||
			l.DailyRecipientLimit != nil && *l.DailyRecipientLimit < 1 ||
			l.MaxRecipientsPerMessage != nil && *l.MaxRecipientsPerMessage < 1 {
			return false
		}
	default:
		return false
	}
	return uplinkAddress(replyTo)
}

// uplinkLimited reports whether at least one limit is given.
func uplinkLimited(l *uplinkv1.AgentSendLimitPolicy) bool {
	return l.HourlyRecipientLimit != nil || l.DailyRecipientLimit != nil || l.MaxRecipientsPerMessage != nil
}

// uplinkUpdateValid reports whether an update is valid by itself. With LIMITED it may
// name no limit: whether one is left depends on the authorization.
func uplinkUpdateValid(r *uplinkv1.UpdateAgentSendAuthorizationRequest) bool {
	l := r.Limits
	if l.GetMode() != uplinkv1.AgentSendLimitMode_AGENT_SEND_LIMIT_MODE_LIMITED {
		return uplinkChoiceValid(r.ReplyToAddress, r.Recipients, l) &&
			!r.ClearHourlyRecipientLimit && !r.ClearDailyRecipientLimit && !r.ClearMaxRecipientsPerMessage
	}
	if l.HourlyRecipientLimit != nil && r.ClearHourlyRecipientLimit || l.DailyRecipientLimit != nil && r.ClearDailyRecipientLimit ||
		l.MaxRecipientsPerMessage != nil && r.ClearMaxRecipientsPerMessage {
		return false
	}
	if !uplinkLimited(l) {
		l = &uplinkv1.AgentSendLimitPolicy{Mode: uplinkv1.AgentSendLimitMode_AGENT_SEND_LIMIT_MODE_UNLIMITED}
	}
	return uplinkChoiceValid(r.ReplyToAddress, r.Recipients, l)
}

// uplinkNewLimits is the limits after an update. With LIMITED, a limit that the update
// neither gives nor clears stays.
func uplinkNewLimits(before *uplinkv1.AgentSendLimitPolicy, r *uplinkv1.UpdateAgentSendAuthorizationRequest) *uplinkv1.AgentSendLimitPolicy {
	l := proto.CloneOf(r.Limits)
	if l.Mode != uplinkv1.AgentSendLimitMode_AGENT_SEND_LIMIT_MODE_LIMITED {
		return l
	}
	if l.HourlyRecipientLimit == nil && !r.ClearHourlyRecipientLimit {
		l.HourlyRecipientLimit = before.HourlyRecipientLimit
	}
	if l.DailyRecipientLimit == nil && !r.ClearDailyRecipientLimit {
		l.DailyRecipientLimit = before.DailyRecipientLimit
	}
	if l.MaxRecipientsPerMessage == nil && !r.ClearMaxRecipientsPerMessage {
		l.MaxRecipientsPerMessage = before.MaxRecipientsPerMessage
	}
	return l
}

func TestUplinkSendChoices(t *testing.T) {
	for _, v := range loadUplinkVectors(t).SendChoices {
		r := &uplinkv1.CreateAgentSendAuthorizationRequest{}
		if err := protojson.Unmarshal(v.Body, r); err != nil {
			t.Errorf("%s: %v", v.ID, err)
			continue
		}
		written := proto.CloneOf(r)
		uplinkCanonicalChoice(&r.ReplyToAddress, r.Recipients)
		if v.Canonical != nil {
			written.ReplyToAddress, written.Recipients.AllowedAddresses = v.Canonical.ReplyToAddress, v.Canonical.AllowedAddresses
		}
		if v.Valid {
			uplinkEqual(t, v.ID, r, written)
		}
		if got := r.AgentId != "" && r.SenderIdentityId != "" && uplinkChoiceValid(r.ReplyToAddress, r.Recipients, r.Limits); got != v.Valid {
			t.Errorf("%s: valid %v", v.ID, got)
		}
	}
}

// authorize runs the calls of people that manage authorizations.
func (s *uplinkDrafts) authorize(step uplinkStep, c uplinkCaller) string {
	actor := s.actor(step.Caller)
	if !c.Read {
		return "not_found"
	}
	if actor.Kind != "user" || !c.Authorize {
		return "permission_denied"
	}
	var want *uplinkv1.AgentSendAuthorization // for what Uplink makes: the ID
	if step.Error == "" {
		want = readAccess[*uplinkv1.AgentSendAuthorization](s.t, step.Authorization)
	}
	now := s.draft.UpdatedAt
	if step.Op == "authorize" {
		r := readAccess[*uplinkv1.CreateAgentSendAuthorizationRequest](s.t, step.Request)
		uplinkCanonicalChoice(&r.ReplyToAddress, r.Recipients)
		if _, known := s.identities[r.SenderIdentityId]; !known || !uplinkChoiceValid(r.ReplyToAddress, r.Recipients, r.Limits) ||
			!s.letsIn(r.AgentId) {
			return "invalid_request"
		}
		for _, a := range s.authorizations {
			if a.SenderIdentityId == r.SenderIdentityId && uplinkActive(a) {
				return "state_conflict"
			}
		}
		a := &uplinkv1.AgentSendAuthorization{
			Id: want.GetId(), MailboxId: s.mailbox.Id, AgentId: r.AgentId, SenderIdentityId: r.SenderIdentityId,
			ReplyToAddress: r.ReplyToAddress, Recipients: r.Recipients, Limits: r.Limits,
			State:    uplinkv1.AgentSendAuthorizationState_AGENT_SEND_AUTHORIZATION_STATE_ACTIVE,
			Revision: 1, AuthorizedBy: actor, CreatedAt: now, UpdatedAt: now,
		}
		s.authorizations[a.Id] = a
		uplinkEqual(s.t, "authorization", a, want)
		return ""
	}
	// Each scenario changes only this one.
	a := proto.CloneOf(s.authorizations["asa_1"])
	if step.Op == "revoke_authorization" {
		r := readAccess[*uplinkv1.RevokeAgentSendAuthorizationRequest](s.t, step.Request)
		if code := uplinkRevision(r.ExpectedRevision, a.Revision); code != "" {
			return code
		}
		if !uplinkActive(a) {
			return "state_conflict"
		}
		a.State = uplinkv1.AgentSendAuthorizationState_AGENT_SEND_AUTHORIZATION_STATE_REVOKED
		a.Revision++
		a.RevokedBy, a.RevokedAt = actor, now
	} else {
		r := readAccess[*uplinkv1.UpdateAgentSendAuthorizationRequest](s.t, step.Request)
		uplinkCanonicalChoice(&r.ReplyToAddress, r.Recipients)
		if !uplinkUpdateValid(r) {
			return "invalid_request"
		}
		if code := uplinkRevision(r.ExpectedRevision, a.Revision); code != "" {
			return code
		}
		if !uplinkActive(a) {
			return "state_conflict"
		}
		a.ReplyToAddress, a.Recipients, a.Limits = r.ReplyToAddress, r.Recipients, uplinkNewLimits(a.Limits, r)
		if !uplinkChoiceValid(a.ReplyToAddress, a.Recipients, a.Limits) {
			return "invalid_request"
		}
		if !proto.Equal(a, s.authorizations["asa_1"]) {
			a.Revision++
			a.AuthorizedBy = actor
		}
	}
	s.authorizations[a.Id] = a
	uplinkEqual(s.t, "authorization", a, want)
	return ""
}

// uplinkCovers reports whether an authorization covers the message to these recipients,
// apart from what was sent before. One that isn't a full choice covers nothing.
func uplinkCovers(a *uplinkv1.AgentSendAuthorization, d *uplinkv1.Draft, recipients []*uplinkv1.SubmissionRecipientOutcome) bool {
	if !uplinkChoiceValid(a.ReplyToAddress, a.Recipients, a.Limits) {
		return false
	}
	replyTo := d.ReplyTo
	if len(replyTo) == 0 {
		replyTo = []*uplinkv1.EmailAddress{d.From}
	}
	for _, r := range replyTo {
		if uplinkCanonical(r.Address) != a.ReplyToAddress {
			return false
		}
	}
	if a.Recipients.Mode == uplinkv1.AgentSendRecipientMode_AGENT_SEND_RECIPIENT_MODE_ALLOWLIST {
		for _, r := range recipients {
			if !slices.Contains(a.Recipients.AllowedAddresses, r.Address) {
				return false
			}
		}
	}
	return uplinkFits(a.Limits, uplinkUsed{}, int64(len(recipients))) &&
		(a.Limits.MaxRecipientsPerMessage == nil || len(recipients) <= int(*a.Limits.MaxRecipientsPerMessage))
}

func uplinkFits(l *uplinkv1.AgentSendLimitPolicy, used uplinkUsed, n int64) bool {
	return uplinkHasRoom(l.HourlyRecipientLimit, used.Hourly, n) && uplinkHasRoom(l.DailyRecipientLimit, used.Daily, n)
}

// uplinkHasRoom reports whether n more fit. used+n could wrap around, so it subtracts:
// used is never negative and a limit is at least 1.
func uplinkHasRoom(limit *int64, used, n int64) bool {
	return limit == nil || n <= *limit-used
}

func (s *uplinkDrafts) submitAuthorized(step uplinkStep, d *uplinkv1.Draft) string {
	r := readAccess[*uplinkv1.SubmitAuthorizedDraftRequest](s.t, step.Request)
	actor := s.actor(step.Caller)
	if !s.agentMaySend(step.Caller, d) {
		return "permission_denied"
	}
	if r.ExpectedRevision < 1 || r.ExpectedSnapshotHash == "" || r.AuthorizationId == "" || r.ExpectedAuthorizationRevision < 1 ||
		r.IdempotencyKey == "" || len(r.IdempotencyKey) > 255 {
		return "invalid_request"
	}
	key := step.Caller + "\x00" + r.IdempotencyKey
	if run, ok := s.runs[key]; ok {
		if !proto.Equal(run.request, r) {
			return "idempotency_conflict"
		}
		return ""
	}
	if d.Status != uplinkv1.DraftStatus_DRAFT_STATUS_EDITING {
		return "state_conflict"
	}
	if code := uplinkRevision(r.ExpectedRevision, d.Revision); code != "" {
		return code
	}
	if r.ExpectedSnapshotHash != d.SnapshotHash {
		return "snapshot_conflict"
	}
	recipients := uplinkRecipients(d)
	if len(recipients) == 0 {
		return "state_conflict"
	}
	a := s.authorizations[r.AuthorizationId]
	if !uplinkActive(a) || a.AgentId != actor.Id || a.MailboxId != d.MailboxId || a.SenderIdentityId != d.SenderIdentityId {
		return "authorization_required"
	}
	if a.Revision != r.ExpectedAuthorizationRevision {
		return "authorization_conflict"
	}
	if !uplinkCovers(a, d, recipients) {
		return "outside_authorization"
	}
	n := int64(len(recipients))
	if !uplinkFits(a.Limits, s.used[a.Id], n) {
		return "quota_exhausted"
	}
	s.reserve(a.Id, n)
	s.queue(step.Caller, d)
	s.submission.AgentAuthorization = &uplinkv1.AgentSendProvenance{
		AuthorizationId: a.Id, AuthorizationRevision: a.Revision, AuthorizedBy: a.AuthorizedBy,
	}
	s.runs[key] = uplinkRun{r, s.submission}
	return ""
}

func TestUplinkDrafts(t *testing.T) {
	ids := map[string]bool{}
	for _, v := range loadUplinkVectors(t).Drafts.Scenarios {
		if ids[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		ids[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			fresh := loadUplinkVectors(t).Drafts // a scenario changes callers and identities
			s := &uplinkDrafts{
				t: t, callers: fresh.Callers, identities: fresh.Identities, draft: readAccess[*uplinkv1.Draft](t, v.Draft),
				hashes: map[string]string{}, storage: map[string]uplinkObject{}, uploads: map[string]uplinkUpload{},
				pinned: map[string]uplinkObject{}, finalized: map[string]int64{}, runs: map[string]uplinkRun{},
				authorizations: map[string]*uplinkv1.AgentSendAuthorization{}, used: map[string]uplinkUsed{"asa_1": v.Used},
			}
			if v.Mailbox != nil {
				s.mailbox = readAccess[*uplinkv1.Mailbox](t, v.Mailbox)
			}
			for _, raw := range v.Authorizations {
				a := readAccess[*uplinkv1.AgentSendAuthorization](t, raw)
				s.authorizations[a.Id] = a
			}
			s.hash(s.draft, s.draft.SnapshotHash)
			for i, step := range v.Steps {
				before := proto.CloneOf(s.draft)
				if code := s.run(step); code != step.Error {
					t.Fatalf("step %d, %s: error %q, want %q", i, step.Op, code, step.Error)
				}
				want := before
				if step.Draft != nil {
					want = readAccess[*uplinkv1.Draft](t, step.Draft)
				}
				uplinkEqual(t, step.Op, s.draft, want)
				if step.Submission != nil {
					uplinkEqual(t, step.Op, s.submission, readAccess[*uplinkv1.Submission](t, step.Submission))
				}
				if sub := s.submission; sub != nil && sub.AgentAuthorization != nil && (sub.ApprovedBy != nil || sub.SubmittedBy.Kind != "agent") {
					t.Errorf("step %d: an agent's submission looks approved", i)
				}
				if len(s.runs) > 1 {
					t.Errorf("step %d: the draft was submitted twice", i)
				}
			}
		})
	}
}

// uplinkAggregate is the state of a submission after the provider was called.
func uplinkAggregate(recipients []*uplinkv1.SubmissionRecipientOutcome) uplinkv1.SubmissionState {
	var delivered, failed, deferred int
	for _, r := range recipients {
		switch r.State {
		case uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_QUEUED:
			return uplinkv1.SubmissionState_SUBMISSION_STATE_DISPATCHING
		case uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DELIVERED,
			uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_COMPLAINED:
			delivered++
		case uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_BOUNCED,
			uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_SUPPRESSED,
			uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_FAILED_PERMANENT:
			failed++
		case uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DEFERRED:
			deferred++
		}
	}
	switch {
	case delivered == len(recipients):
		return uplinkv1.SubmissionState_SUBMISSION_STATE_DELIVERED
	case failed == len(recipients):
		return uplinkv1.SubmissionState_SUBMISSION_STATE_FAILED_PERMANENT
	case failed > 0:
		return uplinkv1.SubmissionState_SUBMISSION_STATE_PARTIALLY_FAILED
	case delivered > 0:
		return uplinkv1.SubmissionState_SUBMISSION_STATE_PARTIALLY_DELIVERED
	case deferred > 0:
		return uplinkv1.SubmissionState_SUBMISSION_STATE_DEFERRED
	}
	return uplinkv1.SubmissionState_SUBMISSION_STATE_ACCEPTED
}

func TestUplinkSubmissions(t *testing.T) {
	for _, v := range loadUplinkVectors(t).Submissions {
		s := readAccess[*uplinkv1.Submission](t, v.Body)
		if got := uplinkAggregate(s.Recipients); got != s.State {
			t.Errorf("%s: %v, want %v", v.ID, got, s.State)
		}
		retry := []string{}
		for _, r := range s.Recipients {
			if r.State == uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_QUEUED ||
				r.State == uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DEFERRED {
				retry = append(retry, r.Address)
			}
		}
		if !slices.Equal(retry, v.Retry) || int(s.RecipientCount) != len(s.Recipients) {
			t.Errorf("%s: retry %v, want %v", v.ID, retry, v.Retry)
		}
	}
}

// uplinkNext is the state of a recipient after an event that names it.
func uplinkNext(now, event uplinkv1.SubmissionRecipientState) uplinkv1.SubmissionRecipientState {
	const (
		queued     = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_QUEUED
		accepted   = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_ACCEPTED
		delivered  = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DELIVERED
		deferred   = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_DEFERRED
		bounced    = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_BOUNCED
		complained = uplinkv1.SubmissionRecipientState_SUBMISSION_RECIPIENT_STATE_COMPLAINED
	)
	switch now {
	case queued, accepted, deferred:
		return event
	case delivered:
		if event == bounced || event == complained {
			return event
		}
	}
	return now
}

func TestUplinkRecipientEvents(t *testing.T) {
	for _, v := range loadUplinkVectors(t).RecipientEvents {
		event := uplinkv1.SubmissionRecipientState(uplinkv1.SubmissionRecipientState_value[v.Event.State])
		if event == 0 || len(v.Before) != len(v.After) {
			t.Fatalf("%s: bad vector", v.ID)
		}
		for i, raw := range v.Before {
			r := readAccess[*uplinkv1.SubmissionRecipientOutcome](t, raw)
			if slices.Contains(v.Event.Addresses, r.Address) {
				r.State = uplinkNext(r.State, event)
			}
			uplinkEqual(t, v.ID, r, readAccess[*uplinkv1.SubmissionRecipientOutcome](t, v.After[i]))
		}
	}
}
