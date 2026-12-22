package domainguard

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"testing/fstest"
)

var printCandidates = flag.Bool("print-candidates", false,
	"print every violation in exceptions-file format (retired-by left as TODO) and exit the test")

// TestProtoTreeIsDomainNeutral is the CI check: every violation in proto/ must
// be listed, exactly, in domain-neutrality.conf, and every entry must still
// match something.
func TestProtoTreeIsDomainNeutral(t *testing.T) {
	root := filepath.Join("..", "..")
	fsys := os.DirFS(filepath.Join(root, "proto"))
	if *printCandidates {
		all, err := Scan(fsys)
		if err != nil {
			t.Fatal(err)
		}
		for _, v := range all {
			fmt.Printf("%s %s %s TODO\n", v.Kind, v.File, v.Target)
		}
		return
	}
	exc, err := LoadExceptions(filepath.Join(root, "domain-neutrality.conf"))
	if err != nil {
		t.Fatal(err)
	}
	violations, stale, err := Check(fsys, exc)
	if err != nil {
		t.Fatal(err)
	}
	for _, v := range violations {
		t.Errorf("domain neutrality: %s", v)
	}
	for _, e := range stale {
		t.Errorf("domain-neutrality.conf:%d: stale exception %s %s %s matches nothing; remove it", e.Line, e.Kind, e.File, e.Target)
	}
	if len(violations) > 0 {
		t.Log("Service packages are generic: name things for what they are (app_id, not game_id) and import only workfort.common.v1, workfort.policy.v1, google/protobuf and the package itself. See README \"Domain neutrality\".")
	}
}

// fixture loads a testdata tree as an fs.FS rooted like proto/.
func fixture(t *testing.T, files map[string]string) fstest.MapFS {
	t.Helper()
	m := fstest.MapFS{}
	for dst, src := range files {
		b, err := os.ReadFile(filepath.Join("testdata", src))
		if err != nil {
			t.Fatal(err)
		}
		m[dst] = &fstest.MapFile{Data: b}
	}
	return m
}

func targets(vs []Violation) []string {
	var out []string
	for _, v := range vs {
		out = append(out, v.Kind+" "+v.Target)
	}
	return out
}

func TestFixtures(t *testing.T) {
	cases := []struct {
		name  string
		files map[string]string
		want  []string // kind + target of every violation; empty means pass
	}{
		{
			name:  "game_id in nexus.v1 fails",
			files: map[string]string{"workfort/nexus/v1/job.proto": "nexus_game_id.proto"},
			want:  []string{"decl workfort.nexus.v1.JobOutputSink.game_id"},
		},
		{
			name: "flow.v1 importing combine.v1 fails",
			files: map[string]string{
				"workfort/flow/v1/gate.proto":          "flow_imports_combine.proto",
				"workfort/combine/v1/web_bundle.proto": "combine_bundle.proto",
			},
			want: []string{"import workfort/combine/v1/web_bundle.proto"},
		},
		{
			name:  "policy.v1 save and saved pass",
			files: map[string]string{"workfort/policy/v1/policy.proto": "policy_save.proto"},
		},
		{
			name:  "product types and names fail",
			files: map[string]string{"workfort/pylon/v1/game_control.proto": "pylon_game_control.proto"},
			want: []string{
				"decl workfort.pylon.v1.ArcadeEntry",
				"decl workfort.pylon.v1.GameControl",
				"decl workfort.pylon.v1.GameControl.player_name",
				"decl workfort.pylon.v1.GameControl.saves",
				"decl workfort.pylon.v1.GameControlService",
				"decl workfort.pylon.v1.GameControlService.LoadSave",
				"decl workfort.pylon.v1.PlayerKind",
				"decl workfort.pylon.v1.PlayerKind.PLAYER_KIND_UNSPECIFIED",
				"decl workfort.pylon.v1.SaveSlot",
				"file game_control.proto",
			},
		},
		{
			name: "non-web sink passes the Nexus and Flow contracts",
			files: map[string]string{
				"workfort/nexus/v1/job.proto":      "../../../proto/workfort/nexus/v1/job.proto",
				"workfort/flow/v1/item_gate.proto": "../../../proto/workfort/flow/v1/item_gate.proto",
			},
			// job.proto still carries its legacy fields; the generic sink
			// itself (JobOutputSink.type/target, OutputSinkReceipt) and
			// ItemGate add nothing else.
			want: []string{
				"decl workfort.nexus.v1.JobOutputSink.game_id",
				"import workfort/combine/v1/web_bundle.proto",
			},
		},
		{
			name:  "plain HTTP service route passes the Pylon route contract",
			files: map[string]string{"workfort/pylon/v1/route.proto": "../../../proto/workfort/pylon/v1/route.proto"},
		},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			vs, stale, err := Check(fixture(t, c.files), nil)
			if err != nil {
				t.Fatal(err)
			}
			if len(stale) != 0 {
				t.Fatalf("stale: %v", stale)
			}
			got := strings.Join(targets(vs), "\n")
			want := strings.Join(c.want, "\n")
			if got != want {
				t.Errorf("violations:\n%s\nwant:\n%s", got, want)
			}
		})
	}
}

