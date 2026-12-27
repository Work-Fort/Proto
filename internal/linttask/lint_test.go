// Package linttask tests the .mise/tasks/lint script.
package linttask

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

const runs = 20

// fakeBuf records its arguments and fails "buf breaking" when asked to.
const fakeBuf = `#!/usr/bin/env bash
echo "$*" >>"$BUF_LOG"
if [[ "$1" == breaking ]]; then exit "${BUF_BREAKING_EXIT:-0}"; fi
`

type fixture struct {
	t      *testing.T
	script string
	repo   string
	log    string
	env    []string
}

func newFixture(t *testing.T) *fixture {
	t.Helper()
	script, err := filepath.Abs(filepath.Join("..", "..", ".mise", "tasks", "lint"))
	if err != nil {
		t.Fatal(err)
	}
	bin := t.TempDir()
	if err := os.WriteFile(filepath.Join(bin, "buf"), []byte(fakeBuf), 0o755); err != nil {
		t.Fatal(err)
	}
	f := &fixture{t: t, script: script, repo: t.TempDir(), log: filepath.Join(bin, "buf.log")}
	for _, kv := range os.Environ() {
		// A git hook's GIT_DIR and friends would point at the real repository.
		if !strings.HasPrefix(kv, "GIT_") {
			f.env = append(f.env, kv)
		}
	}
	f.env = append(f.env,
		"PATH="+bin+string(os.PathListSeparator)+os.Getenv("PATH"),
		"BUF_LOG="+f.log,
		"GIT_CONFIG_GLOBAL="+os.DevNull,
		"GIT_CONFIG_NOSYSTEM=1",
	)
	f.git("init", "-q", "-b", "work")
	return f
}

func (f *fixture) git(args ...string) {
	f.t.Helper()
	args = append([]string{"-c", "user.name=test", "-c", "user.email=test@example.invalid"}, args...)
	cmd := exec.Command("git", args...)
	cmd.Dir, cmd.Env = f.repo, f.env
	if out, err := cmd.CombinedOutput(); err != nil {
		f.t.Fatalf("git %v: %v\n%s", args, err, out)
	}
}

// commitProtos commits a proto/ tree whose file list is far larger than a pipe
// buffer, so piping it into a reader that exits early always raises SIGPIPE.
func (f *fixture) commitProtos() {
	f.t.Helper()
	dir := filepath.Join(f.repo, "proto", strings.Repeat("d", 200))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		f.t.Fatal(err)
	}
	for i := range 1000 {
		if err := os.WriteFile(filepath.Join(dir, fmt.Sprintf("%04d.proto", i)), nil, 0o644); err != nil {
			f.t.Fatal(err)
		}
	}
	f.git("add", ".")
	f.git("commit", "-q", "-m", "protos")
}

// lint runs the script and returns its output, the buf calls and its error.
func (f *fixture) lint(env ...string) (string, string, error) {
	f.t.Helper()
	if err := os.WriteFile(f.log, nil, 0o644); err != nil {
		f.t.Fatal(err)
	}
	cmd := exec.Command(f.script)
	cmd.Dir, cmd.Env = f.repo, append(append([]string{}, f.env...), env...)
	out, err := cmd.CombinedOutput()
	calls, readErr := os.ReadFile(f.log)
	if readErr != nil {
		f.t.Fatal(readErr)
	}
	return string(out), string(calls), err
}

func TestBreakingRunsEveryTime(t *testing.T) {
	for _, ref := range []string{"refs/heads/master", "refs/remotes/origin/master"} {
		t.Run(ref, func(t *testing.T) {
			f := newFixture(t)
			f.commitProtos()
			f.git("update-ref", ref, "HEAD")
			short := strings.TrimPrefix(strings.TrimPrefix(ref, "refs/heads/"), "refs/remotes/")
			want := "lint\nbreaking --against .git#ref=" + short + "\n"
			for i := range runs {
				out, calls, err := f.lint()
				if err != nil {
					t.Fatalf("run %d: %v\n%s", i, err, out)
				}
				if calls != want {
					t.Fatalf("run %d: buf calls = %q, want %q\n%s", i, calls, want, out)
				}
			}
		})
	}
}

func TestBreakingFailureFailsLint(t *testing.T) {
	f := newFixture(t)
	f.commitProtos()
	f.git("update-ref", "refs/heads/master", "HEAD")
	if out, _, err := f.lint("BUF_BREAKING_EXIT=100"); err == nil {
		t.Fatalf("lint passed although buf breaking failed\n%s", out)
	}
}

func TestMissingMasterFailsLint(t *testing.T) {
	f := newFixture(t)
	f.commitProtos()
	out, calls, err := f.lint()
	if err == nil {
		t.Fatalf("lint passed without a master ref to compare against\n%s", out)
	}
	if strings.Contains(calls, "breaking") || !strings.Contains(out, "no master or origin/master ref") {
		t.Fatalf("unexpected result: buf calls %q\n%s", calls, out)
	}
}
