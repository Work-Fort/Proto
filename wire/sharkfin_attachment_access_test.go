package wire_test

import (
	"encoding/hex"
	"encoding/json"
	"os"
	"slices"
	"strings"
	"testing"
	"unicode"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

type accessRule struct {
	Allow []string `json:"allow"`
	Deny  []string `json:"deny"`
}

type accessPair struct {
	Issuer  string `json:"issuer"`
	Subject string `json:"subject"`
}

type accessIdentity struct {
	ID          string       `json:"id"`
	Username    string       `json:"username"`
	SignIns     []accessPair `json:"sign_ins"`
	Deactivated bool         `json:"deactivated"`
}

type accessChannel struct {
	ID      string     `json:"id"`
	Kind    string     `json:"kind"`
	Members []string   `json:"members"`
	Read    accessRule `json:"read"`
}

type accessAttachment struct {
	ID       string `json:"id"`
	Status   string `json:"status"`
	Uploader string `json:"uploader"`
	Channel  string `json:"channel"`
}

type accessFort struct {
	Issuers []struct {
		Issuer string `json:"issuer"`
		Prefix string `json:"prefix"`
	} `json:"issuers"`
	Identities   []accessIdentity    `json:"identities"`
	PolicyGroups map[string][]string `json:"policy_groups"`
	Teams        map[string][]string `json:"teams"`
	History      accessRule          `json:"history"`
	Channels     []accessChannel     `json:"channels"`
	Attachments  []accessAttachment  `json:"attachments"`
}

type byteAccessVectors struct {
	Requests []struct {
		ID        string     `json:"id"`
		Body      accessPair `json:"body"`
		BinaryHex string     `json:"binary_hex"`
	} `json:"requests"`
	Responses []struct {
		Allowed   bool            `json:"allowed"`
		Body      json.RawMessage `json:"body"`
		BinaryHex string          `json:"binary_hex"`
	} `json:"responses"`
	InvalidRequests []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid_requests"`
	Callers []struct {
		ID               string   `json:"id"`
		Type             *string  `json:"type"`
		Grants           []string `json:"grants"`
		AdditionalIssuer bool     `json:"additional_issuer"`
		Status           int      `json:"status"`
	} `json:"callers"`
	Fort   accessFort `json:"fort"`
	Checks []struct {
		ID           string `json:"id"`
		Issuer       string `json:"issuer"`
		Subject      string `json:"subject"`
		AttachmentID string `json:"attachment_id"`
		Directory    string `json:"directory"`
		Allowed      bool   `json:"allowed"`
	} `json:"checks"`
	CallerReads []struct {
		ID      string `json:"id"`
		Status  *int   `json:"status"`
		Body    string `json:"body"`
		Allowed bool   `json:"allowed"`
	} `json:"caller_reads"`
}

func loadByteAccessVectors(t *testing.T) byteAccessVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sharkfin_attachment_check_access.json")
	if err != nil {
		t.Fatal(err)
	}
	var v byteAccessVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"requests": len(v.Requests), "responses": len(v.Responses), "invalid_requests": len(v.InvalidRequests),
		"callers": len(v.Callers), "checks": len(v.Checks), "caller_reads": len(v.CallerReads),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func checkAccessBinary(t *testing.T, m, back proto.Message, want string) {
	t.Helper()
	bin, err := proto.MarshalOptions{Deterministic: true}.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	if got := hex.EncodeToString(bin); got != want {
		t.Errorf("binary %s, want %s", got, want)
	}
	if err := proto.Unmarshal(bin, back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, back) {
		t.Errorf("read back as %v, want %v", back, m)
	}
}

func TestCheckAttachmentAccessBodies(t *testing.T) {
	v := loadByteAccessVectors(t)
	for _, c := range v.Requests {
		t.Run(c.ID, func(t *testing.T) {
			raw, err := json.Marshal(c.Body)
			if err != nil {
				t.Fatal(err)
			}
			req, err := readAccessRequest(raw)
			if err != nil {
				t.Fatal(err)
			}
			if req.GetIssuer() != c.Body.Issuer || req.GetSubject() != c.Body.Subject {
				t.Errorf("got %v, want %+v", req, c.Body)
			}
			checkAccessBinary(t, req, &sharkfinv1.CheckAttachmentAccessRequest{}, c.BinaryHex)
		})
	}
	for _, c := range v.Responses {
		res := decodeStrict(t, "workfort.sharkfin.v1.CheckAttachmentAccessResponse", c.Body).(*sharkfinv1.CheckAttachmentAccessResponse)
		if res.GetAllowed() != c.Allowed {
			t.Errorf("%s: allowed %v", c.Body, res.GetAllowed())
		}
		checkAccessBinary(t, res, &sharkfinv1.CheckAttachmentAccessResponse{}, c.BinaryHex)
	}
	for _, c := range v.InvalidRequests {
		t.Run("invalid "+c.ID, func(t *testing.T) {
			if req, err := readAccessRequest(c.Body); err == nil {
				t.Errorf("accepted as %v", req)
			}
		})
	}
	// The answer must not grow a reason, channel, filename or URL.
	fields := (&sharkfinv1.CheckAttachmentAccessResponse{}).ProtoReflect().Descriptor().Fields()
	if fields.Len() != 1 || fields.Get(0).Name() != "allowed" {
		t.Error("the answer has more than `allowed`")
	}
}

type accessError string

func (e accessError) Error() string { return string(e) }

func readAccessRequest(raw []byte) (*sharkfinv1.CheckAttachmentAccessRequest, error) {
	req := &sharkfinv1.CheckAttachmentAccessRequest{}
	if err := protojson.Unmarshal(raw, req); err != nil { // refuses unknown fields
		return nil, err
	}
	for _, s := range []string{req.GetIssuer(), req.GetSubject()} {
		if s == "" || strings.ContainsFunc(s, unicode.IsControl) || strings.ContainsRune(s, utf8.RuneError) {
			return nil, accessError("empty, or control or invalid characters")
		}
	}
	return req, nil
}

func TestCheckAttachmentAccessCallers(t *testing.T) {
	for _, c := range loadByteAccessVectors(t).Callers {
		want := 200
		switch {
		case c.Type == nil:
			want = 401
		case !slices.Contains(c.Grants, "sharkfin:attachments:check_access"), *c.Type != "service", c.AdditionalIssuer:
			want = 403
		}
		if c.Status != want {
			t.Errorf("%s: status %d, want %d", c.ID, c.Status, want)
		}
	}
}

func TestCheckAttachmentAccessDecisions(t *testing.T) {
	v := loadByteAccessVectors(t)
	for _, c := range v.Checks {
		t.Run(c.ID, func(t *testing.T) {
			got := v.Fort.mayReadBytes(accessPair{c.Issuer, c.Subject}, c.AttachmentID, c.Directory == "current")
			if got != c.Allowed {
				t.Errorf("allowed %v, want %v", got, c.Allowed)
			}
		})
	}
}

// identify returns the active identity that only this pair can sign in as.
func (f *accessFort) identify(who accessPair) *accessIdentity {
	i := slices.IndexFunc(f.Issuers, func(i struct {
		Issuer string `json:"issuer"`
		Prefix string `json:"prefix"`
	}) bool {
		return i.Issuer == who.Issuer
	})
	if i < 0 {
		return nil
	}
	if i == 0 {
		for _, other := range f.Issuers[1:] {
			if strings.HasPrefix(who.Subject, other.Prefix) {
				return nil
			}
		}
	}
	id := f.Issuers[i].Prefix + who.Subject
	n := slices.IndexFunc(f.Identities, func(x accessIdentity) bool { return x.ID == id })
	if n < 0 {
		return nil
	}
	found := &f.Identities[n]
	if found.Deactivated || len(found.SignIns) != 1 || found.SignIns[0] != who {
		return nil
	}
	return found
}

// matches says whether a principal covers the person, and whether that is known.
func (f *accessFort) matches(principal string, who *accessIdentity, directory bool) (yes, known bool) {
	kind, name, _ := strings.Cut(principal, ":")
	switch kind {
	case "*":
		return true, true
	case "user":
		return name == who.Username, true
	case "team":
		return directory && slices.Contains(f.Teams[name], who.ID), directory
	case "group":
		// The person's token could add the group, so not being listed proves nothing.
		listed := slices.Contains(f.PolicyGroups[name], who.Username)
		return listed, listed
	}
	return false, false
}

func (f *accessFort) passes(r accessRule, who *accessIdentity, directory bool) bool {
	for _, p := range r.Deny {
		if yes, known := f.matches(p, who, directory); yes || !known {
			return false
		}
	}
	return slices.ContainsFunc(r.Allow, func(p string) bool {
		yes, known := f.matches(p, who, directory)
		return yes && known
	})
}

func (f *accessFort) mayReadBytes(pair accessPair, attachment string, directory bool) bool {
	who := f.identify(pair)
	if who == nil || !f.passes(f.History, who, directory) {
		return false
	}
	i := slices.IndexFunc(f.Attachments, func(a accessAttachment) bool { return a.ID == attachment })
	if i < 0 {
		return false
	}
	switch a := f.Attachments[i]; a.Status {
	case "pending":
		return a.Uploader == who.ID
	case "attached":
		n := slices.IndexFunc(f.Channels, func(c accessChannel) bool { return c.ID == a.Channel })
		if n < 0 {
			return false
		}
		ch := f.Channels[n]
		return f.passes(ch.Read, who, directory) && (ch.Kind == "public" || slices.Contains(ch.Members, who.ID))
	}
	return false
}

func TestCheckAttachmentAccessCallerReads(t *testing.T) {
	for _, c := range loadByteAccessVectors(t).CallerReads {
		res := &sharkfinv1.CheckAttachmentAccessResponse{}
		got := c.Status != nil && *c.Status == 200 && wire.Unmarshal([]byte(c.Body), res) == nil && res.GetAllowed()
		if got != c.Allowed {
			t.Errorf("%s: allowed %v, want %v", c.ID, got, c.Allowed)
		}
	}
}
