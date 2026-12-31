package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
	"github.com/Work-Fort/Proto/wire"
)

// The same cases as ts/src/service_list_oidc.test.ts.
func TestServiceListOIDCRoundTrip(t *testing.T) {
	const (
		audience = "example-fort"
		jwksURL  = "https://fort.example.com/.well-known/jwks.json"
	)
	for _, c := range []struct {
		name string
		msg  *pylonv1.ServiceList
		want string
	}{
		{"audience and key set", &pylonv1.ServiceList{OidcAudience: audience, OidcJwksUrl: jwksURL},
			`{"oidc_audience":"example-fort","oidc_jwks_url":"https://fort.example.com/.well-known/jwks.json"}`},
		{"http key set", &pylonv1.ServiceList{OidcAudience: audience, OidcJwksUrl: "http://localhost:8080/.well-known/jwks.json"},
			`{"oidc_audience":"example-fort","oidc_jwks_url":"http://localhost:8080/.well-known/jwks.json"}`},
		{"key set not resolved", &pylonv1.ServiceList{OidcAudience: audience}, `{"oidc_audience":"example-fort"}`},
		{"no audience", &pylonv1.ServiceList{OidcJwksUrl: jwksURL},
			`{"oidc_jwks_url":"https://fort.example.com/.well-known/jwks.json"}`},
		{"neither", &pylonv1.ServiceList{Services: []*pylonv1.ServiceEntry{{Name: "flow"}}}, `{"services":[{"name":"flow"}]}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			raw, err := wire.Marshal(c.msg)
			if err != nil {
				t.Fatal(err)
			}
			if string(raw) != c.want {
				t.Errorf("got %s\nwant %s", raw, c.want)
			}
			got := &pylonv1.ServiceList{}
			if err := wire.Unmarshal([]byte(c.want), got); err != nil || !proto.Equal(got, c.msg) {
				t.Errorf("err %v, got %v, want %v", err, got, c.msg)
			}
		})
	}
}
