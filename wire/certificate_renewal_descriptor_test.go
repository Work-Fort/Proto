package wire_test

import (
	"crypto/x509"
	"encoding/base64"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// Example CA certificates, in base64 DER. Root signed both offline CAs; the first
// one signed the online CA and the second one the agent CA.
const (
	renewalRootCert   = "MIIBpDCCASugAwIBAgIBATAKBggqhkjOPQQDAzAaMRgwFgYDVQQDEw9FeGFtcGxlIFJvb3QgQ0EwHhcNMjYxMjAxMDAwMDAwWhcNMzYxMTI4MDAwMDAwWjAaMRgwFgYDVQQDEw9FeGFtcGxlIFJvb3QgQ0EwdjAQBgcqhkjOPQIBBgUrgQQAIgNiAATWH44qURAFkiY8fTTJ+8dFWDBXrTqTbIQJrMo+lwmTL7rgwt0b+lyodCtqR1y0l+u+GzL69kD48hAPJgE6NY9KkxgmbrTdB6mjg0Kk3SOPZIgbZP4pFFI+Uw3iovEoajmjRTBDMA4GA1UdDwEB/wQEAwICBDASBgNVHRMBAf8ECDAGAQH/AgECMB0GA1UdDgQWBBSe1ee3jGDrdzmb1hTVx2pzglS9MzAKBggqhkjOPQQDAwNnADBkAjBNTcHlgDGYxNdBDFlmFUk8DzWxEAJEpUW5ENUZMyxj6RmNvzHt6ZTYCtj1YFnIj8UCMESz9asinC+rBB04OFUCso3Vthw4FG81YRp1CdGO1wwZk7XvEimtVAe4YMVDeqB/RQ=="
	renewalKey1Cert   = "MIIB7DCCAXOgAwIBAgIBAjAKBggqhkjOPQQDAzAaMRgwFgYDVQQDEw9FeGFtcGxlIFJvb3QgQ0EwHhcNMjYxMjAxMDAwMDAwWhcNMzExMTMwMDAwMDAwWjAfMR0wGwYDVQQDExRFeGFtcGxlIE9mZmxpbmUgQ0EgMTB2MBAGByqGSM49AgEGBSuBBAAiA2IABEvWLvbndwPykBOmqQ2sj7vj78KUiAUztzQUM07oveB7UHVpAaF3wUEhG5mOFDYWkxIumJ6S0P0itzNp2hNZZX4866/XrkFtMp3NQIyc3zwXx/HGwolw6QcnedxxcOHkz6OBhzCBhDAOBgNVHQ8BAf8EBAMCAgQwEgYDVR0TAQH/BAgwBgEB/wIBATAdBgNVHQ4EFgQUGct462uPvoF4aWnaq0bAI+aOdDAwHwYDVR0jBBgwFoAUntXnt4xg63c5m9YU1cdqc4JUvTMwHgYDVR0eAQH/BBQwEqAQMA6CDGZvcnQuZXhhbXBsZTAKBggqhkjOPQQDAwNnADBkAjAIU14+svTriovlGtJEghDRyaZ/z7OUFTie4si4XmvESieY0aF/6xcqhIuW4Iv0nZYCMEugJMUPJV3kjf92q4O+ynFqAazNk7HxbE/z8z2GGsW8ZuSlK5Nf1Hi6c2cafyu2fw=="
	renewalKey2Cert   = "MIIB7TCCAXOgAwIBAgIBAzAKBggqhkjOPQQDAzAaMRgwFgYDVQQDEw9FeGFtcGxlIFJvb3QgQ0EwHhcNMjYxMjAxMDAwMDAwWhcNMzExMTMwMDAwMDAwWjAfMR0wGwYDVQQDExRFeGFtcGxlIE9mZmxpbmUgQ0EgMjB2MBAGByqGSM49AgEGBSuBBAAiA2IABHojp/+mdkyHIMELpozupo3pl+MGRVQg7ZF07PwT0E6DricDWoueVrxEtILdBqNDwDqTH6OPkxruEXW7GnjxoqaO9bp0ozaDMZQ0Pb2yZQcWk3LXCa8pEIYhaLNueDohEKOBhzCBhDAOBgNVHQ8BAf8EBAMCAgQwEgYDVR0TAQH/BAgwBgEB/wIBATAdBgNVHQ4EFgQUpSlh5K8KJA5GAqDEigNn5INiC9gwHwYDVR0jBBgwFoAUntXnt4xg63c5m9YU1cdqc4JUvTMwHgYDVR0eAQH/BBQwEqAQMA6CDGZvcnQuZXhhbXBsZTAKBggqhkjOPQQDAwNoADBlAjByu1WcOR5fPtvQP1NJ6pIfSExjlbl+JFfhfnjVwW2pZXe+PkXLbD67VGBohrVBZxsCMQDekhVvV0lUrzNNfH3FzNNLFPlaT1wxfNxQp5fjem1G1tR88ZlJNatEkSD0XX4Prw8="
	renewalOnlineCert = "MIIB7jCCAXWgAwIBAgIBBDAKBggqhkjOPQQDAzAfMR0wGwYDVQQDExRFeGFtcGxlIE9mZmxpbmUgQ0EgMTAeFw0yNjEyMDEwMDAwMDBaFw0yNzAzMDEwMDAwMDBaMBwxGjAYBgNVBAMTEUV4YW1wbGUgT25saW5lIENBMHYwEAYHKoZIzj0CAQYFK4EEACIDYgAE5XlCjmNctSNP9+OUZHeeA9+bMJrPZurTdw4o/gPaS1MfAUdNq0Cbs8l60Rc6ljU+bGc0jOfO9m9BBHFl7AbLII6tBoli1X1nIbjUI1mr55mPOaZZAVpwKr0X96HnVgaUo4GHMIGEMA4GA1UdDwEB/wQEAwICBDASBgNVHRMBAf8ECDAGAQH/AgEAMB0GA1UdDgQWBBSAlkIL3LIw5peeKBp6bNizJ37tCTAfBgNVHSMEGDAWgBQZy3jra4++gXhpadqrRsAj5o50MDAeBgNVHR4BAf8EFDASoBAwDoIMZm9ydC5leGFtcGxlMAoGCCqGSM49BAMDA2cAMGQCMDwKivWCnztUjLqI2O2iDXhknF3SO89c8ffeDjYr+9TZvmWZooc/0JkUfOH1kopW/AIwW/9tpPFmi+t37P+djyC2Q5QCbd4MqxP1Yn4esAN2ZKB0xCvte6ep5M7jB1fZRJ7G"
	renewalAgentCert  = "MIIB7jCCAXSgAwIBAgIBBTAKBggqhkjOPQQDAzAfMR0wGwYDVQQDExRFeGFtcGxlIE9mZmxpbmUgQ0EgMjAeFw0yNjEyMDEwMDAwMDBaFw0yNjEyMzEwMDAwMDBaMBsxGTAXBgNVBAMTEEV4YW1wbGUgQWdlbnQgQ0EwdjAQBgcqhkjOPQIBBgUrgQQAIgNiAAQh1BSl0J66ol/71eL5ZYKqpciHi9lw6N2oBk6Zw0sMcK1xI2lI4EmMZc1QbZ2TQwsgDg85CWAm6NSgbkHibE+WExZ5GL0F/ME+AFn3DNNbRmWp6FEzoG7xGIx8alUIRoSjgYcwgYQwDgYDVR0PAQH/BAQDAgIEMBIGA1UdEwEB/wQIMAYBAf8CAQAwHQYDVR0OBBYEFEG8lv5/WsQkd+j/oeB8VLZjD7VFMB8GA1UdIwQYMBaAFKUpYeSvCiQORgKgxIoDZ+SDYgvYMB4GA1UdHgEB/wQUMBKgEDAOggxmb3J0LmV4YW1wbGUwCgYIKoZIzj0EAwMDaAAwZQIxALa9IS7s1w4m9g3LECQ9YoVXEHYgdQreaez90pX3vPmlH40G93+FW3anlRxP827HCAIwOZ5pk15q064gnXMa8jfhO0lqdkc92uAxe9e00Ih69d4Gna4XwDUHlkM5nIq/b2ZD"
)

func renewalCertDER(b64 string) []byte {
	der, err := base64.StdEncoding.DecodeString(b64)
	if err != nil {
		panic(err)
	}
	return der
}

func certificateRenewalDescriptor() *commonv1.CertificateRenewalDescriptor {
	return &commonv1.CertificateRenewalDescriptor{
		Fort:           "example-fort",
		Api:            "https://renewals.fort.example:8443",
		Issuer:         "example-issuer",
		IdentityIssuer: "https://id.fort.example",
		ClientId:       "renewal-desktop",
		RedirectUri:    "http://127.0.0.1/callback",
		Audience:       "certificate-renewals",
		Scopes:         []string{"renewals:prepare", "renewals:complete"},
		SigningKeys: []*commonv1.CertificateRenewalSigningKey{
			{KeyId: "offline-1", Label: "YubiKey 1", Serial: 12345678, Slot: "83", IssuerCertDer: renewalCertDER(renewalKey1Cert)},
			// Above the int32 range: the serial number is unsigned.
			{KeyId: "offline-2", Label: "YubiKey 2", Serial: 4000000000, Slot: "83", IssuerCertDer: renewalCertDER(renewalKey2Cert)},
		},
		Profiles: []*commonv1.CertificateRenewalProfileDescriptor{
			{Name: "online", CurrentCertDer: renewalCertDER(renewalOnlineCert), MaxValiditySecs: proto.Int64(2592000)},
			{Name: "agent", CurrentCertDer: renewalCertDER(renewalAgentCert)},
		},
	}
}

func certificateRenewalDescriptorSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"pylon/v1/service_list_certificate_renewal.json": &pylonv1.ServiceList{
			Services:           []*pylonv1.ServiceEntry{{Name: "flow", Label: "Flow", Route: "/flow", BaseUrl: "https://flow.fort.example", Ui: true, Connected: true}},
			CertificateRenewal: certificateRenewalDescriptor()},
	}
}

