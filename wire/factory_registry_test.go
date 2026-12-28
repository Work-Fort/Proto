package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	factoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/factory/v1"
	"github.com/Work-Fort/Proto/wire"
)

type factoryPinStep struct {
	Op               string   `json:"op"`
	Status           int      `json:"status"`
	PinName          string   `json:"pin_name"`
	Digest           string   `json:"digest"`
	ExpectedRevision string   `json:"expected_revision"`
	Revision         string   `json:"revision"`
	Error            string   `json:"error"`
	Kept             []string `json:"kept"`
}

type factoryCall struct {
	Grants    []string        `json:"grants"`
	PageSize  int             `json:"page_size"`
	PageToken string          `json:"page_token"`
	Status    int             `json:"status"`
	Type      string          `json:"type"`
	Body      json.RawMessage `json:"body"`
}

type factoryOutcome struct {
	Status int    `json:"status"`
	Error  string `json:"error"`
}

type factoryVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Requests []struct {
		ID         string          `json:"id"`
		Route      string          `json:"route"`
		Permission string          `json:"permission"`
		Type       string          `json:"type"`
		Body       json.RawMessage `json:"body"`
		Status     int             `json:"status"`
		Error      string          `json:"error"`
	} `json:"requests"`
	Errors []struct {
		Status int             `json:"status"`
		Body   json.RawMessage `json:"body"`
	} `json:"errors"`
	PinSequences []struct {
		ID        string           `json:"id"`
		Manifests []string         `json:"manifests"`
		Steps     []factoryPinStep `json:"steps"`
	} `json:"pin_sequences"`
	GC struct {
		Repositories []struct {
			Pinned    []string `json:"pinned"`
			Tagged    []string `json:"tagged"`
			Manifests []string `json:"manifests"`
		} `json:"repositories"`
		References            map[string][]string `json:"references"`
		Blobs                 []string            `json:"blobs"`
		UnreferencedManifests []string            `json:"unreferenced_manifests"`
		UnreferencedBlobs     []string            `json:"unreferenced_blobs"`
	} `json:"gc"`
	Discovery struct {
		Namespaces   []json.RawMessage `json:"namespaces"`
		Repositories []json.RawMessage `json:"repositories"`
		Sequences    []struct {
			ID     string        `json:"id"`
			Route  string        `json:"route"`
			Target string        `json:"target"`
			Calls  []factoryCall `json:"calls"`
		} `json:"sequences"`
	} `json:"discovery"`
	GCBarrier struct {
		References map[string][]string `json:"references"`
		Stored     []string            `json:"stored"`
		Pinned     []string            `json:"pinned"`
		Changes    []struct {
			ID       string           `json:"id"`
			Arrives  string           `json:"arrives"`
			Route    string           `json:"route"`
			Needs    []string         `json:"needs"`
			Outcomes []factoryOutcome `json:"outcomes"`
			Kept     []string         `json:"kept"`
		} `json:"changes"`
	} `json:"gc_barrier"`
}

func loadFactoryVectors(t *testing.T) factoryVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/factory_registry.json")
	if err != nil {
		t.Fatal(err)
	}
	var v factoryVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Requests) == 0 || len(v.Errors) == 0 || len(v.PinSequences) == 0 || len(v.GC.Repositories) == 0 ||
		len(v.Discovery.Sequences) == 0 || len(v.GCBarrier.Changes) == 0 {
		t.Fatal("missing vectors")
	}
	return v
}

// factoryStatus is the HTTP status of each code, as registry.proto documents it.
var factoryStatus = map[factoryv1.FactoryErrorCode]int{
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_ARGUMENT:     400,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_GC_MODE:      400,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_UNAUTHENTICATED:      401,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_PERMISSION_DENIED:    403,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_NAMESPACE_NOT_FOUND:  404,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND: 404,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_MANIFEST_NOT_FOUND:   404,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_PIN_NOT_FOUND:        404,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_ALREADY_EXISTS:       409,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_IDEMPOTENCY_CONFLICT: 409,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_STALE_REVISION:       409,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_MANIFEST_INCOMPLETE:  409,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_GC_IN_PROGRESS:       409,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INTERNAL:             500,
	factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_UNAVAILABLE:          503,
}

