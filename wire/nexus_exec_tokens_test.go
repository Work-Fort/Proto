package wire_test

import (
	"encoding/json"
	"net/http"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type execTokenVM struct {
	Creator string `json:"creator"`
	Owner   string `json:"owner"`
	RunsAs  string `json:"runs_as"`
}

type execTokenCaller struct {
	ID            string `json:"id"`
	Authenticated bool   `json:"authenticated"`
	// The owners whose VMs each right covers.
	Rights map[string][]string `json:"rights"`
}

type execTokenState struct {
	VMID  string `json:"vm_id"`
	State string `json:"state"`
}

type execTokenVectors struct {
	DefaultTTLSec int32 `json:"default_ttl_sec"`
	Creates       []struct {
		ID      string          `json:"id"`
		Path    string          `json:"path"`
		Body    json.RawMessage `json:"body"`
		Written json.RawMessage `json:"written"`
		Status  int             `json:"status"`
		Answer  json.RawMessage `json:"answer"`
	} `json:"creates"`
	Replays []struct {
		ID     string          `json:"id"`
		First  json.RawMessage `json:"first"`
		Again  json.RawMessage `json:"again"`
		Status int             `json:"status"`
		Answer json.RawMessage `json:"answer"`
	} `json:"replays"`
	Mints []struct {
		ID             string          `json:"id"`
		Body           json.RawMessage `json:"body"`
		Written        json.RawMessage `json:"written"`
		VMRemainingSec *int32          `json:"vm_remaining_sec"`
		Status         int             `json:"status"`
		LifetimeSec    int32           `json:"lifetime_sec"`
	} `json:"mints"`
	Routes []struct {
		ID          string          `json:"id"`
		Method      string          `json:"method"`
		Path        string          `json:"path"`
		RequestType string          `json:"request_type"`
		Request     json.RawMessage `json:"request"`
		Status      int             `json:"status"`
		AnswerType  string          `json:"answer_type"`
		Answer      json.RawMessage `json:"answer"`
	} `json:"routes"`
	Deadlines []struct {
		ID              string          `json:"id"`
		MaxDurationSec  *int32          `json:"max_duration_sec"`
		StartedAtSec    *int32          `json:"started_at_sec"`
		MintAtSec       int32           `json:"mint_at_sec"`
		Body            json.RawMessage `json:"body"`
		Status          int             `json:"status"`
		ExpiresAtSec    int32           `json:"expires_at_sec"`
		FirstStartAtSec *int32          `json:"first_start_at_sec"`
	} `json:"deadlines"`
	AuthorityVM execTokenVM `json:"authority_vm"`
	Authority   []struct {
		ID        string          `json:"id"`
		VM        *execTokenVM    `json:"vm"`
		Caller    execTokenCaller `json:"caller"`
		Mint      bool            `json:"mint"`
		RevokeOne bool            `json:"revoke_one"`
		RevokeAll bool            `json:"revoke_all"`
	} `json:"authority"`
	Tokens    map[string]execTokenState `json:"tokens"`
	Presented []struct {
		ID            string `json:"id"`
		Method        string `json:"method"`
		Path          string `json:"path"`
		Authorization string `json:"authorization"`
		OtherRights   bool   `json:"other_rights"`
		Status        int    `json:"status"`
	} `json:"presented"`
	Scope []struct {
		Method  string `json:"method"`
		Path    string `json:"path"`
		Allowed bool   `json:"allowed"`
	} `json:"scope"`
	Sequences []struct {
		ID    string `json:"id"`
		Steps []struct {
			Mint      string `json:"mint"`
			Revoke    string `json:"revoke"`
			RevokeAll bool   `json:"revoke_all"`
			Event     string `json:"event"`
		} `json:"steps"`
		Active []string `json:"active"`
	} `json:"sequences"`
	AbsentFields []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"absent_fields"`
}

func loadExecTokenVectors(t *testing.T) execTokenVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_exec_tokens.json")
	if err != nil {
		t.Fatal(err)
	}
	var v execTokenVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if v.DefaultTTLSec == 0 || len(v.Creates) == 0 || len(v.Replays) == 0 || len(v.Mints) == 0 || len(v.Routes) == 0 ||
		len(v.Deadlines) == 0 || len(v.Authority) == 0 || len(v.Tokens) == 0 || len(v.Presented) == 0 || len(v.Scope) == 0 || len(v.Sequences) == 0 || len(v.AbsentFields) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// readExecToken reads body into m and checks that it is written as written, or
// as body when that is nil.
func readExecToken(t *testing.T, m proto.Message, body, written json.RawMessage) {
	t.Helper()
	if written == nil {
		written = body
	}
	want := decodeStrict(t, string(m.ProtoReflect().Descriptor().FullName()), written)
	checkBinary(t, want)
	if err := wire.Unmarshal(body, m); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, want) {
		t.Errorf("got %v, want %v", m, want)
	}
}

// createWithExecTokenStatus is the answer to a create by a caller that may mint,
// as vm_api.proto documents it.
func createWithExecTokenStatus(path string, req *nexusv1.CreateVmRequest) int {
	ttl := req.ExecTokenTtlSec
	switch {
	case path != "/v1/keyed/vms" && (req.GetExecToken() || ttl != nil),
		ttl != nil && (!req.GetExecToken() || *ttl <= 0):
		return http.StatusBadRequest
	}
	return http.StatusCreated
}

func TestExecTokenCreates(t *testing.T) {
	for _, v := range loadExecTokenVectors(t).Creates {
		t.Run(v.ID, func(t *testing.T) {
			req := &nexusv1.CreateVmRequest{}
			readExecToken(t, req, v.Body, v.Written)
			if got := createWithExecTokenStatus(v.Path, req); got != v.Status {
				t.Errorf("status %d, want %d", got, v.Status)
			}
			if (v.Answer != nil) != (v.Status == http.StatusCreated) {
				t.Fatalf("status %d with answer %s", v.Status, v.Answer)
			}
			if v.Answer == nil {
				return
			}
			if v.Path != "/v1/keyed/vms" {
				readExecToken(t, &nexusv1.Vm{}, v.Answer, nil)
				return
			}
			answer := &nexusv1.CreateVmResponse{}
			readExecToken(t, answer, v.Answer, nil)
			grant := answer.GetExecToken()
			if (grant != nil) != req.GetExecToken() {
				t.Fatalf("exec_token %v, asked for %v", grant, req.GetExecToken())
			}
			if grant != nil && (grant.GetVmId() != answer.GetVm().GetId() || grant.GetId() == "" || grant.GetToken() == "" || grant.GetExpiresAt() == "") {
				t.Errorf("incomplete grant for %s", grant.GetVmId())
			}
		})
	}
}

func TestExecTokenReplays(t *testing.T) {
	v := loadExecTokenVectors(t)
	created := map[bool]*nexusv1.CreateVmResponse{}
	for _, c := range v.Creates {
		if c.Path == "/v1/keyed/vms" && c.Answer != nil {
			m := &nexusv1.CreateVmResponse{}
			readExecToken(t, m, c.Answer, nil)
			created[m.ExecToken != nil] = m
		}
	}
	for _, v := range v.Replays {
		t.Run(v.ID, func(t *testing.T) {
			first, again := &nexusv1.CreateVmRequest{}, &nexusv1.CreateVmRequest{}
			readExecToken(t, first, v.First, nil)
			readExecToken(t, again, v.Again, nil)
			// Presence of the TTL is part of proto.Equal.
			want := http.StatusConflict
			if proto.Equal(first, again) {
				want = http.StatusCreated
			}
			if v.Status != want {
				t.Errorf("status %d, want %d", v.Status, want)
			}
			if v.Status != http.StatusCreated {
				return
			}
			answer := &nexusv1.CreateVmResponse{}
			readExecToken(t, answer, v.Answer, nil)
			if answer.ExecToken != nil {
				t.Error("a replay has a token")
			}
			original := created[first.GetExecToken()]
			if !proto.Equal(answer.GetVm(), original.GetVm()) || answer.GetRevision() != original.GetRevision() {
				t.Errorf("got %v, want the VM and revision of %v", answer, original.GetVm())
			}
		})
	}
}

func TestExecTokenMints(t *testing.T) {
	v := loadExecTokenVectors(t)
	for _, m := range v.Mints {
		t.Run(m.ID, func(t *testing.T) {
			req := &nexusv1.CreateExecTokenRequest{}
			readExecToken(t, req, m.Body, m.Written)
			status, lifetime := http.StatusCreated, v.DefaultTTLSec
			if m.VMRemainingSec != nil {
				lifetime = *m.VMRemainingSec
			}
			if req.TtlSec != nil {
				ttl := *req.TtlSec
				if ttl <= 0 {
					status, lifetime = http.StatusBadRequest, 0
				} else if m.VMRemainingSec == nil || ttl < lifetime {
					lifetime = ttl
				}
			}
			if status != m.Status || lifetime != m.LifetimeSec {
				t.Errorf("status %d, lifetime %d; want %d, %d", status, lifetime, m.Status, m.LifetimeSec)
			}
		})
	}
}

// TestExecTokenTTLPresence checks that a writer keeps a 0 distinct from absent.
func TestExecTokenTTLPresence(t *testing.T) {
	for want, m := range map[string]proto.Message{
		`{}`:                       &nexusv1.CreateExecTokenRequest{},
		`{"ttl_sec":0}`:            &nexusv1.CreateExecTokenRequest{TtlSec: proto.Int32(0)},
		`{"exec_token_ttl_sec":0}`: &nexusv1.CreateVmRequest{ExecTokenTtlSec: proto.Int32(0)},
	} {
		got, err := wire.Marshal(m)
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != want {
			t.Errorf("got %s, want %s", got, want)
		}
	}
}

func TestExecTokenRoutes(t *testing.T) {
	mint := regexp.MustCompile(`^/v1/vms/[^/]+/exec-tokens$`)
	revoke := regexp.MustCompile(`^/v1/vms/[^/]+/exec-tokens(/[^/]+)?$`)
	for _, v := range loadExecTokenVectors(t).Routes {
		t.Run(v.ID, func(t *testing.T) {
			switch v.Method {
			case http.MethodPost:
				if !mint.MatchString(v.Path) || v.Status != http.StatusCreated {
					t.Errorf("%s answers %d", v.Path, v.Status)
				}
				if v.RequestType != "workfort.nexus.v1.CreateExecTokenRequest" || v.AnswerType != "workfort.nexus.v1.ExecTokenGrant" {
					t.Errorf("%s -> %s", v.RequestType, v.AnswerType)
				}
				checkBinary(t, decodeStrict(t, v.RequestType, v.Request))
				checkBinary(t, decodeStrict(t, v.AnswerType, v.Answer))
			case http.MethodDelete:
				if !revoke.MatchString(v.Path) || v.Status != http.StatusNoContent {
					t.Errorf("%s answers %d", v.Path, v.Status)
				}
				if v.Request != nil || v.Answer != nil {
					t.Error("a revoke has no body")
				}
			default:
				t.Errorf("unexpected method %s", v.Method)
			}
		})
	}
}

// TestExecTokenDeadlines checks that a lifetime starts at the mint, ends at the
// VM's deadline at the latest, and isn't moved by the first start.
func TestExecTokenDeadlines(t *testing.T) {
	v := loadExecTokenVectors(t)
	for _, d := range v.Deadlines {
		t.Run(d.ID, func(t *testing.T) {
			req := &nexusv1.CreateExecTokenRequest{}
			readExecToken(t, req, d.Body, nil)
			ttl := v.DefaultTTLSec
			if req.TtlSec != nil {
				ttl = *req.TtlSec
			}
			status, expires := http.StatusCreated, d.MintAtSec+ttl
			if d.MaxDurationSec != nil {
				from := d.MintAtSec
				if d.StartedAtSec != nil {
					from = *d.StartedAtSec
				}
				deadline := from + *d.MaxDurationSec
				if req.TtlSec == nil || expires > deadline {
					expires = deadline
				}
				if deadline <= d.MintAtSec {
					status, expires = http.StatusConflict, 0
				}
			}
			if status != d.Status || expires != d.ExpiresAtSec {
				t.Errorf("status %d, expires at %d; want %d, %d", status, expires, d.Status, d.ExpiresAtSec)
			}
			if d.FirstStartAtSec != nil && d.MaxDurationSec != nil && d.ExpiresAtSec >= *d.FirstStartAtSec+*d.MaxDurationSec {
				t.Error("the first start extended the token")
			}
		})
	}
}

// mayManageExecTokens is the rule for the creator in vm_api.proto; minting needs
// vm:launch and vm:exec, revoking only vm:launch.
func mayManageExecTokens(vm execTokenVM, c execTokenCaller, rights ...string) bool {
	if !c.Authenticated || c.ID != vm.Creator || c.ID == vm.RunsAs {
		return false
	}
	for _, r := range rights {
		if !slices.Contains(c.Rights[r], vm.Owner) {
			return false
		}
	}
	return true
}

func TestExecTokenAuthority(t *testing.T) {
	vectors := loadExecTokenVectors(t)
	for _, v := range vectors.Authority {
		t.Run(v.ID, func(t *testing.T) {
			vm := vectors.AuthorityVM
			if v.VM != nil {
				vm = *v.VM
			}
			if want := mayManageExecTokens(vm, v.Caller, "vm:launch", "vm:exec"); v.Mint != want {
				t.Errorf("mint %v, want %v", v.Mint, want)
			}
			want := mayManageExecTokens(vm, v.Caller, "vm:launch")
			if v.RevokeOne != want || v.RevokeAll != want {
				t.Errorf("revoke one %v, all %v; want %v", v.RevokeOne, v.RevokeAll, want)
			}
		})
	}
}

// presentExecToken is the status of a call, as vm_api.proto documents it. An exec
// token decides alone, also one that isn't sent as a Bearer token; only a call
// without one may use other rights.
func presentExecToken(tokens map[string]execTokenState, method, path, authorization string, otherRights bool) int {
	ok := http.StatusOK
	if method == http.MethodGet {
		ok = http.StatusSwitchingProtocols
	}
	// Without a scheme the whole value is the credential.
	token := authorization[strings.LastIndex(authorization, " ")+1:]
	if !strings.HasPrefix(token, "nxe_") {
		if otherRights {
			return ok
		}
		return http.StatusUnauthorized
	}
	known := tokens[token]
	if authorization != "Bearer "+token || known.State != "active" {
		return http.StatusUnauthorized
	}
	vm := "/v1/vms/" + known.VMID
	switch method + " " + path {
	case "POST " + vm + "/exec", "POST " + vm + "/exec/stream", "GET " + vm + "/exec/stream":
		return ok
	}
	return http.StatusForbidden
}

func TestExecTokenPresented(t *testing.T) {
	vectors := loadExecTokenVectors(t)
	for _, v := range vectors.Presented {
		t.Run(v.ID, func(t *testing.T) {
			if got := presentExecToken(vectors.Tokens, v.Method, v.Path, v.Authorization, v.OtherRights); got != v.Status {
				t.Errorf("status %d, want %d", got, v.Status)
			}
		})
	}
}

// TestExecTokenPrefix checks that every token in the vectors has the reserved
// prefix.
func TestExecTokenPrefix(t *testing.T) {
	v := loadExecTokenVectors(t)
	var tokens []string
	for token := range v.Tokens {
		tokens = append(tokens, token)
	}
	for _, c := range v.Creates {
		if c.Path == "/v1/keyed/vms" && c.Answer != nil {
			m := &nexusv1.CreateVmResponse{}
			readExecToken(t, m, c.Answer, nil)
			if m.ExecToken != nil {
				tokens = append(tokens, m.ExecToken.GetToken())
			}
		}
	}
	for _, r := range v.Routes {
		if r.Answer != nil {
			m := &nexusv1.ExecTokenGrant{}
			readExecToken(t, m, r.Answer, nil)
			tokens = append(tokens, m.GetToken())
		}
	}
	for _, token := range tokens {
		if !strings.HasPrefix(token, "nxe_") {
			t.Errorf("%q has no nxe_ prefix", token)
		}
	}
}

func TestExecTokenScope(t *testing.T) {
	routes := []string{"POST /v1/vms/vm-1/exec", "POST /v1/vms/vm-1/exec/stream", "GET /v1/vms/vm-1/exec/stream"}
	vectors := loadExecTokenVectors(t)
	allowed := 0
	for _, v := range vectors.Scope {
		call := v.Method + " " + v.Path
		if v.Allowed != slices.Contains(routes, call) {
			t.Errorf("%s: allowed %v", call, v.Allowed)
		}
		status := presentExecToken(vectors.Tokens, v.Method, v.Path, "Bearer nxe_example-valid", true)
		if v.Allowed == (status == http.StatusForbidden) {
			t.Errorf("%s: allowed %v, status %d", call, v.Allowed, status)
		}
		if v.Allowed {
			allowed++
		}
	}
	if allowed != len(routes) {
		t.Errorf("%d calls allowed, want %d", allowed, len(routes))
	}
}

func TestExecTokenSequences(t *testing.T) {
	// Every exit of the VM's process ends the tokens of that run.
	ends := []string{"stop", "crash", "daemon_restart_run_lost", "delete", "owner_changed"}
	keeps := []string{"start", "auto_restart", "daemon_restart"}
	for _, v := range loadExecTokenVectors(t).Sequences {
		t.Run(v.ID, func(t *testing.T) {
			active := []string{}
			for _, s := range v.Steps {
				switch {
				case s.Mint != "":
					active = append(active, s.Mint)
				case s.Revoke != "":
					active = slices.DeleteFunc(active, func(id string) bool { return id == s.Revoke })
				case s.RevokeAll, slices.Contains(ends, s.Event):
					active = []string{}
				case slices.Contains(keeps, s.Event):
				default:
					t.Fatalf("unexpected step %+v", s)
				}
			}
			if !slices.Equal(active, v.Active) {
				t.Errorf("active %v, want %v", active, v.Active)
			}
		})
	}
}

func TestExecTokenAbsentFields(t *testing.T) {
	for _, v := range loadExecTokenVectors(t).AbsentFields {
		t.Run(v.ID, func(t *testing.T) {
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(v.Type))
			if err != nil {
				t.Fatal(err)
			}
			if err := protojson.Unmarshal(v.Body, mt.New().Interface()); err == nil {
				t.Errorf("%s has the field", v.Type)
			}
		})
	}
}

// TestExecTokenOnlyInGrant checks that the grant is reachable only from the
// keyed answer, and that the token is marked for redaction.
func TestExecTokenOnlyInGrant(t *testing.T) {
	grant := (&nexusv1.ExecTokenGrant{}).ProtoReflect().Descriptor()
	opts, _ := grant.Fields().ByName("token").Options().(*descriptorpb.FieldOptions)
	if !opts.GetDebugRedact() {
		t.Error("ExecTokenGrant.token isn't debug_redact")
	}
	var users []string
	protoregistry.GlobalTypes.RangeMessages(func(mt protoreflect.MessageType) bool {
		fields := mt.Descriptor().Fields()
		for i := range fields.Len() {
			if m := fields.Get(i).Message(); m != nil && m.FullName() == grant.FullName() {
				users = append(users, string(fields.Get(i).FullName()))
			}
		}
		return true
	})
	if want := []string{"workfort.nexus.v1.CreateVmResponse.exec_token"}; !slices.Equal(users, want) {
		t.Errorf("used by %v, want %v", users, want)
	}
}
