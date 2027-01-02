package wire_test

import (
	"bytes"
	"cmp"
	"crypto/ecdsa"
	"crypto/ed25519"
	"crypto/elliptic"
	"crypto/sha256"
	"crypto/x509"
	"encoding/json"
	"fmt"
	"math/big"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"
	"unicode"
	"unicode/utf8"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"

	sentinelv1 "github.com/Work-Fort/Proto/gen/go/workfort/sentinel/v1"
	"github.com/Work-Fort/Proto/wire"
)

type sentinelBody struct {
	ID    string          `json:"id"`
	Type  string          `json:"type"`
	Valid bool            `json:"valid"`
	Body  json.RawMessage `json:"body"`

	Update bool `json:"update"` // only in rollout_counts
}

type sentinelVectors struct {
	Messages      []sentinelBody      `json:"messages"`
	RefusedBodies []sentinelBody      `json:"refused_bodies"`
	AbsentFields  map[string][]string `json:"absent_fields"`
	Capabilities  []string            `json:"capabilities"`
	Signatures    []struct {
		ID         string          `json:"id"`
		Purpose    string          `json:"purpose"`
		Key        json.RawMessage `json:"key"`
		Valid      bool            `json:"valid"`
		Lines      []string        `json:"lines"`
		Request    json.RawMessage `json:"request"`
		Challenge  []byte          `json:"challenge"`
		Type       string          `json:"type"`
		Body       string          `json:"body"`
		Credential string          `json:"credential"`
		Proof      json.RawMessage `json:"proof"`
	} `json:"signatures"`
	Actions []struct {
		ID         string          `json:"id"`
		OsFamily   string          `json:"os_family"`
		Partial    *bool           `json:"supports_partial_security_updates"`
		Action     json.RawMessage `json:"action"`
		Normalized json.RawMessage `json:"normalized"`
		SHA256     string          `json:"sha256"`
	} `json:"actions"`
	ClaimOperation json.RawMessage `json:"claim_operation"`
	Claims         []struct {
		ID             string          `json:"id"`
		OperationState string          `json:"operation_state"`
		Request        json.RawMessage `json:"request"`
		Result         string          `json:"result"`
	} `json:"claims"`
	TargetDevices []json.RawMessage `json:"target_devices"`
	Targets       []struct {
		ID      string          `json:"id"`
		Target  json.RawMessage `json:"target"`
		Matches []string        `json:"matches"`
	} `json:"targets"`
	RestartPolicies  []sentinelBody `json:"restart_policies"`
	RestartDecisions []struct {
		ID       string          `json:"id"`
		Notice   json.RawMessage `json:"notice"`
		Decision json.RawMessage `json:"decision"`
		Valid    bool            `json:"valid"`
	} `json:"restart_decisions"`
	Postures []struct {
		ID        string          `json:"id"`
		Binding   json.RawMessage `json:"binding"`
		Now       time.Time       `json:"now"`
		Device    json.RawMessage `json:"device"`
		Satisfied []string        `json:"satisfied"`
	} `json:"postures"`
	RolloutCounts []sentinelBody `json:"rollout_counts"`
	Results       []sentinelBody `json:"results"`
	ClassPins     []struct {
		ID         string          `json:"id"`
		Classes    []string        `json:"classes"`     // in the order of the Fort
		Request    json.RawMessage `json:"request"`     // absent: the user never set pins
		ClassesNow []string        `json:"classes_now"` // absent: as classes
		Pins       json.RawMessage `json:"pins"`        // absent: the request is refused
	} `json:"class_pins"`
	ClientReports    []sentinelBody `json:"client_reports"`
	ConnectedClients []struct {
		UserID string          `json:"user_id"`
		Report json.RawMessage `json:"report"`
	} `json:"connected_clients"`
	ClientLists []struct {
		ID      string `json:"id"`
		Devices []struct {
			State                string          `json:"state"`
			EnrollmentGeneration int64           `json:"enrollment_generation"`
			FactsGeneration      int64           `json:"facts_generation"` // of the last check-in with facts
			Facts                json.RawMessage `json:"facts"`
		} `json:"devices"`
		ReadsAll bool            `json:"reads_all"` // has devices:read. Otherwise the caller is usr_1
		UserID   string          `json:"user_id"`
		Clients  []string        `json:"clients"` // user_id/client_id, on all pages
		Summary  json.RawMessage `json:"summary"`
	} `json:"client_lists"`
}

