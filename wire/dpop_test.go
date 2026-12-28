package wire_test

import (
	"crypto/ed25519"
	"crypto/sha256"
	"encoding/base64"
	"encoding/json"
	"os"
	"strings"
	"testing"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

// dpopFixture is contract-tests/dpop_ed25519.json.
type dpopFixture struct {
	Version     int       `json:"version"`
	Description string    `json:"description"`
	Notes       []string  `json:"notes"`
	Keys        []dpopKey `json:"keys"`

	Registration struct {
		WakeToken string `json:"wake_token"`
		Ath       string `json:"ath"`
		BoundKey  string `json:"bound_key"`
	} `json:"registration"`
	Relay struct {
		Method               string `json:"method"`
		URL                  string `json:"url"`
		MaxAgeSeconds        int64  `json:"max_age_seconds"`
		MaxFutureSkewSeconds int64  `json:"max_future_skew_seconds"`
	} `json:"relay"`
	Cases []struct {
		ID    string     `json:"id"`
		Title string     `json:"title"`
		Steps []dpopStep `json:"steps"`
	} `json:"cases"`
}

type dpopKey struct {
	ID            string `json:"id"`
	Source        string `json:"source"`
	PrivateKeyJwk struct {
		Kty string `json:"kty"`
		Crv string `json:"crv"`
		D   string `json:"d"`
		X   string `json:"x"`
	} `json:"private_key_jwk"`
	Jkt string `json:"jkt"`
}

type dpopStep struct {
	Now            int64  `json:"now"`
	Authorization  string `json:"authorization"`
	IdempotencyKey string `json:"idempotency_key"`
	SignedWith     string `json:"signed_with"`
	ProofHeader    string `json:"proof_header"`
	ProofPayload   string `json:"proof_payload"`
	Dpop           string `json:"dpop"`
	Expect         struct {
		HTTPStatus int    `json:"http_status"`
		Error      string `json:"error"`
	} `json:"expect"`
}

func loadDpopFixture(t *testing.T) dpopFixture {
	t.Helper()
	f, err := os.Open("../contract-tests/dpop_ed25519.json")
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	dec := json.NewDecoder(f)
	dec.DisallowUnknownFields()
	var fix dpopFixture
	if err := dec.Decode(&fix); err != nil {
		t.Fatal(err)
	}
	return fix
}

func b64url(b []byte) string { return base64.RawURLEncoding.EncodeToString(b) }

func sha256b64url(s string) string {
	sum := sha256.Sum256([]byte(s))
	return b64url(sum[:])
}

func unb64url(t *testing.T, s string) []byte {
	t.Helper()
	b, err := base64.RawURLEncoding.Strict().DecodeString(s)
	if err != nil {
		t.Fatalf("%q: %v", s, err)
	}
	return b
}

// jwkThumbprint is the RFC 7638 thumbprint of an Ed25519 key.
func jwkThumbprint(x string) string {
	return sha256b64url(`{"crv":"Ed25519","kty":"OKP","x":"` + x + `"}`)
}

// verifyDpop is a minimal relay: it returns the WWW-Authenticate error, or ""
// when the wake is accepted. It is there to check the fixture, not to be copied:
// services use a maintained library.
func verifyDpop(t *testing.T, fix dpopFixture, boundJkt string, used map[string]bool, s dpopStep) string {
	t.Helper()
	const badProof, badToken = "invalid_dpop_proof", "invalid_token"
	token, ok := strings.CutPrefix(s.Authorization, "DPoP ")
	if !ok || token != fix.Registration.WakeToken {
		return badToken
	}
	parts := strings.Split(s.Dpop, ".")
	if len(parts) != 3 {
		return badProof
	}
	var h struct {
		Typ string            `json:"typ"`
		Alg string            `json:"alg"`
		Jwk map[string]string `json:"jwk"`
	}
	var p struct {
		Jti string `json:"jti"`
		Htm string `json:"htm"`
		Htu string `json:"htu"`
		Iat int64  `json:"iat"`
		Ath string `json:"ath"`
	}
	if json.Unmarshal(unb64url(t, parts[0]), &h) != nil || json.Unmarshal(unb64url(t, parts[1]), &p) != nil {
		return badProof
	}
	_, private := h.Jwk["d"]
	if h.Typ != "dpop+jwt" || h.Alg != "EdDSA" || h.Jwk["kty"] != "OKP" || h.Jwk["crv"] != "Ed25519" || private {
		return badProof
	}
	pub := unb64url(t, h.Jwk["x"])
	if len(pub) != ed25519.PublicKeySize || !ed25519.Verify(pub, []byte(parts[0]+"."+parts[1]), unb64url(t, parts[2])) {
		return badProof
	}
	if p.Htm != fix.Relay.Method || p.Htu != fix.Relay.URL || p.Ath != sha256b64url(token) || p.Jti == "" ||
		p.Iat < s.Now-fix.Relay.MaxAgeSeconds || p.Iat > s.Now+fix.Relay.MaxFutureSkewSeconds {
		return badProof
	}
	if jwkThumbprint(h.Jwk["x"]) != boundJkt {
		return badToken
	}
	if used[p.Jti] {
		return badProof
	}
	used[p.Jti] = true
	return ""
}

func TestDpopFixture(t *testing.T) {
	fix := loadDpopFixture(t)
	if fix.Version != 1 {
		t.Fatalf("version %d", fix.Version)
	}
	private, jkts := map[string]ed25519.PrivateKey{}, map[string]string{}
	for _, k := range fix.Keys {
		key := ed25519.NewKeyFromSeed(unb64url(t, k.PrivateKeyJwk.D))
		if x := b64url(key.Public().(ed25519.PublicKey)); x != k.PrivateKeyJwk.X {
			t.Errorf("%s: public key %s, want %s", k.ID, x, k.PrivateKeyJwk.X)
		}
		if jkt := jwkThumbprint(k.PrivateKeyJwk.X); jkt != k.Jkt {
			t.Errorf("%s: thumbprint %s, want %s", k.ID, jkt, k.Jkt)
		}
		// The thumbprint covers exactly the members of Ed25519PublicJwk.
		raw, err := wire.Marshal(&commonv1.Ed25519PublicJwk{Kty: "OKP", Crv: "Ed25519", X: k.PrivateKeyJwk.X})
		if err != nil {
			t.Fatal(err)
		}
		if want := `{"kty":"OKP","crv":"Ed25519","x":"` + k.PrivateKeyJwk.X + `"}`; string(raw) != want {
			t.Errorf("got %s, want %s", raw, want)
		}
		private[k.ID], jkts[k.ID] = key, k.Jkt
	}
	// Published in RFC 8037, appendix A.3.
	if want := "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k"; jkts["fort"] != want {
		t.Errorf("thumbprint %s, want %s", jkts["fort"], want)
	}
	if ath := sha256b64url(fix.Registration.WakeToken); ath != fix.Registration.Ath {
		t.Errorf("ath %s, want %s", ath, fix.Registration.Ath)
	}
	bound := jkts[fix.Registration.BoundKey]
	if bound == "" {
		t.Fatal("the bound key is missing")
	}

	seen := map[string]bool{}
	for _, c := range fix.Cases {
		if seen[c.ID] {
			t.Errorf("%s is there twice", c.ID)
		}
		seen[c.ID] = true
		t.Run(c.ID, func(t *testing.T) {
			used := map[string]bool{}
			for i, s := range c.Steps {
				input := b64url([]byte(s.ProofHeader)) + "." + b64url([]byte(s.ProofPayload))
				proof := input + "." + b64url(ed25519.Sign(private[s.SignedWith], []byte(input)))
				if (proof == s.Dpop) == (c.ID == "tampered") {
					t.Errorf("step %d: signing gives %s, the fixture has %s", i, proof, s.Dpop)
				}
				got := verifyDpop(t, fix, bound, used, s)
				if got != s.Expect.Error {
					t.Errorf("step %d: error %q, want %q", i, got, s.Expect.Error)
				}
				if want := map[bool]int{true: 202, false: 401}[got == ""]; s.Expect.HTTPStatus != want {
					t.Errorf("step %d: status %d, want %d", i, s.Expect.HTTPStatus, want)
				}
			}
		})
	}
	for _, id := range []string{"valid", "expired", "wrong-htu-host", "wrong-htu-path", "wrong-htm", "wrong-ath", "replayed-jti", "retry", "wrong-key", "bearer"} {
		if !seen[id] {
			t.Errorf("case %s is missing", id)
		}
	}
}
