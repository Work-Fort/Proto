package wire_test

import (
	"bytes"
	"crypto/sha256"
	"crypto/x509"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	issuerv1 "github.com/Work-Fort/Proto/gen/go/workfort/issuer/v1"
)

type renewalDigestExample struct {
	ID              string          `json:"id"`
	Operation       json.RawMessage `json:"operation"`
	EntryID         string          `json:"entry_id"`
	CanonicalBase64 []byte          `json:"canonical_base64"`
	Digest          string          `json:"digest"`
}

// renewalSigningKey is a pinned public key: SubjectPublicKeyInfo in DER.
type renewalSigningKey struct {
	KeyID        string `json:"key_id"`
	PublicKeyDER []byte `json:"public_key_der"`
}

// renewalCanonical writes the canonical form that certificate_renewal.proto
// documents.
func renewalCanonical(op *issuerv1.CertificateRenewalOperation, e *issuerv1.CertificateRenewalEntry) []byte {
	var out bytes.Buffer
	field := func(v string) { fmt.Fprintf(&out, "%d:%s\n", len(v), v) }
	field("workfort.issuer.certificate-renewal-entry.v1")
	field(op.GetOperationId())
	field(op.GetIssuer())
	field(strconv.FormatInt(op.GetGeneration(), 10))
	field(op.GetOperator().GetIdentityIssuer())
	field(op.GetOperator().GetSubject())
	field(strconv.FormatInt(op.GetIssuedAt().GetSeconds(), 10))
	field(strconv.FormatInt(op.GetExpiresAt().GetSeconds(), 10))
	field(e.GetEntryId())
	field(e.GetProfile())
	field(e.GetExpectedKey().GetKeyId())
	field(e.GetExpectedKey().GetPublicKeyFingerprint())
	field(string(e.GetCsrDer()))
	field(string(e.GetTbsDer()))
	field(e.GetExpectedPriorVersion())
	return out.Bytes()
}

func renewalFingerprint(der []byte) string {
	sum := sha256.Sum256(der)
	return "sha256:" + hex.EncodeToString(sum[:])
}

func renewalDigest(op *issuerv1.CertificateRenewalOperation, e *issuerv1.CertificateRenewalEntry) string {
	return "v1:" + renewalFingerprint(renewalCanonical(op, e))
}

func TestCertificateRenewalEntryDigests(t *testing.T) {
	examples := loadContractFile(t, "certificate_renewals.json").EntryDigests
	if len(examples) < 3 {
		t.Fatalf("only %d examples", len(examples))
	}
	for _, x := range examples {
		op := decodeStrict(t, "workfort.issuer.v1.CertificateRenewalOperation", x.Operation).(*issuerv1.CertificateRenewalOperation)
		i := slices.IndexFunc(op.GetEntries(), func(e *issuerv1.CertificateRenewalEntry) bool { return e.GetEntryId() == x.EntryID })
		if i < 0 {
			t.Fatalf("%s: no entry %s", x.ID, x.EntryID)
		}
		e := op.GetEntries()[i]
		if got := renewalCanonical(op, e); !bytes.Equal(got, x.CanonicalBase64) {
			t.Errorf("%s: canonical form\n got %q\nwant %q", x.ID, got, x.CanonicalBase64)
		}
		if got := renewalDigest(op, e); got != x.Digest || got != e.GetEntryDigest() {
			t.Errorf("%s: digest %s, want %s", x.ID, got, x.Digest)
		}
		// Every field counts: no other operation, time or prior version has it.
		for name, change := range map[string]func(*issuerv1.CertificateRenewalOperation, *issuerv1.CertificateRenewalEntry){
			"operation_id": func(o *issuerv1.CertificateRenewalOperation, _ *issuerv1.CertificateRenewalEntry) {
				o.OperationId += "x"
			},
			"generation": func(o *issuerv1.CertificateRenewalOperation, _ *issuerv1.CertificateRenewalEntry) { o.Generation++ },
			"operator": func(o *issuerv1.CertificateRenewalOperation, _ *issuerv1.CertificateRenewalEntry) {
				o.Operator.Subject += "x"
			},
			"expires_at": func(o *issuerv1.CertificateRenewalOperation, _ *issuerv1.CertificateRenewalEntry) {
				o.ExpiresAt.Seconds++
			},
			"tbs_der": func(_ *issuerv1.CertificateRenewalOperation, e *issuerv1.CertificateRenewalEntry) { e.TbsDer[9] ^= 1 },
			"expected_prior_version": func(_ *issuerv1.CertificateRenewalOperation, e *issuerv1.CertificateRenewalEntry) {
				e.ExpectedPriorVersion += "x"
			},
		} {
			o := proto.Clone(op).(*issuerv1.CertificateRenewalOperation)
			change(o, o.GetEntries()[i])
			if renewalDigest(o, o.GetEntries()[i]) == x.Digest {
				t.Errorf("%s: a changed %s keeps the digest", x.ID, name)
			}
		}
	}
}

