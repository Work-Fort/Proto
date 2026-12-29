package wire_test

import (
	"cmp"
	"encoding/json"
	"net/http"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"

	pylonv1 "github.com/Work-Fort/Proto/gen/go/workfort/pylon/v1"
)

type sharedUIVectors struct {
	Manifests []struct {
		ID    string          `json:"id"`
		Valid bool            `json:"valid"`
		Body  json.RawMessage `json:"body"`
	} `json:"manifests"`
	Negotiation []struct {
		ID       string   `json:"id"`
		Shell    []uint32 `json:"shell"`
		Bundle   []uint32 `json:"bundle"`
		Minimum  uint32   `json:"minimum"`
		Selected *uint32  `json:"selected"`
	} `json:"negotiation"`
	Voidable []struct {
		ID              string  `json:"id"`
		BuiltWith       string  `json:"built_with"`
		Loaded          string  `json:"loaded"`
		CompatibleSince *string `json:"compatible_since"`
		Compatible      bool    `json:"compatible"`
	} `json:"voidable"`
	Assets struct {
		Served struct {
			BuildID string   `json:"build_id"`
			Files   []string `json:"files"`
		} `json:"served"`
		Requests []struct {
			ID     string `json:"id"`
			Path   string `json:"path"`
			Status int    `json:"status"`
		} `json:"requests"`
	} `json:"assets"`
}

func loadSharedUIVectors(t *testing.T) sharedUIVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/pylon_shared_ui_manifest.json")
	if err != nil {
		t.Fatal(err)
	}
	var v sharedUIVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Manifests) == 0 || len(v.Negotiation) == 0 || len(v.Voidable) == 0 || len(v.Assets.Requests) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

const (
	sharedUIBuilds   = "/api/shared-ui/builds/"
	sharedUISegments = `[A-Za-z0-9_-][A-Za-z0-9._-]*(/[A-Za-z0-9_-][A-Za-z0-9._-]*)*`
)

var (
	sharedUIBuildID   = regexp.MustCompile(`^[0-9a-f]{64}$`)
	sharedUIEntry     = regexp.MustCompile(`^` + sharedUISegments + `$`)
	sharedUIExport    = regexp.MustCompile(`^\./` + sharedUISegments + `$`)
	sharedUIIntegrity = regexp.MustCompile(`^sha256-[A-Za-z0-9+/]{43}=$`)
	// exactSemver is the expression semver.org gives.
	exactSemver = regexp.MustCompile(`^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$`)
	allDigits   = regexp.MustCompile(`^\d+$`)
)

// validSharedUIManifest is check 1 of shared_ui.proto.
func validSharedUIManifest(m *pylonv1.SharedUIManifest) bool {
	versions := m.GetSupportedShellInterfaceVersions()
	if !sharedUIBuildID.MatchString(m.GetBuildId()) ||
		m.GetAssetBasePath() != sharedUIBuilds+m.GetBuildId()+"/" ||
		!sharedUIEntry.MatchString(m.GetEntryPath()) ||
		!sharedUIIntegrity.MatchString(m.GetEntryIntegrity()) ||
		len(versions) == 0 || slices.Contains(versions, 0) ||
		!exactSemver.MatchString(m.GetBuiltWithVoidableUi()) ||
		!exactSemver.MatchString(m.GetBuiltWithVoidableTheme()) {
		return false
	}
	keys := map[string]bool{}
	for _, mod := range m.GetModules() {
		if mod.GetKey() == "" || keys[mod.GetKey()] || !sharedUIExport.MatchString(mod.GetExportPath()) ||
			mod.GetMinShellInterfaceVersion() == 0 {
			return false
		}
		keys[mod.GetKey()] = true
	}
	return true
}

// compareNumbers compares decimals without leading zeros, of any length.
func compareNumbers(a, b string) int {
	return cmp.Or(cmp.Compare(len(a), len(b)), strings.Compare(a, b))
}

// compareSemver is the precedence of two valid versions (semver.org, item 11).
func compareSemver(a, b string) int {
	x, y := exactSemver.FindStringSubmatch(a), exactSemver.FindStringSubmatch(b)
	for i := 1; i <= 3; i++ {
		if c := compareNumbers(x[i], y[i]); c != 0 {
			return c
		}
	}
	switch {
	case x[4] == y[4]:
		return 0
	case x[4] == "":
		return 1
	case y[4] == "":
		return -1
	}
	return slices.CompareFunc(strings.Split(x[4], "."), strings.Split(y[4], "."), func(p, q string) int {
		pn, qn := allDigits.MatchString(p), allDigits.MatchString(q)
		switch {
		case pn && qn:
			return compareNumbers(p, q)
		case pn:
			return -1
		case qn:
			return 1
		}
		return strings.Compare(p, q)
	})
}

// voidableCompatible is check 2 of shared_ui.proto, for one library.
func voidableCompatible(builtWith, loaded string, since *string) bool {
	if !exactSemver.MatchString(builtWith) || !exactSemver.MatchString(loaded) {
		return false
	}
	if since == nil {
		return builtWith == loaded
	}
	return exactSemver.MatchString(*since) &&
		compareSemver(*since, builtWith) <= 0 && compareSemver(builtWith, loaded) <= 0
}

// selectInterfaceVersion is check 3 of shared_ui.proto; 0 means none.
func selectInterfaceVersion(shell, bundle []uint32, minimum uint32) uint32 {
	var best uint32
	for _, v := range bundle {
		if v >= minimum && slices.Contains(shell, v) {
			best = max(best, v)
		}
	}
	return best
}

func TestSharedUIManifests(t *testing.T) {
	for _, v := range loadSharedUIVectors(t).Manifests {
		t.Run(v.ID, func(t *testing.T) {
			m := decodeStrict(t, "workfort.pylon.v1.SharedUIManifest", v.Body).(*pylonv1.SharedUIManifest)
			checkBinary(t, m)
			if got := validSharedUIManifest(m); got != v.Valid {
				t.Errorf("valid %v, want %v", got, v.Valid)
			}
		})
	}
}

func TestSharedUIInterfaceNegotiation(t *testing.T) {
	for _, v := range loadSharedUIVectors(t).Negotiation {
		t.Run(v.ID, func(t *testing.T) {
			var want uint32
			if v.Selected != nil {
				want = *v.Selected
			}
			if got := selectInterfaceVersion(v.Shell, v.Bundle, v.Minimum); got != want {
				t.Errorf("selected %d, want %d", got, want)
			}
		})
	}
}

func TestSharedUIVoidableCompatibility(t *testing.T) {
	for _, v := range loadSharedUIVectors(t).Voidable {
		t.Run(v.ID, func(t *testing.T) {
			if got := voidableCompatible(v.BuiltWith, v.Loaded, v.CompatibleSince); got != v.Compatible {
				t.Errorf("compatible %v, want %v", got, v.Compatible)
			}
		})
	}
}

func TestSharedUIAssets(t *testing.T) {
	assets := loadSharedUIVectors(t).Assets
	for _, v := range assets.Requests {
		t.Run(v.ID, func(t *testing.T) {
			got := http.StatusNotFound
			file, ok := strings.CutPrefix(v.Path, sharedUIBuilds+assets.Served.BuildID+"/")
			if ok && slices.Contains(assets.Served.Files, file) {
				got = http.StatusOK
			}
			if got != v.Status {
				t.Errorf("status %d, want %d", got, v.Status)
			}
		})
	}
}
