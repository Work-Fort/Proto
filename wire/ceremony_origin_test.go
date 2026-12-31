package wire_test

import (
	"net/netip"
	"net/url"
	"regexp"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

// ceremonyOriginSamples are the bodies of Pylon's /api/admin/ceremony-origins and
// a ServiceList with an origin.
func ceremonyOriginSamples() map[string]proto.Message {
	keys := &pylonv1.CeremonyOrigin{Id: "keys", Origin: "https://keys.fort.example", RpId: "keys.fort.example", Revision: 7,
		CreatedAt: timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt)}
	moved := &pylonv1.CeremonyOrigin{Id: "keys", Origin: "https://keys2.fort.example:8443", RpId: "keys2.fort.example", Revision: 8,
		CreatedAt: timestamppb.New(firedAt), UpdatedAt: timestamppb.New(firedAt.Add(time.Hour))}
	return map[string]proto.Message{
		"pylon/v1/service_list_ceremony_origins.json": &pylonv1.ServiceList{
			Services:        []*pylonv1.ServiceEntry{{Name: "flow", Label: "Flow", Route: "/flow", BaseUrl: "https://flow.fort.example", Ui: true, Connected: true}},
			CeremonyOrigins: []*pylonv1.CeremonyOrigin{keys}},
		"pylon/v1/list_ceremony_origins_response.json":  &pylonv1.ListCeremonyOriginsResponse{CeremonyOrigins: []*pylonv1.CeremonyOrigin{keys}},
		"pylon/v1/get_ceremony_origin_response.json":    &pylonv1.GetCeremonyOriginResponse{CeremonyOrigin: keys},
		"pylon/v1/create_ceremony_origin_request.json":  &pylonv1.CreateCeremonyOriginRequest{Id: "keys", Origin: "https://keys.fort.example", RpId: "keys.fort.example"},
		"pylon/v1/create_ceremony_origin_response.json": &pylonv1.CreateCeremonyOriginResponse{CeremonyOrigin: keys},
		"pylon/v1/update_ceremony_origin_request.json":  &pylonv1.UpdateCeremonyOriginRequest{Origin: "https://keys2.fort.example:8443", RpId: "keys2.fort.example", ExpectedRevision: 7},
		"pylon/v1/update_ceremony_origin_response.json": &pylonv1.UpdateCeremonyOriginResponse{CeremonyOrigin: moved},
		"pylon/v1/delete_ceremony_origin_request.json":  &pylonv1.DeleteCeremonyOriginRequest{ExpectedRevision: 8},
		"pylon/v1/ceremony_origin_error.json": &pylonv1.CeremonyOriginError{Code: "invalid_ceremony_origin",
			Message: "The RP ID must be the host name of the origin.", Field: "rp_id"},
	}
}

func TestCeremonyOriginFields(t *testing.T) {
	d := (&pylonv1.CeremonyOrigin{}).ProtoReflect().Descriptor().Fields()
	for i, name := range []protoreflect.Name{"id", "origin", "rp_id", "revision", "created_at", "updated_at"} {
		if f := d.ByName(name); f == nil || int(f.Number()) != i+1 || d.Len() != 6 {
			t.Errorf("CeremonyOrigin.%s is not field %d", name, i+1)
		}
	}
	// A service can't assert an origin, and the unauthenticated discovery has none.
	for _, m := range []proto.Message{&commonv1.ServiceManifest{}, &pylonv1.ServiceEntry{}, &pylonv1.DiscoveryResponse{}} {
		fields := m.ProtoReflect().Descriptor().Fields()
		for i := range fields.Len() {
			if strings.Contains(string(fields.Get(i).Name()), "ceremony") {
				t.Errorf("%s has a ceremony field", fields.Get(i).FullName())
			}
		}
	}
}

var ceremonyOriginID = regexp.MustCompile(`^[a-z0-9][a-z0-9_-]{0,63}$`)

// ceremonyOriginInvalid names the field that breaks a rule of CeremonyOrigin, or
// is empty.
func ceremonyOriginInvalid(id, origin, rpID string) string {
	if !ceremonyOriginID.MatchString(id) {
		return "id"
	}
	u, err := url.Parse(origin)
	if err != nil || u.Scheme != "https" || u.Hostname() == "" || u.Port() == "443" ||
		origin != "https://"+u.Host || origin != strings.ToLower(origin) {
		return "origin"
	}
	if _, err := netip.ParseAddr(u.Hostname()); err == nil {
		return "origin"
	}
	if rpID != u.Hostname() {
		return "rp_id"
	}
	return ""
}

var ceremonyOriginStatus = map[string]int{
	"invalid_ceremony_origin": 400, "forbidden": 403, "not_found": 404,
	"ceremony_origin_exists": 409, "origin_conflict": 409, "public_url_required": 409, "stale_revision": 409,
}