// TestCertificateRenewalEntryWithoutCSR pins that an empty csr_der is written as
// "0:\n" in the canonical form, and that it stays empty on the wire.
func TestCertificateRenewalEntryWithoutCSR(t *testing.T) {
	examples := loadContractFile(t, "certificate_renewals.json").EntryDigests
	i := slices.IndexFunc(examples, func(x renewalDigestExample) bool { return x.ID == "no-csr" })
	if i < 0 {
		t.Fatal("no example without a CSR")
	}
	x := examples[i]
	op := decodeStrict(t, "workfort.issuer.v1.CertificateRenewalOperation", x.Operation).(*issuerv1.CertificateRenewalOperation)
	e := op.GetEntries()[0]
	if len(e.GetCsrDer()) != 0 || len(e.GetTbsDer()) == 0 {
		t.Fatal("the entry must have a TBSCertificate and no CSR")
	}
	fp := e.GetExpectedKey().GetPublicKeyFingerprint()
	around := fmt.Sprintf("%d:%s\n0:\n%d:%s\n", len(fp), fp, len(e.GetTbsDer()), e.GetTbsDer())
	if !bytes.Contains(x.CanonicalBase64, []byte(around)) {
		t.Error("field 13 isn't an empty value")
	}

	inJSON, err := protojson.MarshalOptions{UseProtoNames: true}.Marshal(op)
	if err != nil {
		t.Fatal(err)
	}
	if bytes.Contains(inJSON, []byte("csr_der")) {
		t.Error("an empty csr_der is written in JSON")
	}
	inBinary, err := proto.Marshal(op)
	if err != nil {
		t.Fatal(err)
	}
	explicit := bytes.Replace(x.Operation, []byte(`"tbs_der"`), []byte(`"csr_der": "", "tbs_der"`), 1)
	for name, read := range map[string]func(*issuerv1.CertificateRenewalOperation) error{
		"JSON":                    func(o *issuerv1.CertificateRenewalOperation) error { return protojson.Unmarshal(inJSON, o) },
		"JSON with an empty text": func(o *issuerv1.CertificateRenewalOperation) error { return protojson.Unmarshal(explicit, o) },
		"binary":                  func(o *issuerv1.CertificateRenewalOperation) error { return proto.Unmarshal(inBinary, o) },
	} {
		got := &issuerv1.CertificateRenewalOperation{}
		if err := read(got); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !proto.Equal(got, op) || renewalDigest(got, got.GetEntries()[0]) != x.Digest {
			t.Errorf("%s: the operation or its digest changed", name)
		}
	}

	e.CsrDer = []byte{0}
	if renewalDigest(op, e) == x.Digest {
		t.Error("an added CSR keeps the digest")
	}
}

// renewalStatus is the HTTP status of each code that can refuse a call.
var renewalStatus = map[string]int{
	"INVALID_REQUEST": 400, "PERMISSION_DENIED": 403, "OPERATION_NOT_FOUND": 404,
	"IDEMPOTENCY_CONFLICT": 409, "OPERATION_IN_PROGRESS": 409, "GENERATION_MISMATCH": 409, "SUPERSEDED": 409,
	"EXPIRED": 409, "ABORTED": 409, "NOT_STAGED": 409, "RESULT_CONFLICT": 409, "PIN_CHANGED": 409,
	"PRIOR_VERSION_CHANGED": 409, "ENTRY_SET_MISMATCH": 422, "ENTRY_DIGEST_MISMATCH": 422,
	"CERTIFICATE_INVALID": 422, "UNAVAILABLE": 503,
}

func renewalCode(c issuerv1.CertificateRenewalErrorCode) string {
	return strings.TrimPrefix(c.String(), "CERTIFICATE_RENEWAL_ERROR_CODE_")
}