// The same cases as ts/src/certificate_renewal_descriptor.test.ts.
func TestCertificateRenewalServiceListRoundTrip(t *testing.T) {
	const (
		key1    = `{"key_id":"offline-1","label":"YubiKey 1","serial":12345678,"slot":"83","issuer_cert_der":"` + renewalKey1Cert + `"}`
		key2    = `{"key_id":"offline-2","label":"YubiKey 2","serial":4000000000,"slot":"83","issuer_cert_der":"` + renewalKey2Cert + `"}`
		online  = `{"name":"online","current_cert_der":"` + renewalOnlineCert + `","max_validity_secs":"2592000"}`
		agent   = `{"name":"agent","current_cert_der":"` + renewalAgentCert + `"}`
		renewal = `{"fort":"example-fort","api":"https://renewals.fort.example:8443","issuer":"example-issuer",` +
			`"identity_issuer":"https://id.fort.example","client_id":"renewal-desktop","redirect_uri":"http://127.0.0.1/callback",` +
			`"audience":"certificate-renewals","scopes":["renewals:prepare","renewals:complete"],` +
			`"signing_keys":[` + key1 + `,` + key2 + `],"profiles":[` + online + `,` + agent + `]}`
	)
	for _, c := range []struct {
		name string
		msg  proto.Message
		want string
	}{
		{"descriptor", certificateRenewalDescriptor(), renewal},
		{"service list with a descriptor", &pylonv1.ServiceList{CertificateRenewal: certificateRenewalDescriptor()}, `{"certificate_renewal":` + renewal + `}`},
		{"service list without one", &pylonv1.ServiceList{Services: []*pylonv1.ServiceEntry{{Name: "flow"}}}, `{"services":[{"name":"flow"}]}`},
		// Omitted isn't 0: only an omitted limit leaves it to the current certificate.
		{"limit of 0", &commonv1.CertificateRenewalProfileDescriptor{Name: "online", MaxValiditySecs: proto.Int64(0)}, `{"name":"online","max_validity_secs":"0"}`},
		{"no limit", &commonv1.CertificateRenewalProfileDescriptor{Name: "online"}, `{"name":"online"}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			raw, err := wire.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			if string(raw) != c.want {
				t.Errorf("got %s\nwant %s", raw, c.want)
			}
			got := c.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal([]byte(c.want), got); err != nil || !proto.Equal(got, c.msg) {
				t.Errorf("err %v, got %v, want %v", err, got, c.msg)
			}
			checkBinary(t, c.msg)
		})
	}
}

// The DER survives the wire, and the example is one that clients accept: every
// certificate verifies up to a root that isn't in the descriptor.
func TestCertificateRenewalDescriptorCertificates(t *testing.T) {
	raw, err := wire.Marshal(certificateRenewalDescriptor())
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(raw), renewalRootCert) {
		t.Error("the descriptor has the root")
	}
	d := &commonv1.CertificateRenewalDescriptor{}
	if err := wire.Unmarshal(raw, d); err != nil {
		t.Fatal(err)
	}
	parse := func(der []byte) *x509.Certificate {
		t.Helper()
		c, err := x509.ParseCertificate(der)
		if err != nil {
			t.Fatal(err)
		}
		return c
	}
	root := parse(renewalCertDER(renewalRootCert))
	var signers []*x509.Certificate
	for _, k := range d.GetSigningKeys() {
		c := parse(k.GetIssuerCertDer())
		if err := c.CheckSignatureFrom(root); err != nil {
			t.Errorf("%s: %v", k.GetKeyId(), err)
		}
		signers = append(signers, c)
	}
	// Each profile has a signer of its own.
	for i, p := range d.GetProfiles() {
		c := parse(p.GetCurrentCertDer())
		for j, s := range signers {
			if err := c.CheckSignatureFrom(s); (err == nil) != (i == j) {
				t.Errorf("%s signed by key %d: %v", p.GetName(), j+1, err)
			}
		}
	}
}

// Only ServiceList has the descriptor: a service can't assert one, and the
// unauthenticated discovery has none.
func TestCertificateRenewalDescriptorSource(t *testing.T) {
	if f := (&pylonv1.ServiceList{}).ProtoReflect().Descriptor().Fields().ByName("certificate_renewal"); f == nil || f.Number() != 6 {
		t.Error("ServiceList.certificate_renewal is not field 6")
	}
	for _, m := range []proto.Message{&commonv1.ServiceManifest{}, &pylonv1.ServiceEntry{}, &pylonv1.DiscoveryResponse{}, &pylonv1.OidcDiscovery{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			if strings.Contains(string(fields.Get(i).Name()), "renewal") {
				t.Errorf("%s has a renewal field", fields.Get(i).FullName())
			}
		}
	}
}