// TestCeremonyOriginVectors checks the vectors against the types and the rules
// that ceremony_origin.proto documents. What Pylon does is for it to test.
func TestCeremonyOriginVectors(t *testing.T) {
	const admin = "/api/admin/ceremony-origins"
	seen := map[string]bool{}
	for _, v := range loadContractVectors(t, "ceremony_origins.json") {
		if seen[v.ID] {
			t.Errorf("%s is there twice", v.ID)
		}
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			if v.Title == "" || len(v.Services) == 0 || len(v.Steps) == 0 {
				t.Fatal("title, services and steps are required")
			}
			now, last := map[string]*pylonv1.CeremonyOrigin{}, int64(6)
			for i, s := range v.Steps {
				checkContractStep(t, i, s)
				if s.Kind != "call" {
					continue
				}
				same := func(got ...*pylonv1.CeremonyOrigin) {
					t.Helper()
					for _, o := range got {
						if !proto.Equal(o, now[o.GetId()]) {
							t.Errorf("step %d: shows %v, want %v", i, o, now[o.GetId()])
						}
					}
				}
				all := func(got []*pylonv1.CeremonyOrigin) {
					t.Helper()
					same(got...)
					if len(got) != len(now) {
						t.Errorf("step %d: %d origins, want %d", i, len(got), len(now))
					}
				}
				// stored: a write gives the next revision of the one counter.
				stored := func(o *pylonv1.CeremonyOrigin, id, origin, rpID string) {
					t.Helper()
					last++
					if o.GetId() != id || o.GetOrigin() != origin || o.GetRpId() != rpID || o.GetRevision() != last {
						t.Errorf("step %d: stored %v, want revision %d", i, o, last)
					}
					now[id] = o
				}
				code, field := "", ""
				switch r := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(type) {
				case *pylonv1.CeremonyOriginError:
					code, field = r.GetCode(), r.GetField()
					if ceremonyOriginStatus[code] != s.Expect.HTTPStatus {
						t.Errorf("step %d: %s has status %d", i, code, s.Expect.HTTPStatus)
					}
				case *pylonv1.ServiceList:
					all(r.GetCeremonyOrigins())
				case *pylonv1.ListCeremonyOriginsResponse:
					all(r.GetCeremonyOrigins())
				case *pylonv1.GetCeremonyOriginResponse:
					same(r.GetCeremonyOrigin())
				}
				id := strings.TrimPrefix(s.Route[strings.Index(s.Route, " ")+1:], admin+"/")
				if !strings.Contains(s.Route, admin) || strings.HasPrefix(s.Route, "GET ") {
					continue
				}
				if s.RequestType == "" {
					// Only a DELETE can lose its body. It then deletes nothing.
					if !strings.HasPrefix(s.Route, "DELETE ") || s.Request != nil || s.Caller != "admin-1" || now[id] == nil || code != "stale_revision" {
						t.Errorf("step %d: %s without a body gets %q", i, s.Route, code)
					}
					continue
				}
				// Writes: the code that the request itself calls for.
				want, wantField, expected := "", "", int64(-1)
				var id2, origin, rpID string
				switch r := decodeStrict(t, s.RequestType, s.Request).(type) {
				case *pylonv1.CreateCeremonyOriginRequest:
					id2, origin, rpID = r.GetId(), r.GetOrigin(), r.GetRpId()
					wantField = ceremonyOriginInvalid(id2, origin, rpID)
				case *pylonv1.UpdateCeremonyOriginRequest:
					id2, origin, rpID, expected = id, r.GetOrigin(), r.GetRpId(), r.GetExpectedRevision()
					wantField = ceremonyOriginInvalid(id2, origin, rpID)
				case *pylonv1.DeleteCeremonyOriginRequest:
					id2, expected = id, r.GetExpectedRevision()
				default:
					t.Fatalf("step %d: %s", i, s.RequestType)
				}
				switch {
				case s.Caller != "admin-1" && s.Caller != "operator-1":
					want, wantField = "forbidden", ""
				case wantField != "":
					want = "invalid_ceremony_origin"
				case expected < 0 && now[id2] != nil:
					want = "ceremony_origin_exists"
				case expected >= 0 && now[id2] == nil:
					want = "not_found"
				case expected >= 0 && now[id2].GetRevision() != expected:
					want = "stale_revision"
				case (code == "origin_conflict" || code == "public_url_required") && !strings.HasPrefix(s.Route, "DELETE "):
					want = code
				}
				if code != want || field != wantField {
					t.Errorf("step %d: got %q for %q, want %q for %q", i, code, field, want, wantField)
				}
				switch r := decodeStrict(t, s.Expect.ResponseType, s.Expect.Response).(type) {
				case *pylonv1.CreateCeremonyOriginResponse:
					stored(r.GetCeremonyOrigin(), id2, origin, rpID)
				case *pylonv1.UpdateCeremonyOriginResponse:
					stored(r.GetCeremonyOrigin(), id2, origin, rpID)
				case *pylonv1.DeleteCeremonyOriginResponse:
					last++
					delete(now, id2)
				}
			}
		})
	}
	for _, id := range []string{
		"ceremony-origin-register", "ceremony-origin-stale-revision", "ceremony-origin-recreated", "ceremony-origin-one-counter",
		"ceremony-origin-rp-id", "ceremony-origin-not-canonical", "ceremony-origin-id", "ceremony-origin-host-in-use",
		"ceremony-origin-host-taken-later", "ceremony-origin-self-asserted", "ceremony-origin-operators-only",
		"ceremony-origin-not-found", "ceremony-origin-public-url-required", "ceremony-origin-public-url-kept",
		"ceremony-origin-local-sign-in",
	} {
		if !seen[id] {
			t.Errorf("vector %s is missing", id)
		}
	}
}