// checkRenewalStatus checks the rules that the state and flags of a status follow.
func checkRenewalStatus(t *testing.T, i int, s *issuerv1.CertificateRenewalStatus) {
	t.Helper()
	op := s.GetOperation()
	if op.GetOperationId() == "" || op.GetGeneration() < 1 || !op.GetExpiresAt().AsTime().After(op.GetIssuedAt().AsTime()) ||
		op.GetOperator().GetSubject() == "" || len(op.GetEntries()) == 0 || len(op.GetEntries()) != len(s.GetEntries()) {
		t.Fatalf("step %d: incomplete status %v", i, s)
	}
	hasStaged, uploaded, activated := s.GetStagedAt() != nil, 0, 0
	for j, e := range op.GetEntries() {
		x := s.GetEntries()[j]
		if e.GetEntryDigest() != renewalDigest(op, e) || x.GetEntryId() != e.GetEntryId() || x.GetEntryDigest() != e.GetEntryDigest() {
			t.Errorf("step %d: %s has another ID or digest", i, e.GetEntryId())
		}
		csr, err := x509.ParseCertificateRequest(e.GetCsrDer())
		if err != nil || csr.CheckSignature() != nil {
			t.Errorf("step %d: %s has a bad CSR", i, e.GetEntryId())
		} else if !bytes.Contains(e.GetTbsDer(), csr.RawSubjectPublicKeyInfo) {
			t.Errorf("step %d: %s certifies another key than its CSR", i, e.GetEntryId())
		}
		fp, seen := x.GetStagedCertificateFingerprint(), x.GetObservedCertificateFingerprints()
		if x.GetSigned() != hasStaged || x.GetStaged() != hasStaged || (fp != "") != hasStaged {
			t.Errorf("step %d: %s and staged_at don't agree", i, e.GetEntryId())
		}
		if x.GetUploaded() && !hasStaged || x.GetActivated() && !x.GetUploaded() || (x.GetInstalledVersion() != "") != x.GetUploaded() {
			t.Errorf("step %d: %s has flags out of order", i, e.GetEntryId())
		}
		if x.GetActivated() != (hasStaged && slices.Equal(seen, []string{fp})) {
			t.Errorf("step %d: %s is activated=%v with %v observed", i, e.GetEntryId(), x.GetActivated(), seen)
		}
		if !slices.IsSorted(seen) || (x.GetObservedAt() != nil) != (len(seen) > 0) {
			t.Errorf("step %d: %s has a bad observation", i, e.GetEntryId())
		}
		if x.GetUploaded() {
			uploaded++
		}
		if x.GetActivated() {
			activated++
		}
	}
	want := issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_PENDING
	switch {
	case s.GetCloseReason() != 0:
		want = issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_CLOSED
		if s.GetCloseReason() == issuerv1.CertificateRenewalCloseReason_CERTIFICATE_RENEWAL_CLOSE_REASON_EXPIRED && hasStaged {
			t.Errorf("step %d: a staged operation doesn't expire", i)
		}
	case activated == len(s.GetEntries()):
		want = issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_COMPLETED
	case uploaded > 0:
		want = issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_PARTIAL_INSTALL
	case hasStaged:
		want = issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_STAGED
	}
	if s.GetState() != want || (s.GetCompletedAt() != nil) != (want == issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_COMPLETED) {
		t.Errorf("step %d: state %s, want %s", i, s.GetState(), want)
	}
}

// renewalContent is the code that the certificates of a request call for by
// themselves, or empty.
func renewalContent(op *issuerv1.CertificateRenewalOperation, r *issuerv1.CompleteCertificateRenewalRequest, keys map[string]*x509.Certificate) string {
	sent := map[string]*issuerv1.SignedCertificateRenewalEntry{}
	for _, e := range r.GetEntries() {
		sent[e.GetEntryId()] = e
	}
	if len(sent) != len(r.GetEntries()) || len(sent) != len(op.GetEntries()) {
		return "ENTRY_SET_MISMATCH"
	}
	for _, e := range op.GetEntries() {
		if sent[e.GetEntryId()] == nil {
			return "ENTRY_SET_MISMATCH"
		}
		if sent[e.GetEntryId()].GetEntryDigest() != e.GetEntryDigest() {
			return "ENTRY_DIGEST_MISMATCH"
		}
	}
	for _, e := range op.GetEntries() {
		der := sent[e.GetEntryId()].GetCertificateDer()
		c, err := x509.ParseCertificate(der)
		signer := keys[e.GetExpectedKey().GetPublicKeyFingerprint()]
		if err != nil || signer == nil || !bytes.Equal(c.RawTBSCertificate, e.GetTbsDer()) ||
			signer.CheckSignature(c.SignatureAlgorithm, c.RawTBSCertificate, c.Signature) != nil {
			return "CERTIFICATE_INVALID"
		}
	}
	return ""
}