var (
	factoryDigest    = regexp.MustCompile(`^sha256:[0-9a-f]{64}$`)
	factoryPinName   = regexp.MustCompile(`^[a-z0-9][a-z0-9._-]{0,127}$`)
	factoryComponent = `[a-z0-9]+(?:(?:\.|_|__|-+)[a-z0-9]+)*`
	factorySlug      = regexp.MustCompile(`^` + factoryComponent + `$`)
	factoryRepoName  = regexp.MustCompile(`^` + factoryComponent + `(?:/` + factoryComponent + `)*$`)
	factoryPattern   = regexp.MustCompile(`^[A-Za-z0-9_.*-]+$`)
)

func factoryKind(k factoryv1.ImagePinKind) bool {
	return k >= factoryv1.ImagePinKind_IMAGE_PIN_KIND_DEPLOYED && k <= factoryv1.ImagePinKind_IMAGE_PIN_KIND_RELEASE
}

func factoryKey(k string) bool { return k != "" && len(k) <= 128 }

// factoryRefusal applies the field rules of a request.
func factoryRefusal(t *testing.T, m proto.Message) factoryv1.FactoryErrorCode {
	t.Helper()
	var ok bool
	switch r := m.(type) {
	case *factoryv1.CreateNamespaceRequest:
		ok = factoryKey(r.IdempotencyKey) && factorySlug.MatchString(r.Slug) && (r.ProjectId == nil || *r.ProjectId != "")
	case *factoryv1.CreateImageRepositoryRequest:
		ok = factoryKey(r.IdempotencyKey) && factoryRepoName.MatchString(r.Name)
	case *factoryv1.CreatePinRequest:
		ok = factoryKey(r.IdempotencyKey) && factoryPinName.MatchString(r.PinName) && factoryDigest.MatchString(r.Digest) && factoryKind(r.Kind)
	case *factoryv1.UpdatePinRequest:
		ok = factoryDigest.MatchString(r.Digest) && factoryKind(r.Kind) && r.ExpectedRevision > 0
	case *factoryv1.DeletePinRequest:
		ok = r.ExpectedRevision > 0
	case *factoryv1.UpdateTagPolicyRequest:
		ok = r.ExpectedRevision > 0 && !slices.ContainsFunc(r.ImmutablePatterns, func(p string) bool { return !factoryPattern.MatchString(p) })
	case *factoryv1.RunGCRequest:
		if r.Mode != factoryv1.GCMode_GC_MODE_DRY_RUN && r.Mode != factoryv1.GCMode_GC_MODE_SWEEP {
			return factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_GC_MODE
		}
		ok = true
	default:
		t.Fatalf("no rules for %T", m)
	}
	if !ok {
		return factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_ARGUMENT
	}
	return factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_UNSPECIFIED
}

func TestFactoryMessages(t *testing.T) {
	for _, v := range loadFactoryVectors(t).Messages {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			switch r := m.(type) {
			case *factoryv1.Namespace:
				if (r.ProjectId == nil) != (v.ID == "namespace-explicit-grants") {
					t.Errorf("project_id is %v", r.ProjectId)
				}
			case *factoryv1.ListImagesResponse:
				for _, img := range r.Images {
					if want := r.RegistryOrigin + "/" + img.FullName + "@" + img.Digest; img.PullRef != want {
						t.Errorf("pull_ref %s, want %s", img.PullRef, want)
					}
					for _, p := range img.Pins {
						if p.Digest != img.Digest || p.ImageRepoId != img.ImageRepoId || p.Revision < 1 {
							t.Errorf("pin %v isn't of %s", p, img.Digest)
						}
					}
				}
			case *factoryv1.RunGCResponse:
				deleted := []int64{r.DeletedManifests, r.DeletedManifestBytes, r.DeletedBlobs, r.DeletedBlobBytes}
				want := []int64{0, 0, 0, 0}
				if r.Mode == factoryv1.GCMode_GC_MODE_SWEEP {
					want = []int64{r.UnreferencedManifests, r.UnreferencedManifestBytes, r.UnreferencedBlobs, r.UnreferencedBlobBytes}
				}
				if !slices.Equal(deleted, want) {
					t.Errorf("%s deleted %v, want %v", r.Mode, deleted, want)
				}
			}
		})
	}
}

