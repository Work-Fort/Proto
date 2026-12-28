package wire_test

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"

	starportv1 "github.com/Work-Fort/Proto/gen/go/workfort/starport/v1"
	"github.com/Work-Fort/Proto/wire"
)

type starportRequest struct {
	ID         string          `json:"id"`
	Route      string          `json:"route"`
	Permission string          `json:"permission"`
	Type       string          `json:"type"`
	Body       json.RawMessage `json:"body"`
	Status     int             `json:"status"`
	Error      string          `json:"error"`
	Field      string          `json:"field"`
}

type starportRefusal struct {
	ID     string          `json:"id"`
	Base   string          `json:"base"`
	Path   []any           `json:"path"`
	Value  json.RawMessage `json:"value"`
	Status int             `json:"status"`
	Error  string          `json:"error"`
	Field  string          `json:"field"`
}

type starportCall struct {
	Grants               []string `json:"grants"`
	AuthorityUnavailable bool     `json:"authority_unavailable"`
	ProjectID            string   `json:"project_id"`
	InstallationID       string   `json:"installation_id"`
	Route                string   `json:"route"`
	IdempotencyKey       string   `json:"idempotency_key"`
	ExpectedGeneration   string   `json:"expected_generation"`
	Payload              string   `json:"payload"`
	Image                string   `json:"image"`
	Secrets              []string `json:"secrets"`
	starportAnswer
}

type starportAnswer struct {
	Status            int    `json:"status"`
	OperationID       string `json:"operation_id"`
	Generation        string `json:"generation"`
	Error             string `json:"error"`
	Field             string `json:"field"`
	CurrentGeneration string `json:"current_generation"`
}

// starportRoute is what an operator configured for a slot, or Pylon's route.
type starportRoute struct {
	ProjectID            string `json:"project_id"`
	InstallationID       string `json:"installation_id"`
	EndpointSource       string `json:"endpoint_source"`
	RouteID              string `json:"pylon_route_id"`
	EndpointID           string `json:"pylon_endpoint_id"`
	Host                 string `json:"host"`
	Revision             string `json:"revision"`
	AccessMode           string `json:"access_mode"`
	ForwardAuthorization bool   `json:"forward_authorization"`
	PreserveHost         bool   `json:"preserve_host"`
	Upstream             string `json:"upstream"`
}

type starportVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Requests      []starportRequest `json:"requests"`
	Refusals      []starportRefusal `json:"refusals"`
	RefusedBodies []starportRefusal `json:"refused_bodies"`
	Errors        []struct {
		Status int             `json:"status"`
		Body   json.RawMessage `json:"body"`
	} `json:"errors"`
	Approved struct {
		Images  []string `json:"images"`
		Secrets []string `json:"secrets"`
	} `json:"approved"`
	CallSequences []struct {
		ID    string         `json:"id"`
		Calls []starportCall `json:"calls"`
	} `json:"call_sequences"`
	Migrations []struct {
		ID       string          `json:"id"`
		Rollout  json.RawMessage `json:"rollout"`
		Recorded *struct {
			Migration json.RawMessage `json:"migration"`
			State     string          `json:"state"`
		} `json:"recorded"`
		Action string `json:"action"`
		Error  string `json:"error"`
	} `json:"migrations"`
	SecretRecovery []struct {
		ID                 string `json:"id"`
		DesiredState       string `json:"desired_state"`
		Generation         string `json:"generation"`
		DesiredRevisionID  string `json:"desired_revision_id"`
		UninstallRequested bool   `json:"uninstall_requested"`
		Missing            struct {
			Generation string `json:"generation"`
			RevisionID string `json:"revision_id"`
		} `json:"missing"`
		Access string `json:"access"`
		Action string `json:"action"`
	} `json:"secret_recovery"`
	IngressSlot      starportRoute `json:"ingress_slot"`
	IngressReadbacks []struct {
		ID               string          `json:"id"`
		Intent           json.RawMessage `json:"intent"`
		Route            *starportRoute  `json:"route"`
		PylonUnavailable bool            `json:"pylon_unavailable"`
		Binding          json.RawMessage `json:"binding"`
		Error            string          `json:"error"`
		Status           int             `json:"status"`
	} `json:"ingress_readbacks"`
	PinWrites []struct {
		ID      string            `json:"id"`
		Running map[string]string `json:"running"`
		Target  map[string]string `json:"target"`
		Writes  []struct {
			Name    string `json:"name"`
			Purpose string `json:"purpose"`
			Digest  string `json:"digest"`
		} `json:"writes"`
		Pins map[string]string `json:"pins"`
	} `json:"pin_writes"`
}