func loadSentinelVectors(t *testing.T) sentinelVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/sentinel_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v sentinelVectors
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.DisallowUnknownFields()
	if err := dec.Decode(&v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"messages": len(v.Messages), "refused_bodies": len(v.RefusedBodies), "absent_fields": len(v.AbsentFields),
		"capabilities": len(v.Capabilities), "signatures": len(v.Signatures), "actions": len(v.Actions),
		"claims": len(v.Claims), "targets": len(v.Targets), "restart_policies": len(v.RestartPolicies),
		"restart_decisions": len(v.RestartDecisions), "postures": len(v.Postures), "rollout_counts": len(v.RolloutCounts),
		"results": len(v.Results), "class_pins": len(v.ClassPins),
		"client_reports": len(v.ClientReports), "connected_clients": len(v.ConnectedClients), "client_lists": len(v.ClientLists),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

// sentinelRead reads a message of the package, and checks that it stays the same.
func sentinelRead[M proto.Message](t *testing.T, raw json.RawMessage) M {
	t.Helper()
	var m M
	m = m.ProtoReflect().New().Interface().(M)
	return decodeStrict(t, string(m.ProtoReflect().Descriptor().FullName()), raw).(M)
}

func sentinelFiles() []protoreflect.FileDescriptor {
	return []protoreflect.FileDescriptor{
		sentinelv1.File_workfort_sentinel_v1_binding_proto,
		sentinelv1.File_workfort_sentinel_v1_posture_proto,
		sentinelv1.File_workfort_sentinel_v1_enrollment_proto,
		sentinelv1.File_workfort_sentinel_v1_inventory_proto,
		sentinelv1.File_workfort_sentinel_v1_rollout_proto,
		sentinelv1.File_workfort_sentinel_v1_device_protocol_proto,
		sentinelv1.File_workfort_sentinel_v1_connected_client_proto,
	}
}

// TestSentinelMessages also checks that the vectors have every message of the package.
func TestSentinelMessages(t *testing.T) {
	types := map[protoreflect.FullName]bool{}
	for _, v := range loadSentinelVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			markTypes(m.ProtoReflect(), types)
		})
	}
	for _, f := range sentinelFiles() {
		for i := range f.Messages().Len() {
			if name := f.Messages().Get(i).FullName(); !types[name] {
				t.Errorf("no vector has a %s", name)
			}
		}
	}
}

func sentinelType(t *testing.T, typ string) protoreflect.Message {
	t.Helper()
	mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
	if err != nil {
		t.Fatal(err)
	}
	return mt.New()
}

func TestSentinelRefusedBodies(t *testing.T) {
	for _, v := range loadSentinelVectors(t).RefusedBodies {
		if err := protojson.Unmarshal(v.Body, sentinelType(t, v.Type).Interface()); err == nil {
			t.Errorf("%s: read without an error", v.ID)
		}
	}
}

var sentinelSecretKey = regexp.MustCompile(`recovery_key|passphrase|private_key`)

func TestSentinelAbsentFields(t *testing.T) {
	for typ, names := range loadSentinelVectors(t).AbsentFields {
		fields := sentinelType(t, typ).Descriptor().Fields()
		for _, name := range names {
			if fields.ByName(protoreflect.Name(name)) != nil {
				t.Errorf("%s has %s", typ, name)
			}
		}
	}
	for _, f := range sentinelFiles() {
		for i := range f.Messages().Len() {
			m := f.Messages().Get(i)
			for j := range m.Fields().Len() {
				if sentinelSecretKey.MatchString(string(m.Fields().Get(j).Name())) {
					t.Errorf("%s has %s", m.FullName(), m.Fields().Get(j).Name())
				}
			}
		}
	}
}

// TestSentinelDeviceClassIsDynamic checks that classes are entries and not an enum.
func TestSentinelDeviceClassIsDynamic(t *testing.T) {
	for _, f := range sentinelFiles() {
		for i := range f.Enums().Len() {
			if name := f.Enums().Get(i).Name(); name == "DeviceClass" || name == "DeviceType" {
				t.Errorf("%s is an enum", name)
			}
		}
	}
	for _, m := range []proto.Message{
		&sentinelv1.Device{}, &sentinelv1.AssignDeviceClassRequest{}, &sentinelv1.BulkAssignDeviceClassRequest{},
		&sentinelv1.BeginEnrollmentRequest{}, &sentinelv1.DeviceClassCount{}, &sentinelv1.RolloutClassCounts{},
		&sentinelv1.PauseRolloutRequest{}, &sentinelv1.ResumeRolloutRequest{}, &sentinelv1.RetryFailedOperationsRequest{},
	} {
		f := m.ProtoReflect().Descriptor().Fields().ByName("class_id")
		if f.Kind() != protoreflect.StringKind || !f.HasPresence() {
			t.Errorf("%s is not an optional string", f.FullName())
		}
	}
}

func TestSentinelCapabilities(t *testing.T) {
	raw, err := os.ReadFile("../proto/workfort/sentinel/v1/enrollment.proto")
	if err != nil {
		t.Fatal(err)
	}
	var got []string
	for _, m := range regexp.MustCompile(`(?m)^//   (devices:[a-z_]+) `).FindAllSubmatch(raw, -1) {
		got = append(got, string(m[1]))
	}
	if want := loadSentinelVectors(t).Capabilities; !slices.Equal(got, want) {
		t.Errorf("enrollment.proto has %v, want %v", got, want)
	}
}