func TestFactoryRequests(t *testing.T) {
	routes := map[string]string{
		"POST /api/v1/namespaces":                                          "registry:admin CreateNamespaceRequest 201",
		"POST /api/v1/namespaces/{namespace_id}/repositories":              "registry:admin CreateImageRepositoryRequest 201",
		"POST /api/v1/repositories/{image_repo_id}/pins":                   "registry:admin CreatePinRequest 201",
		"PUT /api/v1/repositories/{image_repo_id}/pins/{pin_name}":         "registry:admin UpdatePinRequest 200",
		"POST /api/v1/repositories/{image_repo_id}/pins/{pin_name}/delete": "registry:admin DeletePinRequest 200",
		"PUT /api/v1/repositories/{image_repo_id}/tag-policy":              "registry:admin UpdateTagPolicyRequest 200",
		"POST /api/v1/gc": "registry:gc RunGCRequest 200",
	}
	accepted := map[string]bool{}
	for _, v := range loadFactoryVectors(t).Requests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, v.Type, v.Body)
			checkBinary(t, m)
			code := factoryRefusal(t, m)
			if v.Status < 300 {
				accepted[v.Route] = true
				got := v.Permission + " " + string(m.ProtoReflect().Descriptor().Name()) + " " + strconv.Itoa(v.Status)
				if got != routes[v.Route] {
					t.Errorf("%s: %s, want %s", v.Route, got, routes[v.Route])
				}
				if code != 0 || v.Error != "" {
					t.Errorf("refused with %s", code)
				}
			} else if code.String() != v.Error || factoryStatus[code] != v.Status {
				t.Errorf("%s (%d), want %s (%d)", code, factoryStatus[code], v.Error, v.Status)
			}
		})
	}
	if len(accepted) != len(routes) {
		t.Errorf("accepted requests for %d of %d routes", len(accepted), len(routes))
	}
}

func TestFactoryErrors(t *testing.T) {
	seen := map[factoryv1.FactoryErrorCode]bool{}
	for _, v := range loadFactoryVectors(t).Errors {
		e := decodeStrict(t, "workfort.factory.v1.FactoryError", v.Body).(*factoryv1.FactoryError)
		checkBinary(t, e)
		seen[e.Code] = true
		if factoryStatus[e.Code] != v.Status {
			t.Errorf("%s: status %d, want %d", e.Code, v.Status, factoryStatus[e.Code])
		}
		if (e.CurrentRevision > 0) != (e.Code == factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_STALE_REVISION) {
			t.Errorf("%s: current_revision %d", e.Code, e.CurrentRevision)
		}
		if (e.Field != "") != (v.Status == 400) {
			t.Errorf("%s: field %q", e.Code, e.Field)
		}
	}
	for n, name := range factoryv1.FactoryErrorCode_name {
		if n != 0 && !seen[factoryv1.FactoryErrorCode(n)] {
			t.Errorf("no vector has %s", name)
		}
	}
}

// TestFactoryUnknownEnums checks that a value from a newer version is refused
// and never taken for a known one.
func TestFactoryUnknownEnums(t *testing.T) {
	for _, value := range []string{`"FROM_THE_FUTURE"`, `99`} {
		var gc factoryv1.RunGCRequest
		if err := wire.Unmarshal([]byte(`{"mode":`+value+`}`), &gc); err != nil {
			t.Fatal(err)
		}
		if factoryRefusal(t, &gc) != factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_INVALID_GC_MODE {
			t.Errorf("GC mode %s is accepted as %s", value, gc.Mode)
		}
		var pin factoryv1.UpdatePinRequest
		if err := wire.Unmarshal([]byte(`{"kind":`+value+`}`), &pin); err != nil {
			t.Fatal(err)
		}
		if factoryKind(pin.Kind) {
			t.Errorf("pin kind %s is accepted as %s", value, pin.Kind)
		}
	}
}

// TestFactoryPinSequences runs the calls against a small model of the rules for
// revisions, create-only pins and the sweep.
func TestFactoryPinSequences(t *testing.T) {
	type pin struct {
		digest   string
		revision int64
	}
	for _, seq := range loadFactoryVectors(t).PinSequences {
		t.Run(seq.ID, func(t *testing.T) {
			manifests := slices.Clone(seq.Manifests)
			pins := map[string]pin{}
			last := map[string]int64{} // survives the deletion of a pin
			for i, s := range seq.Steps {
				var code factoryv1.FactoryErrorCode
				cur, exists := pins[s.PinName]
				expected, _ := strconv.ParseInt(s.ExpectedRevision, 10, 64)
				switch {
				case s.Op == "sweep":
					manifests = slices.DeleteFunc(manifests, func(d string) bool {
						for _, p := range pins {
							if p.digest == d {
								return false
							}
						}
						return true
					})
					if !reflect.DeepEqual(manifests, s.Kept) {
						t.Errorf("step %d: kept %v, want %v", i, manifests, s.Kept)
					}
				case s.Op == "create" && exists:
					code = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_ALREADY_EXISTS
				case s.Op != "create" && !exists:
					code = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_PIN_NOT_FOUND
				case s.Op != "create" && expected != cur.revision:
					code = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_STALE_REVISION
				case s.Op == "delete":
					delete(pins, s.PinName)
				case !slices.Contains(manifests, s.Digest):
					code = factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_MANIFEST_NOT_FOUND
				default:
					last[s.PinName]++
					pins[s.PinName] = pin{s.Digest, last[s.PinName]}
					if got := strconv.FormatInt(last[s.PinName], 10); got != s.Revision {
						t.Errorf("step %d: revision %s, want %s", i, got, s.Revision)
					}
				}
				if code == 0 && s.Error == "" && s.Status < 300 {
					continue
				}
				if code.String() != s.Error || factoryStatus[code] != s.Status {
					t.Errorf("step %d: %s, want %s (%d)", i, code, s.Error, s.Status)
				}
			}
		})
	}
}

