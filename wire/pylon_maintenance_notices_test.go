package wire_test

import (
	"crypto/ed25519"
	"encoding/json"
	"math"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

type maintenanceNoticeVectors struct {
	DomainPrefix string `json:"domain_prefix"`
	PublicKey    []byte `json:"public_key"`
	Signed       []struct {
		ID       string          `json:"id"`
		Body     json.RawMessage `json:"body"`
		Verifies bool            `json:"verifies"`
	} `json:"signed"`
	Messages []struct {
		ID      string          `json:"id"`
		Type    string          `json:"type"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
	} `json:"messages"`
}

func loadMaintenanceNoticeVectors(t *testing.T) maintenanceNoticeVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/pylon_maintenance_notices_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v maintenanceNoticeVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Signed) == 0 || len(v.Messages) == 0 {
		t.Fatal("vectors are missing")
	}
	return v
}

// The signature is over the domain prefix and the exact payload bytes, also
// after the envelope went through JSON.
func TestSignedMaintenanceNotice(t *testing.T) {
	vectors := loadMaintenanceNoticeVectors(t)
	if vectors.DomainPrefix != "workfort-maintenance-notice-v1\n" {
		t.Fatalf("domain prefix is %q", vectors.DomainPrefix)
	}
	if len(vectors.PublicKey) != ed25519.PublicKeySize {
		t.Fatalf("public key has %d bytes", len(vectors.PublicKey))
	}
	for _, v := range vectors.Signed {
		t.Run(v.ID, func(t *testing.T) {
			env := &pylonv1.SignedMaintenanceNotice{}
			readVector(t, "workfort.pylon.v1.SignedMaintenanceNotice", v.Body, nil, env)
			if env.GetKeyId() == "" || len(env.GetPayload()) == 0 {
				t.Fatalf("incomplete envelope: %v", env)
			}
			signed := append([]byte(vectors.DomainPrefix), env.GetPayload()...)
			got := len(env.GetSignature()) == ed25519.SignatureSize &&
				ed25519.Verify(vectors.PublicKey, signed, env.GetSignature())
			if got != v.Verifies {
				t.Errorf("verifies is %v, want %v", got, v.Verifies)
			}
		})
	}
}

func TestMaintenanceNoticeMessages(t *testing.T) {
	kinds := map[pylonv1.MaintenanceNoticeKind]bool{}
	severities := map[pylonv1.MaintenanceNoticeSeverity]bool{}
	var maxRevision uint64
	check := func(t *testing.T, n *pylonv1.MaintenanceNotice) {
		t.Helper()
		if n.GetId() == "" || n.GetIssuer() == "" || n.GetRevision() == 0 || n.GetTitle() == "" || n.GetBody() == "" ||
			n.PublishedAt == nil || n.ExpiresAt == nil {
			t.Errorf("incomplete notice: %v", n)
		}
		kinds[n.GetKind()] = true
		severities[n.GetSeverity()] = true
		maxRevision = max(maxRevision, n.GetRevision())
	}
	for _, v := range loadMaintenanceNoticeVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			name := "workfort.pylon.v1." + v.Type
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(name))
			if err != nil {
				t.Fatal(err)
			}
			msg := mt.New().Interface()
			readVector(t, name, v.Body, v.Written, msg)
			switch m := msg.(type) {
			case *pylonv1.PutMaintenanceNoticeResponse:
				if m.GetRevoked() != (m.Notice == nil) {
					t.Errorf("revoked is %v, but notice is %v", m.GetRevoked(), m.Notice)
				}
				if n := m.Notice; n != nil {
					check(t, n)
					if n.GetId() != m.GetId() || n.GetIssuer() != m.GetIssuer() || n.GetRevision() != m.GetRevision() {
						t.Errorf("notice doesn't match the answer: %v", m)
					}
				}
			case *pylonv1.ListMaintenanceNoticesResponse:
				for _, n := range m.GetNotices() {
					check(t, n)
				}
			case *pylonv1.DismissMaintenanceNoticeRequest:
				if m.GetIssuer() == "" || m.GetRevision() == 0 {
					t.Errorf("incomplete request: %v", m)
				}
			case *pylonv1.ServiceList:
				for _, n := range m.GetMaintenanceNotices() {
					check(t, n)
				}
			default:
				t.Errorf("unexpected type %s", name)
			}
		})
	}
	if len(kinds) != 3 || kinds[0] || len(severities) != 3 || severities[0] {
		t.Errorf("covers kinds %v and severities %v, want all but UNSPECIFIED", kinds, severities)
	}
	if maxRevision != math.MaxUint64 {
		t.Errorf("largest revision is %d, want the largest uint64", maxRevision)
	}
}

// A notice is passive text: it has no field for a link or an action. A
// dismissal has no field for who dismisses, and only the signed-in service list
// has notices.
func TestMaintenanceNoticeFields(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		want []string
	}{
		{&pylonv1.MaintenanceNotice{}, []string{"id", "issuer", "revision", "kind", "severity", "title", "body", "starts_at", "ends_at", "published_at", "expires_at"}},
		{&pylonv1.SignedMaintenanceNotice{}, []string{"key_id", "payload", "signature"}},
		{&pylonv1.PutMaintenanceNoticeResponse{}, []string{"id", "issuer", "revision", "revoked", "notice"}},
		{&pylonv1.ListMaintenanceNoticesResponse{}, []string{"notices"}},
		{&pylonv1.DismissMaintenanceNoticeRequest{}, []string{"issuer", "revision"}},
		{&pylonv1.DiscoveryResponse{}, []string{"fort", "oidc"}},
	} {
		desc := c.msg.ProtoReflect().Descriptor()
		var got []string
		for i := range desc.Fields().Len() {
			f := desc.Fields().Get(i)
			if int(f.Number()) != i+1 {
				t.Errorf("%s has number %d, want %d", f.FullName(), f.Number(), i+1)
			}
			got = append(got, string(f.Name()))
		}
		if !slices.Equal(got, c.want) {
			t.Errorf("fields of %s are %v, want %v", desc.Name(), got, c.want)
		}
	}
	f := (&pylonv1.ServiceList{}).ProtoReflect().Descriptor().Fields().ByName("maintenance_notices")
	if f == nil || f.Number() != 8 || !f.IsList() {
		t.Error("ServiceList.maintenance_notices is not the repeated field 8")
	}
}
