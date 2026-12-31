package wire_test

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	"github.com/Work-Fort/Proto/wire"
)

type envError struct {
	Reason string `json:"reason"`
	Name   string `json:"name"`
}

func (e *envError) Error() string { return strings.TrimSpace(e.Reason + " " + e.Name) }

type envAudit struct {
	Action  string   `json:"action"`
	Runtime string   `json:"runtime"`
	Names   []string `json:"names"`
}

type settingsStep struct {
	Do       string          `json:"do"`
	Setting  json.RawMessage `json:"setting"`
	OK       bool            `json:"ok"`
	Imported bool            `json:"imported"`
	Runtime  string          `json:"runtime"`
	Body     json.RawMessage `json:"body"`
	Status   int             `json:"status"`
	Answer   json.RawMessage `json:"answer"`
	Error    *envError       `json:"error"`
	Audit    *envAudit       `json:"audit"`
}

type settingsSequence struct {
	ID    string         `json:"id"`
	Steps []settingsStep `json:"steps"`
}

type hiveSettingsVectors struct {
	DeviceGrants struct {
		Lists []struct {
			ID     string            `json:"id"`
			Stored []json.RawMessage `json:"stored"`
			Body   json.RawMessage   `json:"body"`
		} `json:"lists"`
		Callers []struct {
			ID         string `json:"id"`
			AuthMethod string `json:"auth_method"`
			Subject    string `json:"subject"`
			Status     int    `json:"status"`
		} `json:"callers"`
	} `json:"device_grants"`
	RuntimeEnv struct {
		Names []struct {
			Name   string `json:"name"`
			Result string `json:"result"`
		} `json:"names"`
		Lookups []struct {
			ID      string            `json:"id"`
			Stored  []json.RawMessage `json:"stored"`
			Runtime string            `json:"runtime"`
			Env     map[string]string `json:"env"`
		} `json:"lookups"`
		Sequences []settingsSequence `json:"sequences"`
	} `json:"runtime_env"`
	Keepers struct {
		Sequences []settingsSequence `json:"sequences"`
	} `json:"keepers"`
	Access []struct {
		ID     string `json:"id"`
		Route  string `json:"route"`
		Grants []struct {
			Capability string `json:"capability"`
			Scope      string `json:"scope"`
		} `json:"grants"`
		Status int `json:"status"`
	} `json:"access"`
}

func loadHiveSettingsVectors(t *testing.T) hiveSettingsVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/hive_device_grants_and_runtime_settings.json")
	if err != nil {
		t.Fatal(err)
	}
	var v hiveSettingsVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"lists": len(v.DeviceGrants.Lists), "callers": len(v.DeviceGrants.Callers), "names": len(v.RuntimeEnv.Names),
		"lookups": len(v.RuntimeEnv.Lookups), "env sequences": len(v.RuntimeEnv.Sequences),
		"keeper sequences": len(v.Keepers.Sequences), "access": len(v.Access),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

func TestHiveDeviceGrantsList(t *testing.T) {
	v := loadHiveSettingsVectors(t).DeviceGrants
	for _, c := range v.Lists {
		t.Run(c.ID, func(t *testing.T) {
			got := &hivev1.ListDeviceGrantsResponse{}
			for _, raw := range c.Stored {
				if d := decodeStrict(t, "workfort.hive.v1.DeviceGrants", raw).(*hivev1.DeviceGrants); len(d.Grants) > 0 {
					got.Devices = append(got.Devices, d)
				}
			}
			slices.SortFunc(got.Devices, func(a, b *hivev1.DeviceGrants) int {
				if n := strings.Compare(a.Kind, b.Kind); n != 0 {
					return n
				}
				return strings.Compare(a.Serial, b.Serial)
			})
			want := decodeStrict(t, "workfort.hive.v1.ListDeviceGrantsResponse", c.Body)
			checkBinary(t, want)
			if !proto.Equal(got, want) {
				t.Errorf("got %v\nwant %v", got, want)
			}
		})
	}
	for _, c := range v.Callers {
		if allowed := c.AuthMethod == "oidc" && c.Subject != ""; allowed != (c.Status == http.StatusOK) {
			t.Errorf("%s: status %d", c.ID, c.Status)
		}
	}
}