// factoryPage cuts the page after a position from what is visible, and says
// whether more follows.
func factoryPage[T any](visible []T, key func(T) string, after string, size int) ([]T, bool) {
	slices.SortFunc(visible, func(a, b T) int { return strings.Compare(key(a), key(b)) })
	visible = slices.DeleteFunc(visible, func(v T) bool { return key(v) <= after })
	if size > 0 && len(visible) > size {
		return visible[:size], true
	}
	return visible, false
}

// TestFactoryDiscovery computes each answer from the grants at the time of the
// call. Hidden and missing resources must give the same answer.
func TestFactoryDiscovery(t *testing.T) {
	d := loadFactoryVectors(t).Discovery
	var namespaces []*factoryv1.Namespace
	for _, raw := range d.Namespaces {
		namespaces = append(namespaces, decodeStrict(t, "workfort.factory.v1.Namespace", raw).(*factoryv1.Namespace))
	}
	var repos []*factoryv1.ImageRepository
	for _, raw := range d.Repositories {
		repos = append(repos, decodeStrict(t, "workfort.factory.v1.ImageRepository", raw).(*factoryv1.ImageRepository))
	}
	const factoryID = "fac_01"
	for _, seq := range d.Sequences {
		t.Run(seq.ID, func(t *testing.T) {
			positions := map[string]string{"": ""} // of each page_token
			for i, call := range seq.Calls {
				got := decodeStrict(t, call.Type, call.Body)
				checkBinary(t, got)
				readsNamespace := func(id string) bool { return slices.Contains(call.Grants, "namespace:"+id) }
				readable := slices.DeleteFunc(slices.Clone(repos), func(r *factoryv1.ImageRepository) bool {
					return !readsNamespace(r.NamespaceId) && !slices.Contains(call.Grants, "repository:"+r.ImageRepoId)
				})
				after, known := positions[call.PageToken]
				if !known {
					t.Fatalf("call %d: page_token %q isn't from an earlier page", i, call.PageToken)
				}
				var want proto.Message
				var next, last string
				more, status := false, 200
				switch seq.Route {
				case "GET /api/v1/namespaces":
					var visible []*factoryv1.Namespace
					for _, n := range namespaces {
						if readsNamespace(n.NamespaceId) {
							visible = append(visible, n)
						} else if slices.ContainsFunc(readable, func(r *factoryv1.ImageRepository) bool { return r.NamespaceId == n.NamespaceId }) {
							visible = append(visible, &factoryv1.Namespace{FactoryId: n.FactoryId, NamespaceId: n.NamespaceId, Slug: n.Slug})
						}
					}
					visible, more = factoryPage(visible, (*factoryv1.Namespace).GetSlug, after, call.PageSize)
					if list, ok := got.(*factoryv1.ListNamespacesResponse); ok {
						next = list.NextPageToken
					}
					if more {
						last = visible[len(visible)-1].Slug
					}
					want = &factoryv1.ListNamespacesResponse{FactoryId: factoryID, Namespaces: visible, NextPageToken: next}
				case "GET /api/v1/namespaces/{namespace_id}/repositories":
					visible := slices.DeleteFunc(readable, func(r *factoryv1.ImageRepository) bool { return r.NamespaceId != seq.Target })
					if len(visible) == 0 && !readsNamespace(seq.Target) {
						status = 404
						want = &factoryv1.FactoryError{Code: factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_NAMESPACE_NOT_FOUND, Message: "No such namespace."}
						break
					}
					visible, more = factoryPage(visible, (*factoryv1.ImageRepository).GetName, after, call.PageSize)
					if list, ok := got.(*factoryv1.ListImageRepositoriesResponse); ok {
						next = list.NextPageToken
					}
					if more {
						last = visible[len(visible)-1].Name
					}
					want = &factoryv1.ListImageRepositoriesResponse{FactoryId: factoryID, Repositories: visible, NextPageToken: next}
				case "GET /api/v1/repositories/{image_repo_id}":
					if at := slices.IndexFunc(readable, func(r *factoryv1.ImageRepository) bool { return r.ImageRepoId == seq.Target }); at >= 0 {
						want = readable[at]
					} else {
						status = 404
						want = &factoryv1.FactoryError{Code: factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_REPOSITORY_NOT_FOUND, Message: "No such image repository."}
					}
				default:
					t.Fatalf("no model for %s", seq.Route)
				}
				if call.Status != status || !proto.Equal(got, want) {
					t.Errorf("call %d: %d %v, want %d %v", i, call.Status, got, status, want)
				}
				if (next != "") != more {
					t.Errorf("call %d: next_page_token %q, more follows: %t", i, next, more)
				}
				if more {
					positions[next] = last
				}
			}
		})
	}
}