func sentinelHash(b []byte) string { return fmt.Sprintf("%x", sha256.Sum256(b)) }

func sentinelClaimLines(r *sentinelv1.ClaimEnrollmentRequest) []string {
	return []string{"workfort.sentinel.v1.claim", sentinelHash([]byte(r.EnrollmentCode)),
		sentinelHash(r.DeviceKey.GetSpkiDer()), r.KeyProtection.String()}
}

func sentinelConfirmLines(r *sentinelv1.ConfirmEnrollmentRequest, challenge []byte) []string {
	b := r.Binding
	return []string{"workfort.sentinel.v1.confirm", r.ClaimId, sentinelHash(challenge), b.GetFortId(), b.GetDeviceId(),
		strconv.FormatInt(b.GetEnrollmentGeneration(), 10), b.GetDeviceKeyThumbprint(), b.GetScope().String()}
}

func sentinelRequestLines(typ, body, credential string, p *sentinelv1.DeviceRequestProof) []string {
	hash := ""
	if credential != "" {
		hash = sentinelHash([]byte(credential))
	}
	return []string{"workfort.sentinel.v1.request", typ, p.FortId, p.DeviceId, strconv.FormatInt(p.EnrollmentGeneration, 10),
		sentinelHash([]byte(body)), hash, p.Nonce, strconv.FormatInt(p.IssuedAtUnix, 10)}
}

func sentinelVerify(key *sentinelv1.DevicePublicKey, lines []string, sig []byte) bool {
	for _, l := range lines {
		if strings.ContainsAny(l, "\r\n") {
			return false
		}
	}
	msg := []byte(strings.Join(lines, "\n"))
	pub, err := x509.ParsePKIXPublicKey(key.GetSpkiDer())
	if err != nil || len(sig) != 64 {
		return false
	}
	switch k := pub.(type) {
	case ed25519.PublicKey:
		return key.Algorithm == sentinelv1.DeviceKeyAlgorithm_DEVICE_KEY_ALGORITHM_ED25519 && ed25519.Verify(k, msg, sig)
	case *ecdsa.PublicKey:
		hash := sha256.Sum256(msg)
		return key.Algorithm == sentinelv1.DeviceKeyAlgorithm_DEVICE_KEY_ALGORITHM_ECDSA_P256_SHA256 && k.Curve == elliptic.P256() &&
			ecdsa.Verify(k, hash[:], new(big.Int).SetBytes(sig[:32]), new(big.Int).SetBytes(sig[32:]))
	}
	return false
}

func TestSentinelSignatures(t *testing.T) {
	for _, v := range loadSentinelVectors(t).Signatures {
		t.Run(v.ID, func(t *testing.T) {
			key := sentinelRead[*sentinelv1.DevicePublicKey](t, v.Key)
			var lines []string
			var sig []byte
			switch v.Purpose {
			case "claim":
				r := sentinelRead[*sentinelv1.ClaimEnrollmentRequest](t, v.Request)
				lines, sig = sentinelClaimLines(r), r.ProofSignature
			case "confirm":
				r := sentinelRead[*sentinelv1.ConfirmEnrollmentRequest](t, v.Request)
				lines, sig = sentinelConfirmLines(r, v.Challenge), r.ChallengeSignature
			case "request":
				p := sentinelRead[*sentinelv1.DeviceRequestProof](t, v.Proof)
				sentinelType(t, v.Type)
				lines, sig = sentinelRequestLines(v.Type, v.Body, v.Credential, p), p.Signature
			default:
				t.Fatalf("unknown purpose %q", v.Purpose)
			}
			if v.Valid && !slices.Equal(lines, v.Lines) {
				t.Errorf("lines:\n got %q\nwant %q", lines, v.Lines)
			}
			if got := sentinelVerify(key, lines, sig); got != v.Valid {
				t.Errorf("valid is %v, want %v", got, v.Valid)
			}
		})
	}
}

// sentinelDigest is the digest of a NormalizedAction. It has only strings, booleans and
// objects with ASCII names, so sorted names are all that RFC 8785 asks for.
func sentinelDigest(t *testing.T, a *sentinelv1.NormalizedAction) string {
	t.Helper()
	b, err := wire.Marshal(a)
	if err != nil {
		t.Fatal(err)
	}
	var v any
	if err := json.Unmarshal(b, &v); err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	enc := json.NewEncoder(&out)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(v); err != nil {
		t.Fatal(err)
	}
	return sentinelHash(bytes.TrimSuffix(out.Bytes(), []byte("\n")))
}

func sentinelSorted(names []string) []string {
	return slices.Compact(slices.Sorted(slices.Values(names)))
}