func TestExceptionsAreExact(t *testing.T) {
	fsys := fixture(t, map[string]string{"workfort/nexus/v1/job.proto": "nexus_game_id.proto"})
	exact := []Exception{{Kind: KindDecl, File: "workfort/nexus/v1/job.proto", Target: "workfort.nexus.v1.JobOutputSink.game_id", RetiredBy: "wi_313de8cb"}}
	if vs, stale, _ := Check(fsys, exact); len(vs) != 0 || len(stale) != 0 {
		t.Fatalf("exact exception: violations %v stale %v", vs, stale)
	}
	// The same declaration in another file, or a parent message, is not
	// covered, and an exception that matches nothing is reported.
	wrong := []Exception{
		{Kind: KindDecl, File: "workfort/nexus/v1/vm.proto", Target: "workfort.nexus.v1.JobOutputSink.game_id", RetiredBy: "wi_313de8cb"},
		{Kind: KindDecl, File: "workfort/nexus/v1/job.proto", Target: "workfort.nexus.v1.JobOutputSink", RetiredBy: "wi_313de8cb"},
	}
	vs, stale, _ := Check(fsys, wrong)
	if len(vs) != 1 || len(stale) != 2 {
		t.Fatalf("inexact exceptions: violations %v stale %v", vs, stale)
	}
}

func TestLoadExceptionsRejectsBadEntries(t *testing.T) {
	for name, line := range map[string]string{
		"no work item":     "decl workfort/nexus/v1/job.proto workfort.nexus.v1.JobOutputSink.game_id\n",
		"bad work item":    "decl workfort/nexus/v1/job.proto workfort.nexus.v1.JobOutputSink.game_id later\n",
		"package wildcard": "pkg workfort/nexus/v1/job.proto workfort.nexus.v1 wi_313de8cb\n",
		"directory":        "import workfort/nexus/v1/ workfort/combine/v1/web_bundle.proto wi_313de8cb\n",
	} {
		t.Run(name, func(t *testing.T) {
			p := filepath.Join(t.TempDir(), "x.conf")
			if err := os.WriteFile(p, []byte(line), 0o600); err != nil {
				t.Fatal(err)
			}
			if _, err := LoadExceptions(p); err == nil {
				t.Fatal("accepted")
			}
		})
	}
}

func TestWords(t *testing.T) {
	for in, want := range map[string]string{
		"GameLaunchError":         "game launch error",
		"game_id":                 "game id",
		"A2UIResponded":           "a2 ui responded",
		"PLAYER_KIND_UNSPECIFIED": "player kind unspecified",
		"saved":                   "saved",
		"HTTPSRoute":              "https route",
	} {
		if got := strings.Join(Words(in), " "); got != want {
			t.Errorf("Words(%q) = %q, want %q", in, got, want)
		}
	}
}