// factoryReach returns everything reachable from the roots.
func factoryReach(references map[string][]string, roots []string) map[string]bool {
	reached := map[string]bool{}
	var mark func(string)
	mark = func(n string) {
		if !reached[n] {
			reached[n] = true
			for _, child := range references[n] {
				mark(child)
			}
		}
	}
	for _, root := range roots {
		mark(root)
	}
	return reached
}

// TestFactoryGCBarrier checks that a change is only answered with success if
// what it refers to outlives the sweep.
func TestFactoryGCBarrier(t *testing.T) {
	gc := loadFactoryVectors(t).GCBarrier
	for _, c := range gc.Changes {
		t.Run(c.ID, func(t *testing.T) {
			before := c.Arrives == "before_mark"
			roots := slices.Clone(gc.Pinned)
			if before {
				roots = append(roots, c.Needs...)
			}
			reached := factoryReach(gc.References, roots)
			kept := slices.DeleteFunc(slices.Clone(gc.Stored), func(n string) bool { return !reached[n] })
			if !slices.Equal(kept, c.Kept) {
				t.Errorf("kept %v, want %v", c.Kept, kept)
			}
			complete := !slices.ContainsFunc(c.Needs, func(n string) bool { return !reached[n] })
			outcomes := c.Outcomes
			if !before {
				refused := factoryOutcome{Status: 503}
				if strings.Contains(c.Route, " /api/v1/") {
					refused = factoryOutcome{409, factoryv1.FactoryErrorCode_FACTORY_ERROR_CODE_GC_IN_PROGRESS.String()}
				}
				if len(outcomes) != 2 || outcomes[0] != refused {
					t.Fatalf("outcomes %v, want %v or the answer after waiting", outcomes, refused)
				}
				outcomes = outcomes[1:]
			}
			if len(outcomes) != 1 {
				t.Fatalf("outcomes %v, want one", outcomes)
			}
			if success := outcomes[0].Status == 200 || outcomes[0].Status == 201; success != complete {
				t.Errorf("answer %v, but everything it needs is kept: %t", outcomes[0], complete)
			}
			if code, ok := factoryv1.FactoryErrorCode_value[outcomes[0].Error]; ok && factoryStatus[factoryv1.FactoryErrorCode(code)] != outcomes[0].Status {
				t.Errorf("%s with status %d", outcomes[0].Error, outcomes[0].Status)
			}
		})
	}
}

// TestFactoryGCReachability computes what is unreferenced from the graph.
func TestFactoryGCReachability(t *testing.T) {
	gc := loadFactoryVectors(t).GC
	var manifests, roots []string
	for _, r := range gc.Repositories {
		manifests = append(manifests, r.Manifests...)
		roots = slices.Concat(roots, r.Pinned, r.Tagged)
	}
	reached := factoryReach(gc.References, roots)
	isReached := func(n string) bool { return reached[n] }
	if got := slices.DeleteFunc(manifests, isReached); !slices.Equal(got, gc.UnreferencedManifests) {
		t.Errorf("unreferenced manifests %v, want %v", got, gc.UnreferencedManifests)
	}
	if got := slices.DeleteFunc(gc.Blobs, isReached); !slices.Equal(got, gc.UnreferencedBlobs) {
		t.Errorf("unreferenced blobs %v, want %v", got, gc.UnreferencedBlobs)
	}
}