// sentinelNormalize is what a device with these facts does, or nil if that is nothing.
func sentinelNormalize(facts *sentinelv1.DeviceFacts, a *sentinelv1.RolloutAction) *sentinelv1.NormalizedAction {
	switch a := a.Action.(type) {
	case *sentinelv1.RolloutAction_Update:
		u := a.Update
		named := len(u.PackageNames)+len(u.AdvisoryIds) > 0
		if u.Selection == sentinelv1.UpdateSelection_UPDATE_SELECTION_UNSPECIFIED ||
			named != (u.Selection == sentinelv1.UpdateSelection_UPDATE_SELECTION_NAMED) {
			return nil
		}
		full := &sentinelv1.NormalizedAction{Action: &sentinelv1.NormalizedAction_FullUpgrade{FullUpgrade: &sentinelv1.FullSystemUpgrade{}}}
		switch {
		case facts.OsFamily == sentinelv1.OsFamily_OS_FAMILY_ARCH, facts.OsFamily == sentinelv1.OsFamily_OS_FAMILY_OMARCHY:
			return full
		case facts.SupportsPartialSecurityUpdates == nil:
			return nil
		case !*facts.SupportsPartialSecurityUpdates, u.Selection == sentinelv1.UpdateSelection_UPDATE_SELECTION_ALL:
			return full
		}
		return &sentinelv1.NormalizedAction{Action: &sentinelv1.NormalizedAction_TargetedUpdate{TargetedUpdate: &sentinelv1.TargetedPackageUpdate{
			SecurityOnly: !named, PackageNames: sentinelSorted(u.PackageNames), AdvisoryIds: sentinelSorted(u.AdvisoryIds),
		}}}
	case *sentinelv1.RolloutAction_Diagnostic:
		d := a.Diagnostic
		if d.Kind == sentinelv1.DiagnosticKind_DIAGNOSTIC_KIND_UNSPECIFIED ||
			(len(d.PackageNames) > 0) != (d.Kind == sentinelv1.DiagnosticKind_DIAGNOSTIC_KIND_PACKAGE_VERSIONS) {
			return nil
		}
		return &sentinelv1.NormalizedAction{Action: &sentinelv1.NormalizedAction_Diagnostic{Diagnostic: d}}
	case *sentinelv1.RolloutAction_Managed:
		return &sentinelv1.NormalizedAction{Action: &sentinelv1.NormalizedAction_Managed{Managed: a.Managed}}
	case *sentinelv1.RolloutAction_Restart:
		return &sentinelv1.NormalizedAction{Action: &sentinelv1.NormalizedAction_Restart{Restart: a.Restart}}
	}
	return nil
}

func TestSentinelNormalizedActions(t *testing.T) {
	for _, v := range loadSentinelVectors(t).Actions {
		t.Run(v.ID, func(t *testing.T) {
			family, ok := sentinelv1.OsFamily_value[v.OsFamily]
			if !ok {
				t.Fatalf("unknown family %s", v.OsFamily)
			}
			facts := &sentinelv1.DeviceFacts{OsFamily: sentinelv1.OsFamily(family), SupportsPartialSecurityUpdates: v.Partial}
			got := sentinelNormalize(facts, sentinelRead[*sentinelv1.RolloutAction](t, v.Action))
			if v.Normalized == nil {
				if got != nil {
					t.Errorf("does %v, want nothing", got)
				}
				return
			}
			want := sentinelRead[*sentinelv1.NormalizedAction](t, v.Normalized)
			if !proto.Equal(got, want) {
				t.Errorf("does %v, want %v", got, want)
			}
			if digest := sentinelDigest(t, want); digest != v.SHA256 {
				t.Errorf("digest %s, want %s", digest, v.SHA256)
			}
		})
	}
}

func sentinelClaim(op *sentinelv1.DeviceOperation, r *sentinelv1.ClaimActionRequest) string {
	if r.OperationId != op.OperationId || r.EnrollmentGeneration != op.EnrollmentGeneration || r.NormalizedActionSha256 != op.NormalizedActionSha256 {
		return "operation_conflict"
	}
	switch op.State {
	case sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_QUEUED:
		return "granted"
	case sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_CLAIMED,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_RUNNING,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_WAITING_FOR_RESTART,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_VERIFYING,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_UNCERTAIN:
		return "already_claimed"
	}
	return "operation_not_startable"
}

// TestSentinelOperationBinding checks that an operation ID is bound to the generation and
// the action.
func TestSentinelOperationBinding(t *testing.T) {
	v := loadSentinelVectors(t)
	op := sentinelRead[*sentinelv1.DeviceOperation](t, v.ClaimOperation)
	if got := sentinelDigest(t, op.NormalizedAction); got != op.NormalizedActionSha256 {
		t.Fatalf("digest %s, want %s", got, op.NormalizedActionSha256)
	}
	for _, c := range v.Claims {
		n, ok := sentinelv1.DeviceOperationState_value[c.OperationState]
		if !ok {
			t.Fatalf("%s: unknown state %s", c.ID, c.OperationState)
		}
		op.State = sentinelv1.DeviceOperationState(n)
		if got := sentinelClaim(op, sentinelRead[*sentinelv1.ClaimActionRequest](t, c.Request)); got != c.Result {
			t.Errorf("%s: %s, want %s", c.ID, got, c.Result)
		}
	}
}

