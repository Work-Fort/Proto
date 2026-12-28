package wire_test

import (
	"encoding/hex"
	"encoding/json"
	"os"
	"testing"

	"google.golang.org/protobuf/proto"

	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// TestDeactivateExternalIdentityRequest checks that issuer and subject come
// back exactly as sent, in ProtoJSON and in the binary format.
func TestDeactivateExternalIdentityRequest(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/sharkfin_deactivate_external_identity.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Requests []struct {
			ID        string            `json:"id"`
			Body      map[string]string `json:"body"`
			BinaryHex string            `json:"binary_hex"`
		} `json:"requests"`
	}
	if err := json.Unmarshal(raw, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Requests) == 0 {
		t.Fatal("no vectors")
	}
	for _, v := range vectors.Requests {
		t.Run(v.ID, func(t *testing.T) {
			check := func(msg *sharkfinv1.DeactivateExternalIdentityRequest) {
				t.Helper()
				if msg.GetIssuer() != v.Body["issuer"] || msg.GetSubject() != v.Body["subject"] {
					t.Errorf("got issuer %q and subject %q, want %q", msg.GetIssuer(), msg.GetSubject(), v.Body)
				}
			}
			body, err := json.Marshal(v.Body)
			if err != nil {
				t.Fatal(err)
			}
			var fromJSON, again, fromBinary sharkfinv1.DeactivateExternalIdentityRequest
			if err := wire.Unmarshal(body, &fromJSON); err != nil {
				t.Fatal(err)
			}
			check(&fromJSON)

			written, err := wire.Marshal(&fromJSON)
			if err != nil {
				t.Fatal(err)
			}
			if err := wire.Unmarshal(written, &again); err != nil {
				t.Fatal(err)
			}
			check(&again)

			bin, err := proto.MarshalOptions{Deterministic: true}.Marshal(&fromJSON)
			if err != nil {
				t.Fatal(err)
			}
			if got := hex.EncodeToString(bin); got != v.BinaryHex {
				t.Errorf("binary %s, want %s", got, v.BinaryHex)
			}
			if err := proto.Unmarshal(bin, &fromBinary); err != nil {
				t.Fatal(err)
			}
			check(&fromBinary)
		})
	}
}
