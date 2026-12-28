package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/descriptorpb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	starportv1 "github.com/Work-Fort/Proto/gen/go/workfort/starport/v1"
	"github.com/Work-Fort/Proto/wire"
)

func upstreamTLSVectors(t *testing.T) map[string]proto.Message {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/starport_app.json")
	if err != nil {
		t.Fatal(err)
	}
	var doc struct {
		UpstreamTLS []struct {
			ID   string          `json:"id"`
			Type string          `json:"type"`
			Body json.RawMessage `json:"body"`
		} `json:"upstream_tls"`
	}
	if err := json.Unmarshal(raw, &doc); err != nil {
		t.Fatal(err)
	}
	all := map[string]proto.Message{}
	for _, v := range doc.UpstreamTLS {
		m := decodeStrict(t, v.Type, v.Body)
		checkBinary(t, m)
		all[v.ID] = m
	}
	return all
}

// TestUpstreamTLSVectors checks that only ISSUED comes with a certificate, and
// that a recovery is the first request without its token.
func TestUpstreamTLSVectors(t *testing.T) {
	vectors := upstreamTLSVectors(t)
	answers := 0
	for id, m := range vectors {
		r, ok := m.(interface {
			GetStatus() starportv1.UpstreamTLSEnrollmentStatus
			GetCertificate() *starportv1.IssuedUpstreamCertificate
		})
		if !ok {
			continue
		}
		answers++
		if issued := r.GetStatus() == starportv1.UpstreamTLSEnrollmentStatus_UPSTREAM_TLS_ENROLLMENT_STATUS_ISSUED; issued != (r.GetCertificate() != nil) {
			t.Errorf("%s: %s, certificate %v", id, r.GetStatus(), r.GetCertificate())
		}
	}
	if answers == 0 {
		t.Fatal("no answers")
	}
	first := proto.Clone(vectors["sign"]).(*starportv1.SignUpstreamTLSEnrollmentCSRRequest)
	if first.EnrollmentToken == "" {
		t.Error("the first signing has no token")
	}
	first.EnrollmentToken = ""
	if !proto.Equal(first, vectors["sign-recovery"]) {
		t.Error("sign-recovery isn't the first request without its token")
	}
	signed := vectors["signed"].(*starportv1.SignUpstreamTLSEnrollmentCSRResponse).Certificate
	if got := vectors["renew"].(*starportv1.RenewUpstreamTLSCertificateRequest).CurrentCertSerial; got != signed.CertSerial {
		t.Errorf("renew replaces %s, signed %s", got, signed.CertSerial)
	}
}

// TestUpstreamTLSFields pins the field numbers, and checks that the token of the
// signing is the only secret and no message can name an address to call.
func TestUpstreamTLSFields(t *testing.T) {
	want := map[protoreflect.Name][]protoreflect.Name{
		"IssuedUpstreamCertificate":            {"certificate_pem", "ca_pem", "cert_serial", "cert_sha256", "not_before", "not_after", "issuer_operation_id", "dns_server_name"},
		"SignUpstreamTLSEnrollmentCSRRequest":  {"enrollment_token", "enrollment_id", "node_id", "principal_id", "drive_id", "csr_pem", "csr_fingerprint"},
		"SignUpstreamTLSEnrollmentCSRResponse": {"enrollment_id", "status", "certificate"},
		"RenewUpstreamTLSCertificateRequest":   {"enrollment_id", "node_id", "principal_id", "drive_id", "csr_pem", "csr_fingerprint", "current_cert_serial"},
		"RenewUpstreamTLSCertificateResponse":  {"enrollment_id", "status", "certificate"},
	}
	messages := starportv1.File_workfort_starport_v1_upstream_tls_proto.Messages()
	if messages.Len() != len(want) {
		t.Errorf("%d messages, want %d", messages.Len(), len(want))
	}
	for i := range messages.Len() {
		m := messages.Get(i)
		var got []protoreflect.Name
		for n := range m.Fields().Len() {
			f := m.Fields().ByNumber(protoreflect.FieldNumber(n + 1))
			if f == nil {
				t.Fatalf("%s has no field %d", m.Name(), n+1)
			}
			got = append(got, f.Name())
			opts, _ := f.Options().(*descriptorpb.FieldOptions)
			if opts.GetDebugRedact() != (f.Name() == "enrollment_token") {
				t.Errorf("%s: debug_redact is %v", f.FullName(), opts.GetDebugRedact())
			}
		}
		if !slices.Equal(got, want[m.Name()]) {
			t.Errorf("%s has %v, want %v", m.Name(), got, want[m.Name()])
		}
	}
}

// TestIssuerProfileFields pins the fields that pick an issuer. An older node has
// none of them, and a caller must read that as "no profile".
func TestIssuerProfileFields(t *testing.T) {
	for _, c := range []struct {
		msg  proto.Message
		name protoreflect.Name
		num  protoreflect.FieldNumber
	}{
		{&nexusv1.EnrollDriveCredentialRequest{}, "issuer_profile", 10},
		{&nexusv1.DriveCredential{}, "issuer_profile", 11},
		{&nexusv1.CsrIssuerCapability{}, "issuer_profiles", 4},
	} {
		d := c.msg.ProtoReflect().Descriptor()
		if f := d.Fields().ByName(c.name); f == nil || f.Number() != c.num {
			t.Errorf("%s.%s is not field %d", d.Name(), c.name, c.num)
		}
	}
	old := &nexusv1.CsrIssuerCapability{}
	if err := wire.Unmarshal([]byte(`{"available":true,"node_id":"node_1"}`), old); err != nil {
		t.Fatal(err)
	}
	if !old.Available || len(old.IssuerProfiles) != 0 {
		t.Errorf("an older node reads as %v", old)
	}
}