func sentinelTargets(target *sentinelv1.RolloutTarget, d *sentinelv1.Device) bool {
	if len(target.GroupIds)+len(target.ClassIds)+len(target.DeviceIds) == 0 {
		return false
	}
	return (len(target.GroupIds) == 0 || slices.ContainsFunc(target.GroupIds, func(id string) bool { return slices.Contains(d.GroupIds, id) })) &&
		(len(target.ClassIds) == 0 || d.ClassId != nil && slices.Contains(target.ClassIds, *d.ClassId)) &&
		(len(target.DeviceIds) == 0 || slices.Contains(target.DeviceIds, d.DeviceId))
}

func TestSentinelTargets(t *testing.T) {
	v := loadSentinelVectors(t)
	for _, c := range v.Targets {
		target := sentinelRead[*sentinelv1.RolloutTarget](t, c.Target)
		var got []string
		for _, raw := range v.TargetDevices {
			if d := sentinelRead[*sentinelv1.Device](t, raw); sentinelTargets(target, d) {
				got = append(got, d.DeviceId)
			}
		}
		if !slices.Equal(got, c.Matches) {
			t.Errorf("%s: matches %v, want %v", c.ID, got, c.Matches)
		}
	}
}

func sentinelRestartPolicyValid(p *sentinelv1.RestartPolicy) bool {
	urgent := p.Mode == sentinelv1.RestartMode_RESTART_MODE_URGENT
	window := p.Mode == sentinelv1.RestartMode_RESTART_MODE_WINDOW
	if p.DeferWindowSeconds != nil && (p.Mode != sentinelv1.RestartMode_RESTART_MODE_DEFERRABLE || *p.DeferWindowSeconds < 1) ||
		p.NoticeSeconds != nil && (!urgent || *p.NoticeSeconds < 1) ||
		p.UrgentNoDeferral && !urgent || (p.MaintenanceWindow != nil) != window ||
		p.Reason == "" && p.Mode != sentinelv1.RestartMode_RESTART_MODE_NO_RESTART {
		return false
	}
	if w := p.MaintenanceWindow; w != nil {
		if w.StartMinute == nil || w.EndMinute == nil || *w.StartMinute == *w.EndMinute ||
			min(*w.StartMinute, *w.EndMinute) < 0 || max(*w.StartMinute, *w.EndMinute) > 1439 {
			return false
		}
	}
	return p.Mode != sentinelv1.RestartMode_RESTART_MODE_UNSPECIFIED
}