func loadStarportVectors(t *testing.T) starportVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/starport_app.json")
	if err != nil {
		t.Fatal(err)
	}
	var v starportVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Requests) == 0 || len(v.Refusals) == 0 || len(v.RefusedBodies) == 0 || len(v.Errors) == 0 ||
		len(v.CallSequences) == 0 || len(v.Migrations) == 0 || len(v.SecretRecovery) == 0 || len(v.IngressReadbacks) == 0 || len(v.PinWrites) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

// starportStatus is the HTTP status of each code, as starport.proto documents
// it. 0 is only in an operation or a job run.
var starportStatus = map[starportv1.StarportErrorCode]int{
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_INVALID_ARGUMENT:          400,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_UNAUTHENTICATED:           401,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_PERMISSION_DENIED:         403,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_NOT_FOUND:                 404,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_ALREADY_EXISTS:            409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT:      409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_STALE_GENERATION:          409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_OPERATION_IN_PROGRESS:     409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_ROLLBACK_BLOCKED:          409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_SINGLE_WRITER_CONFLICT:    409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_MIGRATION_OUTCOME_UNKNOWN: 409,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_EXPOSURE_UNSUPPORTED:      422,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_ROUTE_READBACK_MISMATCH:   422,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_MIGRATION_NOT_AUTOMATIC:   422,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_INTERNAL:                  500,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_UNAVAILABLE:               503,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_COMPONENT_NOT_READY:       0,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_JOB_FAILED:                0,
	starportv1.StarportErrorCode_STARPORT_ERROR_CODE_SECRETS_MISSING:           0,
}