var envNameForm = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]{0,127}$`)

// checkEnvName applies the name rules of runtime_env.proto.
func checkEnvName(name string) string {
	if !envNameForm.MatchString(name) {
		return "invalid"
	}
	upper := strings.ToUpper(name)
	if upper == "ADJUTANT_AGENT_NAME" {
		return "reserved"
	}
	joined := strings.ReplaceAll(upper, "_", "")
	for _, s := range []string{"SECRET", "PASSWORD", "PASSWD", "PASSPHRASE", "CREDENTIAL", "APIKEY", "ACCESSKEY", "PRIVATEKEY"} {
		if strings.Contains(joined, s) {
			return "secret"
		}
	}
	words := strings.FieldsFunc(upper, func(r rune) bool { return r == '_' })
	for _, w := range words {
		if w == "PAT" || strings.HasSuffix(w, "TOKEN") {
			return "secret"
		}
	}
	if len(words) > 1 && words[len(words)-1] == "KEY" {
		return "secret"
	}
	return "ok"
}

func TestHiveRuntimeEnvNames(t *testing.T) {
	for _, c := range loadHiveSettingsVectors(t).RuntimeEnv.Names {
		if got := checkEnvName(c.Name); got != c.Result {
			t.Errorf("%q is %s, want %s", c.Name, got, c.Result)
		}
	}
}

// envServer is a reference for the rules of runtime_env.proto.
type envServer struct {
	entries  map[string]map[string]string
	imported bool // the import is over
}

func normalizeRuntime(name string) (string, error) {
	name = strings.ToLower(strings.TrimSpace(name))
	if name == "" || strings.Contains(name, "/") {
		return "", &envError{Reason: "runtime"}
	}
	return name, nil
}

func checkEnv(env map[string]string) error {
	for _, name := range slices.Sorted(maps.Keys(env)) {
		switch reason := checkEnvName(name); reason {
		case "ok":
		case "invalid":
			return &envError{Reason: reason}
		default:
			return &envError{Reason: reason, Name: name}
		}
	}
	return nil
}

func (s *envServer) start(setting map[string]map[string]string) (bool, error) {
	if s.imported || len(setting) == 0 {
		return false, nil
	}
	entries := map[string]map[string]string{}
	for name, env := range setting {
		runtime, err := normalizeRuntime(name)
		if err != nil {
			return false, err
		}
		if _, ok := entries[runtime]; ok {
			return false, &envError{Reason: "runtime"}
		}
		if err := checkEnv(env); err != nil {
			return false, err
		}
		entries[runtime] = env
	}
	s.entries, s.imported = entries, true
	return true, nil
}

func (s *envServer) put(name string, body []byte) (*hivev1.RuntimeEnv, *envAudit, error) {
	runtime, err := normalizeRuntime(name)
	if err != nil {
		return nil, nil, err
	}
	// Strict, unlike wire.Unmarshal: an unknown field is refused.
	req := &hivev1.PutRuntimeEnvRequest{}
	if protojson.Unmarshal(body, req) != nil {
		return nil, nil, &envError{Reason: "body"}
	}
	if err := checkEnv(req.Env); err != nil {
		return nil, nil, err
	}
	s.entries[runtime], s.imported = req.Env, true
	return &hivev1.RuntimeEnv{Runtime: runtime, Env: req.Env},
		&envAudit{Action: "put", Runtime: runtime, Names: slices.Sorted(maps.Keys(req.Env))}, nil
}

func (s *envServer) delete(name string) (*envAudit, bool) {
	runtime, err := normalizeRuntime(name)
	if _, ok := s.entries[runtime]; err != nil || !ok {
		return nil, false
	}
	delete(s.entries, runtime)
	s.imported = true
	return &envAudit{Action: "delete", Runtime: runtime}, true
}

func (s *envServer) list() *hivev1.ListRuntimeEnvResponse {
	out := &hivev1.ListRuntimeEnvResponse{}
	for _, runtime := range slices.Sorted(maps.Keys(s.entries)) {
		out.Runtimes = append(out.Runtimes, &hivev1.RuntimeEnv{Runtime: runtime, Env: s.entries[runtime]})
	}
	return out
}

// lookup returns the variables of a VM of the runtime.
func (s *envServer) lookup(name string) (map[string]string, bool) {
	runtime, _ := normalizeRuntime(name)
	env, ok := s.entries[runtime]
	if !ok {
		env, ok = s.entries[map[string]string{
			"adjutant-openai": "adjutant-native", "adjutant-native": "adjutant-openai", "openai": "native", "native": "openai",
		}[runtime]]
	}
	return env, ok
}

func TestHiveRuntimeEnvLookups(t *testing.T) {
	for _, c := range loadHiveSettingsVectors(t).RuntimeEnv.Lookups {
		s := &envServer{entries: map[string]map[string]string{}}
		for _, raw := range c.Stored {
			e := decodeStrict(t, "workfort.hive.v1.RuntimeEnv", raw).(*hivev1.RuntimeEnv)
			s.entries[e.Runtime] = e.Env
		}
		env, ok := s.lookup(c.Runtime)
		if ok != (c.Env != nil) || !maps.Equal(env, c.Env) {
			t.Errorf("%s: got %v %v, want %v", c.ID, env, ok, c.Env)
		}
	}
}

// checkAnswer compares a message with its JSON and sends it through binary.
func checkAnswer(t *testing.T, got proto.Message, want json.RawMessage) {
	t.Helper()
	checkBinary(t, got)
	msg := decodeStrict(t, string(got.ProtoReflect().Descriptor().FullName()), want)
	if !proto.Equal(got, msg) {
		t.Errorf("got %v, want %s", got, want)
	}
}

func checkEnvStep(t *testing.T, s *envServer, step settingsStep) {
	t.Helper()
	var err error
	var audit *envAudit
	switch step.Do {
	case "start":
		var setting map[string]map[string]string
		if err := json.Unmarshal(step.Setting, &setting); err != nil {
			t.Fatal(err)
		}
		var imported bool
		imported, err = s.start(setting)
		if (err == nil) != step.OK || imported != step.Imported {
			t.Errorf("start: imported %v, error %v", imported, err)
		}
	case "put":
		var answer *hivev1.RuntimeEnv
		answer, audit, err = s.put(step.Runtime, step.Body)
		if (err == nil) != (step.Status == http.StatusOK) {
			t.Fatalf("put: %v, want status %d", err, step.Status)
		}
		if err == nil {
			checkAnswer(t, answer, step.Answer)
		}
	case "delete":
		var found bool
		audit, found = s.delete(step.Runtime)
		if found != (step.Status == http.StatusNoContent) {
			t.Errorf("delete: found %v, want status %d", found, step.Status)
		}
	case "list":
		checkAnswer(t, s.list(), step.Body)
	default:
		t.Fatalf("unknown step %q", step.Do)
	}
	var refused *envError
	errors.As(err, &refused)
	if !reflect.DeepEqual(refused, step.Error) {
		t.Errorf("error %+v, want %+v", refused, step.Error)
	}
	if (audit == nil) != (step.Audit == nil) || audit != nil &&
		(audit.Action != step.Audit.Action || audit.Runtime != step.Audit.Runtime || !slices.Equal(audit.Names, step.Audit.Names)) {
		t.Errorf("audit %+v, want %+v", audit, step.Audit)
	}
	// Every value in these vectors contains "example-value".
	if out := fmt.Sprintf("%+v %+v", step.Error, step.Audit); strings.Contains(out, "example-value") {
		t.Errorf("a value is in %s", out)
	}
}

func TestHiveRuntimeEnvSequences(t *testing.T) {
	for _, c := range loadHiveSettingsVectors(t).RuntimeEnv.Sequences {
		t.Run(c.ID, func(t *testing.T) {
			s := &envServer{entries: map[string]map[string]string{}}
			for i, step := range c.Steps {
				t.Run(fmt.Sprintf("%d-%s", i, step.Do), func(t *testing.T) { checkEnvStep(t, s, step) })
			}
		})
	}
}

// keeperServer is a reference for the rules of keeper_settings.proto.
type keeperServer struct {
	stored   *hivev1.KeeperSettings
	imported bool // the import is over
}

var principalForm = regexp.MustCompile(`^[\x21-\x7e]{1,256}$`)

func checkKeepers(names ...string) error {
	for _, name := range names {
		if name != "" && !principalForm.MatchString(name) {
			return errors.New("not a principal name")
		}
	}
	return nil
}

func (s *keeperServer) start(keeper, login string) (bool, error) {
	keeper, login = strings.TrimSpace(keeper), strings.TrimSpace(login)
	if s.imported || keeper == "" && login == "" {
		return false, nil
	}
	if err := checkKeepers(keeper, login); err != nil {
		return false, err
	}
	s.stored, s.imported = &hivev1.KeeperSettings{DefaultKeeper: keeper, DefaultLoginKeeper: login}, true
	return true, nil
}

func (s *keeperServer) put(body []byte) error {
	req := &hivev1.PutKeeperSettingsRequest{}
	if err := protojson.Unmarshal(body, req); err != nil {
		return err
	}
	if err := checkKeepers(req.GetDefaultKeeper(), req.GetDefaultLoginKeeper()); err != nil {
		return err
	}
	if req.DefaultKeeper != nil {
		s.stored.DefaultKeeper, s.imported = *req.DefaultKeeper, true
	}
	if req.DefaultLoginKeeper != nil {
		s.stored.DefaultLoginKeeper, s.imported = *req.DefaultLoginKeeper, true
	}
	return nil
}

func TestHiveKeeperSequences(t *testing.T) {
	for _, c := range loadHiveSettingsVectors(t).Keepers.Sequences {
		t.Run(c.ID, func(t *testing.T) {
			s := &keeperServer{stored: &hivev1.KeeperSettings{}}
			for i, step := range c.Steps {
				t.Run(fmt.Sprintf("%d-%s", i, step.Do), func(t *testing.T) {
					switch step.Do {
					case "start":
						var setting struct {
							DefaultKeeper      string `json:"default_keeper"`
							DefaultLoginKeeper string `json:"default_login_keeper"`
						}
						if err := json.Unmarshal(step.Setting, &setting); err != nil {
							t.Fatal(err)
						}
						imported, err := s.start(setting.DefaultKeeper, setting.DefaultLoginKeeper)
						if (err == nil) != step.OK || imported != step.Imported {
							t.Errorf("start: imported %v, error %v", imported, err)
						}
					case "put":
						if err := s.put(step.Body); (err == nil) != (step.Status == http.StatusOK) {
							t.Fatalf("put: %v, want status %d", err, step.Status)
						}
						if step.Status == http.StatusOK {
							checkAnswer(t, s.stored, step.Answer)
						}
					case "get":
						checkAnswer(t, s.stored, step.Body)
					default:
						t.Fatalf("unknown step %q", step.Do)
					}
				})
			}
		})
	}
}

// The wire helpers must keep an explicit empty keeper, which clears it.
func TestHiveKeeperClearIsWritten(t *testing.T) {
	raw, err := wire.Marshal(&hivev1.PutKeeperSettingsRequest{DefaultKeeper: proto.String("")})
	if err != nil {
		t.Fatal(err)
	}
	var compact bytes.Buffer
	if err := json.Compact(&compact, raw); err != nil || compact.String() != `{"default_keeper":""}` {
		t.Errorf("got %s (%v)", raw, err)
	}
}

func TestHiveSettingsAccess(t *testing.T) {
	// Any one of these is enough.
	need := map[string][]string{"/v1/runtime-env": {"agent:manage"}, "/v1/settings/keepers": {"policy:manage", "policy:admin"}}
	for _, c := range loadHiveSettingsVectors(t).Access {
		allowed := false
		for _, g := range c.Grants {
			allowed = allowed || slices.Contains(need[c.Route], g.Capability) && g.Scope == "global"
		}
		if need[c.Route] == nil || allowed != (c.Status == http.StatusOK) {
			t.Errorf("%s: status %d", c.ID, c.Status)
		}
	}
}