func TestSentinelRestartPolicies(t *testing.T) {
	for _, v := range loadSentinelVectors(t).RestartPolicies {
		if got := sentinelRestartPolicyValid(sentinelRead[*sentinelv1.RestartPolicy](t, v.Body)); got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
}

func sentinelDecisionValid(n *sentinelv1.RestartNotice, d *sentinelv1.RestartDecision) bool {
	if d.NoticeId != n.NoticeId {
		return false
	}
	switch d.Choice {
	case sentinelv1.RestartChoice_RESTART_CHOICE_RESTART_NOW:
		return d.DeferUntil == nil
	case sentinelv1.RestartChoice_RESTART_CHOICE_DEFER:
		return d.DeferUntil != nil && n.DeferUntil != nil && !n.UrgentNoDeferral &&
			d.DeferUntil.AsTime().After(n.ScheduledAt.AsTime()) && !d.DeferUntil.AsTime().After(n.DeferUntil.AsTime())
	}
	return false
}

func TestSentinelRestartDecisions(t *testing.T) {
	for _, v := range loadSentinelVectors(t).RestartDecisions {
		n := sentinelRead[*sentinelv1.RestartNotice](t, v.Notice)
		if got := sentinelDecisionValid(n, sentinelRead[*sentinelv1.RestartDecision](t, v.Decision)); got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
}

// sentinelSatisfied is what is proven about a device. It never looks at what the device
// reported.
func sentinelSatisfied(d *sentinelv1.Device, current *sentinelv1.EnrollmentBinding, now time.Time) []string {
	p := d.VerifiedPosture
	if p == nil || !proto.Equal(p.Binding, current) || p.ExpiresAt == nil || !now.Before(p.ExpiresAt.AsTime()) {
		return nil
	}
	var out []string
	for _, c := range p.Checks {
		if c.Result == sentinelv1.PostureCheckResult_POSTURE_CHECK_RESULT_SATISFIED {
			out = append(out, c.Check.String())
		}
	}
	return out
}

func TestSentinelPostureReportedIsNotVerified(t *testing.T) {
	for _, v := range loadSentinelVectors(t).Postures {
		d := sentinelRead[*sentinelv1.Device](t, v.Device)
		if got := sentinelSatisfied(d, sentinelRead[*sentinelv1.EnrollmentBinding](t, v.Binding), v.Now); !slices.Equal(got, v.Satisfied) {
			t.Errorf("%s: satisfies %v, want %v", v.ID, got, v.Satisfied)
		}
	}
}

func TestSentinelRolloutCounts(t *testing.T) {
	for _, v := range loadSentinelVectors(t).RolloutCounts {
		c := sentinelRead[*sentinelv1.RolloutCounts](t, v.Body)
		var exposed int32
		if v.Update {
			exposed = c.DeviceCount - c.Succeeded
		}
		got := c.Succeeded+c.Failed+c.Offline+c.WaitingForRestart+c.InProgress+c.Queued+c.Cancelled+c.Uncertain == c.DeviceCount &&
			c.StillExposed == exposed
		if got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
}

// sentinelResultValid is what a report says by itself. Done means verified, and after a
// restart that it needed.
func sentinelResultValid(r *sentinelv1.ReportResultRequest) bool {
	failed := r.State == sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_FAILED
	if failed != (r.FailureReason != sentinelv1.FailureReason_FAILURE_REASON_UNSPECIFIED) || r.RebootRequired && r.PreBootId == "" {
		return false
	}
	switch r.State {
	case sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_SUCCEEDED:
		return r.Verification.GetOutcome() == sentinelv1.OperationVerificationOutcome_OPERATION_VERIFICATION_OUTCOME_PASSED &&
			(!r.RebootRequired || r.PostBootId != "" && r.PostBootId != r.PreBootId)
	case sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_UNSPECIFIED,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_QUEUED,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_CLAIMED,
		sentinelv1.DeviceOperationState_DEVICE_OPERATION_STATE_CANCELLED:
		return false
	}
	return true
}

func TestSentinelResults(t *testing.T) {
	for _, v := range loadSentinelVectors(t).Results {
		if got := sentinelResultValid(sentinelRead[*sentinelv1.ReportResultRequest](t, v.Body)); got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
}

// TestSentinelLocalSignInState checks that a device that doesn't say who is signed in never
// reads as one with nobody there, also if it lists no sessions.
func TestSentinelLocalSignInState(t *testing.T) {
	values := sentinelv1.LocalSignInState(0).Descriptor().Values()
	var names []string
	for i := range values.Len() {
		if n := values.Get(i).Number(); int(n) != i {
			t.Errorf("%s is %d, want %d", values.Get(i).Name(), n, i)
		}
		names = append(names, string(values.Get(i).Name()))
	}
	want := []string{
		"LOCAL_SIGN_IN_STATE_UNSPECIFIED", "LOCAL_SIGN_IN_STATE_SIGNED_IN", "LOCAL_SIGN_IN_STATE_NOBODY",
		"LOCAL_SIGN_IN_STATE_UNKNOWN",
	}
	if !slices.Equal(names, want) {
		t.Errorf("LocalSignInState has %v, want %v", names, want)
	}
	facts := sentinelRead[*sentinelv1.DeviceFacts](t, json.RawMessage(`{"hostname":"web-1"}`))
	if s := facts.GetLocalSignInState(); s != sentinelv1.LocalSignInState_LOCAL_SIGN_IN_STATE_UNSPECIFIED {
		t.Errorf("facts: %v", s)
	}
	device := sentinelRead[*sentinelv1.Device](t, json.RawMessage(`{"device_id":"dev_1"}`))
	if s := device.GetLocalSignInState(); s != sentinelv1.LocalSignInState_LOCAL_SIGN_IN_STATE_UNSPECIFIED {
		t.Errorf("device: %v", s)
	}
}

// TestSentinelUpdateCurrency checks that an app that says nothing isn't up to date, on an
// enrolled device and on any other.
func TestSentinelUpdateCurrency(t *testing.T) {
	values := sentinelv1.UpdateCurrency(0).Descriptor().Values()
	var names []string
	for i := range values.Len() {
		names = append(names, string(values.Get(i).Name()))
	}
	want := []string{"UPDATE_CURRENCY_UNSPECIFIED", "UPDATE_CURRENCY_UP_TO_DATE", "UPDATE_CURRENCY_UPDATE_AVAILABLE"}
	if !slices.Equal(names, want) || values.Get(0).Number() != 0 {
		t.Errorf("UpdateCurrency has %v, want %v", names, want)
	}
	client := sentinelRead[*sentinelv1.ScopeClientInfo](t, json.RawMessage(`{"scope_client_version":"0.81.0"}`))
	if c := client.GetScopeVersionCurrency(); c != sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UNSPECIFIED {
		t.Errorf("enrolled: %v", c)
	}
	report := sentinelRead[*sentinelv1.ReportConnectedClientRequest](t, json.RawMessage(`{"client_version":"0.81.0"}`))
	if c := report.GetVersionCurrency(); c != sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UNSPECIFIED {
		t.Errorf("connected: %v", c)
	}
	if report.InstallChannel != nil || report.VersionCheckedAt != nil || client.ScopeInstallChannel != nil || client.ScopeVersionCheckedAt != nil {
		t.Error("an absent field is there")
	}
}

// TestSentinelConnectedClientIsReported checks that a ConnectedClient is the report, and
// only the user and the time from Sentinel. Only the enrollment binding isn't shown.
func TestSentinelConnectedClientIsReported(t *testing.T) {
	report := (&sentinelv1.ReportConnectedClientRequest{}).ProtoReflect().Descriptor().Fields()
	client := (&sentinelv1.ConnectedClient{}).ProtoReflect().Descriptor().Fields()
	var added []string
	for i := range client.Len() {
		if f := client.Get(i); report.ByName(f.Name()) == nil {
			added = append(added, string(f.Name()))
		}
	}
	if want := []string{"user_id", "last_seen_at"}; !slices.Equal(added, want) {
		t.Errorf("Sentinel adds %v, want %v", added, want)
	}
	var hidden []string
	for i := range report.Len() {
		if f := report.Get(i); client.ByName(f.Name()) == nil {
			hidden = append(hidden, string(f.Name()))
		}
	}
	if want := []string{"enrollment_binding"}; !slices.Equal(hidden, want) {
		t.Errorf("a client leaves out %v, want %v", hidden, want)
	}
}

// TestSentinelEnrollmentBindingIsWriteOnly checks that only the two requests have a binding,
// marked for redaction, and that no other message reaches one.
func TestSentinelEnrollmentBindingIsWriteOnly(t *testing.T) {
	carriers := map[protoreflect.FullName]bool{
		"workfort.sentinel.v1.ReportConnectedClientRequest.enrollment_binding": true,
		"workfort.sentinel.v1.DeviceFacts.enrollment_bindings":                 true,
	}
	mayReach := map[protoreflect.Name]bool{"ReportConnectedClientRequest": true, "DeviceFacts": true, "CheckInRequest": true}
	found := 0
	var reaches func(m protoreflect.MessageDescriptor, seen map[protoreflect.FullName]bool) bool
	reaches = func(m protoreflect.MessageDescriptor, seen map[protoreflect.FullName]bool) bool {
		if seen[m.FullName()] {
			return false
		}
		seen[m.FullName()] = true
		for i := range m.Fields().Len() {
			f := m.Fields().Get(i)
			if strings.Contains(string(f.Name()), "enrollment_binding") || f.Message() != nil && reaches(f.Message(), seen) {
				return true
			}
		}
		return false
	}
	for _, file := range sentinelFiles() {
		for i := range file.Messages().Len() {
			m := file.Messages().Get(i)
			for j := range m.Fields().Len() {
				f := m.Fields().Get(j)
				if !strings.Contains(string(f.Name()), "enrollment_binding") {
					continue
				}
				found++
				if !carriers[f.FullName()] {
					t.Errorf("%s must not be there", f.FullName())
				}
				if opts, _ := f.Options().(*descriptorpb.FieldOptions); !opts.GetDebugRedact() {
					t.Errorf("%s isn't debug_redact", f.FullName())
				}
			}
			if got := reaches(m, map[protoreflect.FullName]bool{}); got != mayReach[m.Name()] {
				t.Errorf("%s reaches a binding: %v, want %v", m.FullName(), got, mayReach[m.Name()])
			}
		}
	}
	if found != len(carriers) {
		t.Errorf("%d fields have a binding, want %d", found, len(carriers))
	}
}

var sentinelBindingFormat = regexp.MustCompile(`^[A-Za-z0-9_-]{22,64}$`)

func sentinelReportValid(r *sentinelv1.ReportConnectedClientRequest) bool {
	if r.LatestKnownVersion != nil && (*r.LatestKnownVersion == "" || r.VersionCheckedAt == nil) {
		return false
	}
	if utf8.RuneCountInString(r.ClientName) > 200 || strings.ContainsFunc(r.ClientName, unicode.IsControl) {
		return false
	}
	b := r.EnrollmentBinding
	return b == nil || sentinelBindingFormat.MatchString(*b) && *b != r.ClientId
}

func TestSentinelClientReports(t *testing.T) {
	for _, v := range loadSentinelVectors(t).ClientReports {
		r := &sentinelv1.ReportConnectedClientRequest{}
		if err := protojson.Unmarshal(v.Body, r); err != nil {
			t.Fatalf("%s: %v", v.ID, err)
		}
		if got := sentinelReportValid(r); got != v.Valid {
			t.Errorf("%s: valid is %v, want %v", v.ID, got, v.Valid)
		}
	}
}

// sentinelVersion reads a version like 0.82.0. All in the vectors can be compared.
func sentinelVersion(t *testing.T, s string) []int {
	t.Helper()
	var out []int
	for p := range strings.SplitSeq(s, ".") {
		n, err := strconv.Atoi(p)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, n)
	}
	return out
}

// TestSentinelClientLists checks which clients a list has, their order, and that the summary
// is about exactly these.
func TestSentinelClientLists(t *testing.T) {
	type client struct {
		user string
		*sentinelv1.ReportConnectedClientRequest
	}
	rank := map[sentinelv1.UpdateCurrency]int{
		sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UPDATE_AVAILABLE: 0,
		sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UNSPECIFIED:      1,
		sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UP_TO_DATE:       2,
	}
	vectors := loadSentinelVectors(t)
	for _, v := range vectors.ClientLists {
		t.Run(v.ID, func(t *testing.T) {
			bindings := map[string]bool{}
			for _, d := range v.Devices {
				facts := sentinelRead[*sentinelv1.DeviceFacts](t, d.Facts)
				if d.State == "DEVICE_STATE_RELEASE_PENDING" || d.State == "DEVICE_STATE_RELEASED" || d.FactsGeneration != d.EnrollmentGeneration {
					continue
				}
				for _, b := range facts.EnrollmentBindings {
					bindings[b] = true
				}
			}
			var list []client
			summary := &sentinelv1.ConnectedClientSummary{}
			for _, c := range vectors.ConnectedClients {
				r := sentinelRead[*sentinelv1.ReportConnectedClientRequest](t, c.Report)
				phone := r.ClientPlatform == "android"
				if !v.ReadsAll && c.UserID != "usr_1" || v.UserID != "" && c.UserID != v.UserID ||
					!phone && r.EnrollmentBinding != nil && bindings[*r.EnrollmentBinding] {
					continue
				}
				list = append(list, client{c.UserID, r})
				if phone {
					summary.Phones++
				} else {
					summary.Computers++
				}
				switch r.VersionCurrency {
				case sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UPDATE_AVAILABLE:
					summary.UpdatesAvailable++
				case sentinelv1.UpdateCurrency_UPDATE_CURRENCY_UNSPECIFIED:
					summary.Unknown++
				}
				if l := r.LatestKnownVersion; l != nil && (summary.NewestKnownVersion == nil ||
					slices.Compare(sentinelVersion(t, *l), sentinelVersion(t, *summary.NewestKnownVersion)) > 0) {
					summary.NewestKnownVersion = l
				}
			}
			slices.SortFunc(list, func(a, b client) int {
				return cmp.Or(cmp.Compare(rank[a.VersionCurrency], rank[b.VersionCurrency]),
					cmp.Compare(a.user, b.user), cmp.Compare(a.ClientId, b.ClientId))
			})
			var got []string
			for _, c := range list {
				got = append(got, c.user+"/"+c.ClientId)
			}
			if !slices.Equal(got, v.Clients) {
				t.Errorf("clients %v, want %v", got, v.Clients)
			}
			if want := sentinelRead[*sentinelv1.ConnectedClientSummary](t, v.Summary); !proto.Equal(summary, want) {
				t.Errorf("summary %v, want %v", summary, want)
			}
		})
	}
}

// sentinelPins are the pins after the request, or nil if it is refused. Without a request the
// user never set any.
func sentinelPins(classes, now []string, r *sentinelv1.SetDeviceClassPinsRequest) *sentinelv1.DeviceClassPins {
	if r == nil || r.ResetToDefault {
		if len(r.GetClassIds()) > 0 {
			return nil
		}
		return &sentinelv1.DeviceClassPins{ClassIds: now[:min(3, len(now))]}
	}
	for i, id := range r.ClassIds {
		if !slices.Contains(classes, id) || slices.Contains(r.ClassIds[:i], id) {
			return nil
		}
	}
	pins := &sentinelv1.DeviceClassPins{Customized: true}
	for _, id := range now {
		if slices.Contains(r.ClassIds, id) {
			pins.ClassIds = append(pins.ClassIds, id)
		}
	}
	return pins
}

func TestSentinelClassPins(t *testing.T) {
	for _, v := range loadSentinelVectors(t).ClassPins {
		t.Run(v.ID, func(t *testing.T) {
			var r *sentinelv1.SetDeviceClassPinsRequest
			if v.Request != nil {
				r = &sentinelv1.SetDeviceClassPinsRequest{}
				if err := protojson.Unmarshal(v.Request, r); err != nil {
					t.Fatal(err)
				}
			}
			now := v.ClassesNow
			if now == nil {
				now = v.Classes
			}
			got := sentinelPins(v.Classes, now, r)
			if v.Pins == nil {
				if got != nil {
					t.Errorf("got %v, want a refusal", got)
				}
				return
			}
			if want := sentinelRead[*sentinelv1.DeviceClassPins](t, v.Pins); got == nil || !proto.Equal(got, want) {
				t.Errorf("got %v, want %v", got, want)
			}
		})
	}
}
