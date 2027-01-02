package wire_test

import (
	"bytes"
	"crypto/ed25519"
	"encoding/json"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

type maintenanceNoticeVectors struct {
	DomainPrefix string `json:"domain_prefix"`
	PublicKey    []byte `json:"public_key"`
	Signed       []struct {
		ID       string          `json:"id"`
		Body     json.RawMessage `json:"body"`
		Verifies bool            `json:"verifies"`
		Payload  json.RawMessage `json:"payload"`
		Unknown  string          `json:"unknown_field"`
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
// after the envelope went through JSON. A payload is decoded only after that, and
// strictly: a valid signature doesn't excuse an unknown field.
func TestSignedMaintenanceNotice(t *testing.T) {
	vectors := loadMaintenanceNoticeVectors(t)
	if vectors.DomainPrefix != "workfort-maintenance-notice-v1\n" {
		t.Fatalf("domain prefix is %q", vectors.DomainPrefix)
	}
	if len(vectors.PublicKey) != ed25519.PublicKeySize {
		t.Fatalf("public key has %d bytes", len(vectors.PublicKey))
	}
	strict := protojson.UnmarshalOptions{DiscardUnknown: false}
	actions := map[pylonv1.MaintenanceNoticeAction]bool{}
	var unknown int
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
				t.Fatalf("verifies is %v, want %v", got, v.Verifies)
			}
			if !got {
				return
			}

			payload := &pylonv1.MaintenanceNoticePayload{}
			err := strict.Unmarshal(env.GetPayload(), payload)
			if v.Unknown != "" {
				unknown++
				if err == nil || !strings.Contains(err.Error(), strconv.Quote(v.Unknown)) {
					t.Errorf("strict decoding gives %v, want an error about %q", err, v.Unknown)
				}
				// Only the unknown field is wrong, and wire.Unmarshal hides it.
				if err := wire.Unmarshal(env.GetPayload(), &pylonv1.MaintenanceNoticePayload{}); err != nil {
					t.Errorf("wire.Unmarshal: %v", err)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			want := &pylonv1.MaintenanceNoticePayload{}
			readVector(t, "workfort.pylon.v1.MaintenanceNoticePayload", v.Payload, nil, want)
			if !proto.Equal(payload, want) {
				t.Errorf("payload is %v, want %v", payload, want)
			}
			// What a signer writes with wire.Marshal is these bytes.
			if raw, err := wire.Marshal(want); err != nil || !bytes.Equal(raw, env.GetPayload()) {
				t.Errorf("wire.Marshal gives %s (%v), want %s", raw, err, env.GetPayload())
			}
			if payload.GetVersion() != 1 || payload.GetKeyId() != env.GetKeyId() || payload.GetIssuer() == "" ||
				payload.GetFortId() == "" || payload.GetNoticeId() == "" || payload.GetRevision() == 0 ||
				payload.PublishedAt == nil || payload.ExpiresAt == nil {
				t.Errorf("incomplete payload: %v", payload)
			}
			publish := payload.GetAction() == pylonv1.MaintenanceNoticeAction_MAINTENANCE_NOTICE_ACTION_PUBLISH
			if (payload.GetKind() != 0) != publish || (payload.GetSeverity() != 0) != publish ||
				(payload.GetTitle() != "") != publish || (payload.GetBody() != "") != publish {
				t.Errorf("content doesn't fit the action: %v", payload)
			}
			actions[payload.GetAction()] = true
		})
	}
	if len(actions) != 2 || actions[0] || unknown == 0 {
		t.Errorf("covers actions %v and %d unknown fields, want publish, revoke and at least one", actions, unknown)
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

// A notice is passive text: it has no field for a link or an action. The action
// of a payload only says whether it publishes or revokes. A
// dismissal has no field for who dismisses, and only the signed-in service list
// has notices.
func TestMaintenanceNoticeFields(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		want []string
	}{
		{&pylonv1.MaintenanceNotice{}, []string{"id", "issuer", "revision", "kind", "severity", "title", "body", "starts_at", "ends_at", "published_at", "expires_at"}},
		{&pylonv1.MaintenanceNoticePayload{}, []string{"version", "key_id", "issuer", "fort_id", "notice_id", "revision", "action", "kind", "severity", "title", "body", "starts_at", "ends_at", "published_at", "expires_at"}},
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