// TestCertificateRenewalVectors checks the vectors against the types and the
// rules that certificate_renewal.proto documents. What an issuer does is for it
// to test.
func TestCertificateRenewalVectors(t *testing.T) {
	doc := loadContractFile(t, "certificate_renewals.json")
	keys := map[string]*x509.Certificate{}
	for _, k := range doc.SigningKeys {
		pub, err := x509.ParsePKIXPublicKey(k.PublicKeyDER)
		if err != nil {
			t.Fatal(err)
		}
		keys[renewalFingerprint(k.PublicKeyDER)] = &x509.Certificate{PublicKey: pub, PublicKeyAlgorithm: x509.ECDSA}
	}
	seen, codes := map[string]bool{}, map[string]bool{}
	for _, v := range doc.Vectors {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			ops, staged := map[string]*issuerv1.CertificateRenewalOperation{}, map[string]map[string]string{}
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
				if s.Kind != "call" {
					continue
				}
				code := ""
				var st *issuerv1.CertificateRenewalStatus
				switch r := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(type) {
				case *issuerv1.CertificateRenewalError:
					code = renewalCode(r.GetCode())
					codes[code] = true
					if renewalStatus[code] != s.Expect.HTTPStatus {
						t.Errorf("step %d: %s has status %d", i, code, s.Expect.HTTPStatus)
					}
					if (r.GetCurrentGeneration() != 0) != (code == "OPERATION_IN_PROGRESS" || code == "SUPERSEDED") {
						t.Errorf("step %d: %s with current_generation %d", i, code, r.GetCurrentGeneration())
					}
				case interface {
					GetStatus() *issuerv1.CertificateRenewalStatus
				}:
					st = r.GetStatus()
					checkRenewalStatus(t, i, st)
					id := st.GetOperation().GetOperationId()
					if ops[id] == nil {
						ops[id] = st.GetOperation()
					} else if !proto.Equal(ops[id], st.GetOperation()) {
						t.Errorf("step %d: the operation changed", i)
					}
					for _, e := range st.GetEntries() {
						if want := staged[id][e.GetEntryId()]; want != "" && e.GetStagedCertificateFingerprint() != want {
							t.Errorf("step %d: another certificate is staged for %s", i, e.GetEntryId())
						}
					}
				}
				if s.RequestType == "" {
					continue
				}
				switch r := decodeStrict(t, s.RequestType, s.Request).(type) {
				case *issuerv1.CompleteCertificateRenewalRequest:
					op := ops[r.GetOperationId()]
					if !strings.HasSuffix(s.Route, "/"+op.GetOperationId()+"/complete") {
						t.Errorf("step %d: %s for %s", i, s.Route, r.GetOperationId())
					}
					if (code == "GENERATION_MISMATCH") != (r.GetGeneration() != op.GetGeneration()) {
						t.Errorf("step %d: generation %d gets %q", i, r.GetGeneration(), code)
					}
					want := renewalContent(op, r, keys)
					if want != "" && code != want || want == "" && renewalStatus[code] == 422 {
						t.Errorf("step %d: got %q, want %q", i, code, want)
					}
					if st == nil && code != "RESULT_CONFLICT" {
						continue
					}
					prints := map[string]string{}
					for _, e := range r.GetEntries() {
						prints[e.GetEntryId()] = renewalFingerprint(e.GetCertificateDer())
					}
					was, same := staged[op.GetOperationId()], true
					for id, fp := range was {
						same = same && prints[id] == fp
					}
					if (code == "RESULT_CONFLICT") == same {
						t.Errorf("step %d: identical=%v gets %q", i, same, code)
					}
					if was == nil {
						staged[op.GetOperationId()] = prints
						for _, e := range st.GetEntries() {
							if e.GetStagedCertificateFingerprint() != prints[e.GetEntryId()] {
								t.Errorf("step %d: %s staged something else", i, e.GetEntryId())
							}
						}
					}
				case *issuerv1.RetryCertificateRenewalInstallRequest:
					if (code == "GENERATION_MISMATCH") != (r.GetGeneration() != ops[r.GetOperationId()].GetGeneration()) {
						t.Errorf("step %d: generation %d gets %q", i, r.GetGeneration(), code)
					}
					if st != nil && st.GetStagedAt() == nil {
						t.Errorf("step %d: an install without staged certificates", i)
					}
				}
			}
		})
	}
	for code := range renewalStatus {
		if !codes[code] {
			t.Errorf("no vector is refused with %s", code)
		}
	}
	// The cases that the review of the contract asked for (wi_69183a9e).
	for _, id := range []string{
		"renewal-happy-path", "renewal-superseded-complete", "renewal-superseded-by-command-line", "renewal-superseded-between-writes",
		"renewal-generation-mismatch", "renewal-digest-changed", "renewal-entry-set", "renewal-one-invalid-stages-none",
		"renewal-complete-replay", "renewal-complete-answer-lost", "renewal-result-conflict", "renewal-replacement-on-retry",
		"renewal-partial-install-recovery", "renewal-recovery-after-expiry", "renewal-expired", "renewal-observed-fingerprints",
		"renewal-upload-answer-lost", "renewal-prior-version-changed", "renewal-pin-changed", "renewal-wrong-operator",
		"renewal-profile-grant-missing", "renewal-grant-revoked", "renewal-actions-separate", "renewal-people-only",
		"renewal-signing-outcome-unknown", "renewal-supersede-grant-narrower", "renewal-supersede-finished",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
}