var (
	starportDigest   = regexp.MustCompile(`^sha256:[0-9a-f]{64}$`)
	starportName     = regexp.MustCompile(`^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$`)
	starportFilename = regexp.MustCompile(`^[A-Za-z0-9_][A-Za-z0-9._-]{0,127}$`)
	starportEnvName  = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*$`)
)

// starportCheck collects the first broken rule of a request.
type starportCheck struct {
	code  starportv1.StarportErrorCode
	field string
}

func (c *starportCheck) need(ok bool, field string) {
	if !ok && c.code == 0 {
		c.code, c.field = starportv1.StarportErrorCode_STARPORT_ERROR_CODE_INVALID_ARGUMENT, field
	}
}

func (c *starportCheck) image(i *starportv1.ImageRef, field string) {
	c.need(i.GetFactoryRepositoryId() != "", field+".factory_repository_id")
	c.need(starportDigest.MatchString(i.GetDigest()), field+".digest")
}

func (c *starportCheck) resources(r *starportv1.ResourceLimits, field string) {
	c.need(r.GetCores() > 0, field+".cores")
	c.need(r.GetMemoryMib() > 0, field+".memory_mib")
}

func (c *starportCheck) env(env map[string]string, field string) {
	for name := range env {
		c.need(starportEnvName.MatchString(name), field)
	}
}

func (c *starportCheck) secrets(files []*starportv1.SecretFileRef, db *starportv1.DatabaseRevisionSpec, field string) {
	names := map[string]bool{}
	for i, s := range files {
		f := fmt.Sprintf("%s[%d]", field, i)
		c.need(starportFilename.MatchString(s.Filename) && !names[s.Filename], f+".filename")
		names[s.Filename] = true
		c.need(s.RefId != "", f+".ref_id")
		c.need(s.Version != "" && (db == nil || s.RefId != db.CredentialRefId || s.Version == db.CredentialVersion), f+".version")
		c.need(slices.Contains([]uint32{0, 0o400, 0o440, 0o040}, s.Mode), f+".mode")
	}
}

func (c *starportCheck) job(j *starportv1.OneShotJobSpec, db *starportv1.DatabaseRevisionSpec, field string) {
	c.need(starportName.MatchString(j.GetName()), field+".name")
	c.image(j.GetImage(), field+".image")
	c.resources(j.GetResources(), field+".resources")
	c.env(j.GetEnv(), field+".env")
	c.secrets(j.GetSecretFiles(), db, field+".secret_files")
	c.need(j.GetMaxDurationSec() >= 1 && j.GetMaxDurationSec() <= 3600, field+".max_duration_sec")
}

func (c *starportCheck) release(r *starportv1.ReleaseSpec) {
	c.need(len(r.GetComponents()) > 0, "release.components")
	db := r.GetDatabase()
	publishable := map[string]bool{}
	fronts, names := map[string]bool{}, map[string]bool{}
	for i, m := range r.GetComponents() {
		f := fmt.Sprintf("release.components[%d]", i)
		c.need(starportName.MatchString(m.Name) && !names[m.Name], f+".name")
		names[m.Name] = true
		c.need(starportKnown(m.Role), f+".role")
		c.image(m.Image, f+".image")
		front := m.Role == starportv1.ComponentRole_COMPONENT_ROLE_FRONT
		fronts[m.Name] = front
		http := map[string]bool{}
		numbers := map[int32]bool{}
		for j, p := range m.Ports {
			pf := fmt.Sprintf("%s.ports[%d]", f, j)
			_, dup := http[p.Name]
			c.need(starportName.MatchString(p.Name) && !dup, pf+".name")
			c.need(p.Port >= 1 && p.Port <= 65535 && !numbers[p.Port], pf+".port")
			c.need(starportKnown(p.Protocol), pf+".protocol")
			http[p.Name] = p.Protocol == starportv1.PortProtocol_PORT_PROTOCOL_HTTP || p.Protocol == starportv1.PortProtocol_PORT_PROTOCOL_HTTPS
			numbers[p.Port] = true
			c.need(!p.Publishable || front && http[p.Name], pf+".publishable")
			publishable[m.Name+"/"+p.Name] = p.Publishable
		}
		c.need(m.Readiness != nil || !front, f+".readiness")
		c.need(m.Readiness == nil || http[m.Readiness.PortName], f+".readiness.port_name")
		c.resources(m.Resources, f+".resources")
		c.env(m.Env, f+".env")
		c.secrets(m.SecretFiles, db, f+".secret_files")
	}
	if db != nil {
		c.need(db.EngineVersion == "17" || db.EngineVersion == "18", "release.database.engine_version")
		c.image(db.Image, "release.database.image")
		c.need(db.StorageGib > 0, "release.database.storage_gib")
		c.resources(db.Resources, "release.database.resources")
		c.need(db.RoleName != "", "release.database.role_name")
		c.need(db.CredentialRefId != "", "release.database.credential_ref_id")
		c.need(db.CredentialVersion != "", "release.database.credential_version")
		c.need(db.RetentionPolicy == 0 || starportKnown(db.RetentionPolicy), "release.database.retention_policy")
	}
	slots := map[string]bool{}
	external := false
	for i, in := range r.GetIngress() {
		f := fmt.Sprintf("release.ingress[%d]", i)
		c.need(in.IngressSlot != "" && !slots[in.IngressSlot], f+".ingress_slot")
		slots[in.IngressSlot] = true
		c.need(fronts[in.FrontComponent], f+".front_component")
		c.need(publishable[in.FrontComponent+"/"+in.FrontPort], f+".front_port")
		c.need(in.Visibility == 0 || starportKnown(in.Visibility), f+".visibility")
		c.need(!in.ForwardAuthorization || in.AppNativeAuth, f+".forward_authorization")
		external = external || in.Visibility == starportv1.ExposureVisibility_EXPOSURE_VISIBILITY_EXTERNAL_PUBLIC
	}
	if r.GetPreSwitchJob() != nil {
		c.need(db != nil, "release.pre_switch_job")
		c.job(r.PreSwitchJob, db, "release.pre_switch_job")
		c.need(starportKnown(r.MigrationCompatibility), "release.migration_compatibility")
	}
	c.need(r.GetMigrationCompatibility() == 0 || starportKnown(r.GetMigrationCompatibility()), "release.migration_compatibility")
	if c.code != 0 {
		return
	}
	switch {
	case external:
		c.code = starportv1.StarportErrorCode_STARPORT_ERROR_CODE_EXPOSURE_UNSUPPORTED
	case r.MigrationCompatibility > starportv1.MigrationCompatibility_MIGRATION_COMPATIBILITY_COMPATIBLE_BACKWARD:
		c.code = starportv1.StarportErrorCode_STARPORT_ERROR_CODE_MIGRATION_NOT_AUTOMATIC
	}
}

// starportKnown reports whether e is a value of its enum other than 0.
func starportKnown(e protoreflect.Enum) bool {
	return e.Number() != 0 && e.Descriptor().Values().ByNumber(e.Number()) != nil
}

// starportRefused applies the rules of a request that don't need any state.
func starportRefused(t *testing.T, m proto.Message) starportCheck {
	t.Helper()
	c := starportCheck{}
	key := m.(interface{ GetIdempotencyKey() string }).GetIdempotencyKey()
	c.need(key != "" && len(key) <= 128, "idempotency_key")
	if r, ok := m.(interface{ GetExpectedGeneration() int64 }); ok {
		c.need(r.GetExpectedGeneration() > 0, "expected_generation")
	}
	switch r := m.(type) {
	case *starportv1.CreateInstallationRequest:
		c.need(starportName.MatchString(r.Slug), "slug")
		c.need(r.DisplayName != "", "display_name")
		c.release(r.Release)
	case *starportv1.RolloutRequest:
		c.release(r.Release)
	case *starportv1.RollbackRequest:
		c.need(r.RevisionId != "", "revision_id")
	case *starportv1.RestoreDatabaseRequest:
		c.need(r.BackupId != "", "backup_id")
		c.need(starportName.MatchString(r.TargetName), "target_name")
		c.need(r.TargetStorageGib >= 0, "target_storage_gib")
	case *starportv1.RotateDatabaseCredentialsRequest:
		c.need(r.CredentialVersion != "", "credential_version")
	case *starportv1.RunOneShotJobRequest:
		c.need(starportKnown(r.Purpose) && r.Purpose != starportv1.OneShotJobPurpose_ONE_SHOT_JOB_PURPOSE_PRE_SWITCH_MIGRATION, "purpose")
		c.job(r.Job, nil, "job")
	case *starportv1.StopInstallationRequest, *starportv1.StartInstallationRequest,
		*starportv1.UninstallInstallationRequest, *starportv1.CreateDatabaseBackupRequest:
	default:
		t.Fatalf("no rules for %T", m)
	}
	return c
}

// starportRoutes has the permission and request of each POST route.
var starportRoutes = map[string]string{
	"":                             "starport:write CreateInstallationRequest",
	"/rollouts":                    "starport:write RolloutRequest",
	"/rollbacks":                   "starport:write RollbackRequest",
	"/stop":                        "starport:write StopInstallationRequest",
	"/start":                       "starport:write StartInstallationRequest",
	"/uninstall":                   "starport:admin UninstallInstallationRequest",
	"/database/backups":            "starport:write CreateDatabaseBackupRequest",
	"/database/restore":            "starport:admin RestoreDatabaseRequest",
	"/database/rotate-credentials": "starport:admin RotateDatabaseCredentialsRequest",
	"/jobs":                        "starport:run_job RunOneShotJobRequest",
}

const starportPath = "POST /api/v1/projects/{project_id}/installations"

func TestStarportMessages(t *testing.T) {
	for _, v := range loadStarportVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			switch r := m.(type) {
			case *starportv1.Installation:
				if db := r.ManagedDatabase; db.DatabaseId != "spd_1" || db.DriveRef != "drv_1" ||
					db.RetentionPolicy != starportv1.DatabaseRetentionPolicy_DATABASE_RETENTION_POLICY_RETAIN {
					t.Errorf("database changed or isn't retained: %v", db)
				}
				if r.UninstallRequested != (v.ID != "installation") || (r.UninstalledAt != nil) != (v.ID == "installation-uninstalled") {
					t.Errorf("uninstall intent %v, done %v", r.UninstallRequested, r.UninstalledAt)
				}
			case *starportv1.ReleaseRevision:
				// The revision is the release of the request with its defaults.
				for _, req := range loadStarportVectors(t).Requests {
					if req.ID != "create-full" {
						continue
					}
					want := decodeStrict(t, req.Type, req.Body).(*starportv1.CreateInstallationRequest).Release
					if want.Database.RetentionPolicy != 0 || want.Ingress[0].Visibility != 0 {
						t.Fatal("the request doesn't leave out the defaults")
					}
					want.Database.RetentionPolicy = starportv1.DatabaseRetentionPolicy_DATABASE_RETENTION_POLICY_RETAIN
					want.Ingress[0].Visibility = starportv1.ExposureVisibility_EXPOSURE_VISIBILITY_INTERNAL_PRIVATE
					got := &starportv1.ReleaseSpec{Components: r.Components, Database: r.Database, Ingress: r.Ingress, PreSwitchJob: r.PreSwitchJob,
						MigrationCompatibility: r.MigrationCompatibility, SchemaVersion: r.SchemaVersion, CatalogSource: r.CatalogSource}
					if !proto.Equal(got, want) {
						t.Errorf("revision\n got %v\nwant %v", got, want)
					}
				}
			case *starportv1.ListOneShotJobRunsResponse:
				for _, run := range r.JobRuns {
					if (run.OperationId == "") == (run.Migration == nil) {
						t.Errorf("%s has two identities or none", run.JobRunId)
					}
				}
			}
		})
	}
}

// TestStarportReleaseFields checks that ReleaseRevision keeps every field of
// ReleaseSpec, so a new one can't be forgotten.
func TestStarportReleaseFields(t *testing.T) {
	spec := (&starportv1.ReleaseSpec{}).ProtoReflect().Descriptor().Fields()
	rev := (&starportv1.ReleaseRevision{}).ProtoReflect().Descriptor().Fields()
	for i := range spec.Len() {
		a := spec.Get(i)
		b := rev.ByNumber(a.Number())
		if b == nil || a.Name() != b.Name() || a.Kind() != b.Kind() || a.Cardinality() != b.Cardinality() ||
			a.Message() != b.Message() || a.Enum() != b.Enum() {
			t.Errorf("ReleaseRevision doesn't have %s = %d", a.Name(), a.Number())
		}
	}
}

// TestStarportEnums checks that 0 is never a real value, and that no message has
// room for a secret or a command.
func TestStarportEnums(t *testing.T) {
	file := starportv1.File_workfort_starport_v1_starport_proto
	for i := range file.Enums().Len() {
		if e := file.Enums().Get(i); !strings.HasSuffix(string(e.Values().ByNumber(0).Name()), "_UNSPECIFIED") {
			t.Errorf("%s has no UNSPECIFIED = 0", e.Name())
		}
	}
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		for j := range m.Fields().Len() {
			f := m.Fields().Get(j)
			if f.Kind() == protoreflect.BytesKind || slices.Contains([]string{"command", "args", "entrypoint", "content", "content_b64", "password", "pin_prefix"}, string(f.Name())) {
				t.Errorf("%s has %s", m.Name(), f.Name())
			}
		}
	}
}

func TestStarportRequests(t *testing.T) {
	accepted := map[string]bool{}
	for _, v := range loadStarportVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			route := strings.TrimPrefix(strings.TrimPrefix(v.Route, starportPath), "/{installation_id}")
			if got := v.Permission + " " + string(m.ProtoReflect().Descriptor().Name()); got != starportRoutes[route] {
				t.Errorf("%s: %s, want %s", v.Route, got, starportRoutes[route])
			}
			c := starportRefused(t, m)
			if v.Status == 202 {
				accepted[route] = true
				if c.code != 0 {
					t.Errorf("refused with %s for %s", c.code, c.field)
				}
			} else if c.code.String() != v.Error || starportStatus[c.code] != v.Status || c.field != v.Field {
				t.Errorf("%s (%d) for %q, want %s (%d) for %q", c.code, starportStatus[c.code], c.field, v.Error, v.Status, v.Field)
			}
		})
	}
	if len(accepted) != len(starportRoutes) {
		t.Errorf("accepted requests for %d of %d routes", len(accepted), len(starportRoutes))
	}
}

// starportPatch sets, or without a value removes, the member at path.
func starportPatch(t *testing.T, node any, path []any, value json.RawMessage) any {
	t.Helper()
	if len(path) == 0 {
		var v any
		if err := json.Unmarshal(value, &v); err != nil {
			t.Fatal(err)
		}
		return v
	}
	if i, ok := path[0].(float64); ok {
		list := node.([]any)
		list[int(i)] = starportPatch(t, list[int(i)], path[1:], value)
		return list
	}
	object, key := node.(map[string]any), path[0].(string)
	if len(path) == 1 && value == nil {
		if _, ok := object[key]; !ok {
			t.Fatalf("no %s to remove", key)
		}
		delete(object, key)
		return object
	}
	object[key] = starportPatch(t, object[key], path[1:], value)
	return object
}

// starportPatched is the changed base request.
func starportPatched(t *testing.T, vectors starportVectors, r starportRefusal) (string, []byte) {
	t.Helper()
	i := slices.IndexFunc(vectors.Requests, func(v starportRequest) bool { return v.ID == r.Base && v.Status == 202 })
	if i < 0 {
		t.Fatalf("no accepted request %s", r.Base)
	}
	var body any
	if err := json.Unmarshal(vectors.Requests[i].Body, &body); err != nil {
		t.Fatal(err)
	}
	raw, err := json.Marshal(starportPatch(t, body, r.Path, r.Value))
	if err != nil {
		t.Fatal(err)
	}
	return vectors.Requests[i].Type, raw
}

func TestStarportRefusals(t *testing.T) {
	vectors := loadStarportVectors(t)
	for _, v := range vectors.Refusals {
		t.Run(v.ID, func(t *testing.T) {
			typ, raw := starportPatched(t, vectors, v)
			c := starportRefused(t, decodeStrict(t, typ, raw))
			if c.code.String() != v.Error || starportStatus[c.code] != v.Status || c.field != v.Field {
				t.Errorf("%s (%d) for %q, want %s (%d) for %q", c.code, starportStatus[c.code], c.field, v.Error, v.Status, v.Field)
			}
		})
	}
}

// TestStarportRefusedBodies checks that a strict reader, which also checks enum
// numbers, refuses what Starport doesn't know, and that the lenient wire helper
// isn't enough for a server.
func TestStarportRefusedBodies(t *testing.T) {
	vectors := loadStarportVectors(t)
	for _, v := range vectors.RefusedBodies {
		t.Run(v.ID, func(t *testing.T) {
			typ, raw := starportPatched(t, vectors, v)
			mt, err := protoregistry.GlobalTypes.FindMessageByName(protoreflect.FullName(typ))
			if err != nil {
				t.Fatal(err)
			}
			m := mt.New().Interface()
			if protojson.Unmarshal(raw, m) == nil {
				if c := starportRefused(t, m); c.code.String() != v.Error || c.code == 0 {
					t.Errorf("accepted: %s", raw)
				}
			}
			if err := wire.Unmarshal(raw, mt.New().Interface()); err != nil {
				t.Errorf("the lenient reader fails too, so this shows nothing: %v", err)
			}
			if v.Status != 400 {
				t.Errorf("status %d", v.Status)
			}
		})
	}
}

func TestStarportErrors(t *testing.T) {
	seen := map[starportv1.StarportErrorCode]bool{}
	for _, v := range loadStarportVectors(t).Errors {
		e := decodeStrict(t, "workfort.starport.v1.StarportError", v.Body).(*starportv1.StarportError)
		checkBinary(t, e)
		seen[e.Code] = true
		if want, ok := starportStatus[e.Code]; !ok || want != v.Status {
			t.Errorf("%s: status %d, want %d", e.Code, v.Status, want)
		}
		if (e.CurrentGeneration > 0) != (e.Code == starportv1.StarportErrorCode_STARPORT_ERROR_CODE_STALE_GENERATION) {
			t.Errorf("%s: current_generation %d", e.Code, e.CurrentGeneration)
		}
		if v.Status == 400 && e.Field == "" || e.Field != "" && v.Status != 400 && v.Status != 403 {
			t.Errorf("%s: field %q", e.Code, e.Field)
		}
	}
	for n, name := range starportv1.StarportErrorCode_name {
		if n != 0 && !seen[starportv1.StarportErrorCode(n)] {
			t.Errorf("no vector has %s", name)
		}
	}
}

// TestStarportCallSequences runs the calls against a small model of the order of
// checks: access, then the key, then the generation.
func TestStarportCallSequences(t *testing.T) {
	vectors := loadStarportVectors(t)
	refuse := func(code starportv1.StarportErrorCode) starportAnswer {
		return starportAnswer{Status: starportStatus[code], Error: code.String()}
	}
	for _, seq := range vectors.CallSequences {
		t.Run(seq.ID, func(t *testing.T) {
			type stored struct {
				request string
				answer  starportAnswer
			}
			generation := 1
			keys := map[string]stored{}
			call := func(c starportCall) starportAnswer {
				if c.AuthorityUnavailable {
					return refuse(starportv1.StarportErrorCode_STARPORT_ERROR_CODE_UNAVAILABLE)
				}
				has := func(permissions ...string) bool {
					return slices.ContainsFunc(permissions, func(p string) bool {
						return slices.Contains(c.Grants, "project:prj_1 starport:"+p) || slices.Contains(c.Grants, "installation:spi_1 starport:"+p)
					})
				}
				if c.ProjectID != "prj_1" || c.InstallationID != "spi_1" || !has("read", "write", "admin") {
					return refuse(starportv1.StarportErrorCode_STARPORT_ERROR_CODE_NOT_FOUND)
				}
				permission, _, _ := strings.Cut(starportRoutes[c.Route], " ")
				allowed := []string{strings.TrimPrefix(permission, "starport:")}
				if allowed[0] == "write" {
					allowed = append(allowed, "admin")
				}
				denied := refuse(starportv1.StarportErrorCode_STARPORT_ERROR_CODE_PERMISSION_DENIED)
				if !has(allowed...) {
					return denied
				}
				if c.Route == "/jobs" {
					if !slices.Contains(vectors.Approved.Images, c.Image) {
						denied.Field = "job.image"
						return denied
					}
					for i, s := range c.Secrets {
						if !slices.Contains(vectors.Approved.Secrets, s) {
							denied.Field = fmt.Sprintf("job.secret_files[%d]", i)
							return denied
						}
					}
				}
				request := fmt.Sprint(c.ExpectedGeneration, c.Payload, c.Image, c.Secrets)
				if s, ok := keys[c.Route+" "+c.IdempotencyKey]; ok {
					if s.request != request {
						return refuse(starportv1.StarportErrorCode_STARPORT_ERROR_CODE_IDEMPOTENCY_CONFLICT)
					}
					return s.answer
				}
				if c.ExpectedGeneration != strconv.Itoa(generation) {
					stale := refuse(starportv1.StarportErrorCode_STARPORT_ERROR_CODE_STALE_GENERATION)
					stale.CurrentGeneration = strconv.Itoa(generation)
					return stale
				}
				if c.Route != "/jobs" && c.Route != "/database/backups" {
					generation++
				}
				answer := starportAnswer{Status: 202, OperationID: fmt.Sprintf("spo_%d", len(keys)+1), Generation: strconv.Itoa(generation)}
				keys[c.Route+" "+c.IdempotencyKey] = stored{request, answer}
				return answer
			}
			for i, c := range seq.Calls {
				if got := call(c); got != c.starportAnswer {
					t.Errorf("call %d:\n got %+v\nwant %+v", i, got, c.starportAnswer)
				}
			}
		})
	}
}

// TestStarportMigrations checks that a migration runs at most once for its
// binding and that an unknown outcome blocks the switch.
func TestStarportMigrations(t *testing.T) {
	const typ = "workfort.starport.v1.MigrationBinding"
	for _, v := range loadStarportVectors(t).Migrations {
		t.Run(v.ID, func(t *testing.T) {
			rollout := decodeStrict(t, typ, v.Rollout)
			action, code := "run", ""
			if v.Recorded != nil && proto.Equal(decodeStrict(t, typ, v.Recorded.Migration), rollout) {
				switch starportv1.OneShotJobState(starportv1.OneShotJobState_value[v.Recorded.State]) {
				case starportv1.OneShotJobState_ONE_SHOT_JOB_STATE_PENDING, starportv1.OneShotJobState_ONE_SHOT_JOB_STATE_RUNNING:
					action = "wait"
				case starportv1.OneShotJobState_ONE_SHOT_JOB_STATE_SUCCEEDED:
					action = "switch"
				case starportv1.OneShotJobState_ONE_SHOT_JOB_STATE_FAILED:
					action, code = "fail", starportv1.StarportErrorCode_STARPORT_ERROR_CODE_JOB_FAILED.String()
				default:
					action, code = "block", starportv1.StarportErrorCode_STARPORT_ERROR_CODE_MIGRATION_OUTCOME_UNKNOWN.String()
				}
			}
			if action != v.Action || code != v.Error {
				t.Errorf("%s %s, want %s %s", action, code, v.Action, v.Error)
			}
		})
	}
}

// TestStarportSecretRecovery checks that missing secrets never start something
// that is stopped or superseded.
func TestStarportSecretRecovery(t *testing.T) {
	for _, v := range loadStarportVectors(t).SecretRecovery {
		t.Run(v.ID, func(t *testing.T) {
			action := "none"
			if v.DesiredState == "INSTALLATION_DESIRED_STATE_RUNNING" && !v.UninstallRequested &&
				v.Missing.Generation == v.Generation && v.Missing.RevisionID == v.DesiredRevisionID {
				action = map[string]string{"granted": "resolve", "denied": "refuse", "unavailable": "retry"}[v.Access]
			}
			if action != v.Action {
				t.Errorf("%s, want %s", action, v.Action)
			}
		})
	}
}

// TestStarportIngressReadbacks compares the route with the slot and the intent.
func TestStarportIngressReadbacks(t *testing.T) {
	vectors := loadStarportVectors(t)
	slot := vectors.IngressSlot
	for _, v := range vectors.IngressReadbacks {
		t.Run(v.ID, func(t *testing.T) {
			in := decodeStrict(t, "workfort.starport.v1.IngressIntent", v.Intent).(*starportv1.IngressIntent)
			b := decodeStrict(t, "workfort.starport.v1.IngressBinding", v.Binding).(*starportv1.IngressBinding)
			if v.PylonUnavailable != (v.Route == nil) {
				t.Fatal("either a route or no Pylon")
			}
			state, code := starportv1.IngressBindingState_INGRESS_BINDING_STATE_UNAVAILABLE, starportv1.StarportErrorCode_STARPORT_ERROR_CODE_UNAVAILABLE
			var forwards, preserves, protected bool
			if r := v.Route; r != nil {
				forwards, preserves = r.ForwardAuthorization, r.PreserveHost
				protected = r.Upstream == "https_verified" || r.Upstream == "loopback"
				same := r.ProjectID == slot.ProjectID && r.InstallationID == slot.InstallationID && r.EndpointSource == slot.EndpointSource &&
					r.RouteID == slot.RouteID && r.EndpointID == slot.EndpointID && r.Host == slot.Host
				state, code = starportv1.IngressBindingState_INGRESS_BINDING_STATE_MISMATCH, starportv1.StarportErrorCode_STARPORT_ERROR_CODE_ROUTE_READBACK_MISMATCH
				if same && (r.AccessMode == "open") == in.AppNativeAuth && forwards == in.ForwardAuthorization && (preserves || !in.PreserveHost) &&
					(protected || !in.RequireProtectedUpstreamHop && !in.ForwardAuthorization) {
					state, code = starportv1.IngressBindingState_INGRESS_BINDING_STATE_BOUND, 0
				}
				if strconv.FormatInt(b.PylonRouteRevision, 10) != r.Revision {
					t.Errorf("route revision %d", b.PylonRouteRevision)
				}
			}
			want := ""
			if code != 0 {
				want = code.String()
			}
			if b.State != state || v.Error != want || v.Status != starportStatus[code] {
				t.Errorf("%s %s (%d), want %s %s", b.State, v.Error, v.Status, state, want)
			}
			if got := []bool{b.ForwardAuthorizationVerified, b.PreserveHostVerified, b.ProtectedHopVerified}; !slices.Equal(got, []bool{forwards, preserves, protected}) {
				t.Errorf("verified %v", got)
			}
			if (b.RevisionId != "") != (state == starportv1.IngressBindingState_INGRESS_BINDING_STATE_BOUND) {
				t.Errorf("traffic goes to %q in state %s", b.RevisionId, b.State)
			}
			// What is reported is the operator's route, never a substituted one.
			if b.PylonRouteId != slot.RouteID || b.PylonEndpointId != slot.EndpointID || b.Host != slot.Host {
				t.Errorf("binding names %s, %s, %s", b.PylonRouteId, b.PylonEndpointId, b.Host)
			}
		})
	}
}

// TestStarportPinWrites checks that what runs is pinned after every write.
func TestStarportPinWrites(t *testing.T) {
	for _, v := range loadStarportVectors(t).PinWrites {
		t.Run(v.ID, func(t *testing.T) {
			pins := map[string]string{}
			for name, digest := range v.Running {
				pins[name+".deployed"] = digest
			}
			for i, w := range v.Writes {
				purpose := map[string]string{"IMAGE_PIN_PURPOSE_DEPLOYED": ".deployed", "IMAGE_PIN_PURPOSE_ROLLBACK": ".rollback"}[w.Purpose]
				if purpose == "" {
					t.Fatalf("purpose %s", w.Purpose)
				}
				if w.Digest == "" {
					delete(pins, w.Name+purpose)
				} else {
					pins[w.Name+purpose] = w.Digest
				}
				for name, digest := range v.Running {
					if pins[name+".deployed"] != digest && pins[name+".rollback"] != digest {
						t.Errorf("write %d leaves the running image of %s without a pin", i, name)
					}
				}
			}
			for name, digest := range v.Target {
				if pins[name+".deployed"] != digest {
					t.Errorf("%s isn't pinned on its new image", name)
				}
			}
			if !reflect.DeepEqual(pins, v.Pins) {
				t.Errorf("pins %v, want %v", pins, v.Pins)
			}
		})
	}
}

// TestStarportVectorsHoldNoSecret keeps secret content out of the vectors, apart
// from the refused one.
func TestStarportVectorsHoldNoSecret(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/starport_app.json")
	if err != nil {
		t.Fatal(err)
	}
	if n := bytes.Count(raw, []byte("content_b64")); n != 1 {
		t.Errorf("content_b64 is there %d times", n)
	}
}