// TestCertificateRenewalRefusedSupersede pins that a refused replacement leaves
// the operation it names as it was, and that the issuer makes no other one.
func TestCertificateRenewalRefusedSupersede(t *testing.T) {
	want := map[string]struct {
		code       string
		state, end issuerv1.CertificateRenewalState
	}{
		"renewal-supersede-grant-narrower": {
			"PERMISSION_DENIED",
			issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_PARTIAL_INSTALL,
			issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_COMPLETED,
		},
		"renewal-supersede-finished": {
			"GENERATION_MISMATCH",
			issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_COMPLETED,
			issuerv1.CertificateRenewalState_CERTIFICATE_RENEWAL_STATE_COMPLETED,
		},
	}
	found := 0
	for _, v := range loadContractVectors(t, "certificate_renewals.json") {
		w, ok := want[v.ID]
		if !ok {
			continue
		}
		found++
		t.Run(v.ID, func(t *testing.T) {
			var last, before *issuerv1.CertificateRenewalStatus
			refused, checked := false, false
			for i, s := range v.Steps {
				if s.Kind != "call" {
					continue
				}
				var req *issuerv1.PrepareCertificateRenewalRequest
				if s.RequestType != "" {
					req, _ = decodeStrict(t, s.RequestType, s.Request).(*issuerv1.PrepareCertificateRenewalRequest)
				}
				switch r := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(type) {
				case *issuerv1.CertificateRenewalError:
					if req == nil || refused || renewalCode(r.GetCode()) != w.code || last.GetState() != w.state ||
						req.GetSupersedeGeneration() != last.GetOperation().GetGeneration() {
						t.Fatalf("step %d: unexpected refusal %v in %s", i, r, last.GetState())
					}
					if w.code == "PERMISSION_DENIED" && len(req.GetProfiles()) >= len(last.GetOperation().GetEntries()) {
						t.Errorf("step %d: the request isn't narrower than the operation", i)
					}
					refused, before = true, last
				case interface {
					GetStatus() *issuerv1.CertificateRenewalStatus
				}:
					st := r.GetStatus()
					if last != nil && st.GetOperation().GetOperationId() != last.GetOperation().GetOperationId() {
						t.Errorf("step %d: another operation was made", i)
					}
					if refused && !checked {
						checked = true
						if !proto.Equal(before, st) {
							t.Errorf("step %d: the refusal changed the operation", i)
						}
					}
					last = st
				}
			}
			if !checked || last.GetState() != w.end {
				t.Errorf("checked=%v, ends in %s", checked, last.GetState())
			}
		})
	}
	if found != len(want) {
		t.Errorf("%d of %d vectors", found, len(want))
	}
}

// TestCertificateRenewalRetryTakesNoCertificate pins that nothing but the
// operation can be named, and that a strict reader refuses anything more.
func TestCertificateRenewalRetryTakesNoCertificate(t *testing.T) {
	fields := (&issuerv1.RetryCertificateRenewalInstallRequest{}).ProtoReflect().Descriptor().Fields()
	var names []protoreflect.Name
	for i := range fields.Len() {
		names = append(names, fields.Get(i).Name())
	}
	if !slices.Equal(names, []protoreflect.Name{"operation_id", "generation"}) {
		t.Errorf("fields %v", names)
	}
	for _, v := range loadContractVectors(t, "certificate_renewals.json") {
		if v.ID != "renewal-replacement-on-retry" {
			continue
		}
		for _, s := range v.Steps {
			if strings.HasSuffix(s.Route, "/retry-install") {
				var r issuerv1.RetryCertificateRenewalInstallRequest
				if protojson.Unmarshal(s.Request, &r) == nil {
					t.Error("a replacement certificate was read without an error")
				}
				return
			}
		}
	}
	t.Error("no call with a replacement certificate")
}
