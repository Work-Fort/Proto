// Package domainguard enforces the domain-neutrality rule for the Proto
// tree (#nexus#1201, #nexus#1213): service packages carry no product
// identifiers (game_id, GameControl, Arcade*, Player*, *Save* types) and import
// only workfort.common.v1, workfort.policy.v1, google/protobuf and their own
// package. Legacy declarations that break the rule are listed, one exact
// declaration or import per line, in domain-neutrality.conf at the repo root.
package domainguard

import (
	"bufio"
	"fmt"
	"io/fs"
	"os"
	"path"
	"regexp"
	"sort"
	"strings"
	"unicode"
)

// ProductTerms are words that may not appear in any identifier (file name,
// package, message, enum, enum value, service, rpc, oneof or field). Only
// whole words of an identifier match: "saved" and plain comments pass.
var ProductTerms = map[string]bool{
	"arcade":  true,
	"game":    true,
	"games":   true,
	"gamer":   true,
	"player":  true,
	"players": true,
	"save":    true,
	"saves":   true,
}

// sharedPrefixes are the import paths every service package may use besides
// its own package directory.
var sharedPrefixes = []string{
	"google/protobuf/",
	"workfort/common/v1/",
	"workfort/policy/v1/",
}

// Kinds of violation and of exception.
const (
	KindFile    = "file"    // file name contains a product term
	KindPackage = "package" // package name contains a product term
	KindDecl    = "decl"    // declaration name contains a product term
	KindImport  = "import"  // import outside the allowed set
)

// Violation is one breach of the rule. Target is the fully qualified
// declaration, the package, the file name or the imported path.
type Violation struct {
	Kind   string
	File   string
	Target string
	Reason string
}

func (v Violation) key() string { return v.Kind + " " + v.File + " " + v.Target }

func (v Violation) String() string {
	return fmt.Sprintf("%s: %s %s: %s", v.File, v.Kind, v.Target, v.Reason)
}

// Exception allows exactly one legacy violation until RetiredBy lands.
type Exception struct {
	Kind, File, Target, RetiredBy string
	Line                          int
}

func (e Exception) key() string { return e.Kind + " " + e.File + " " + e.Target }

var workItemRE = regexp.MustCompile(`^wi_[0-9a-f]{6,}$`)

// LoadExceptions reads the exceptions file. Each non-blank, non-comment line
// is "<kind> <file> <target> <work item that retires it>". Kinds are file,
// package, decl and import; there is no way to exempt a whole package.
func LoadExceptions(name string) ([]Exception, error) {
	f, err := os.Open(name)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	var out []Exception
	seen := map[string]int{}
	sc := bufio.NewScanner(f)
	for n := 1; sc.Scan(); n++ {
		line := strings.TrimSpace(sc.Text())
		if i := strings.Index(line, "#"); i >= 0 {
			line = strings.TrimSpace(line[:i])
		}
		if line == "" {
			continue
		}
		parts := strings.Fields(line)
		if len(parts) != 4 {
			return nil, fmt.Errorf("%s:%d: want <kind> <file> <target> <work item>, got %q", name, n, line)
		}
		e := Exception{Kind: parts[0], File: parts[1], Target: parts[2], RetiredBy: parts[3], Line: n}
		switch e.Kind {
		case KindFile, KindPackage, KindDecl, KindImport:
		default:
			return nil, fmt.Errorf("%s:%d: unknown kind %q", name, n, e.Kind)
		}
		if !strings.HasSuffix(e.File, ".proto") {
			return nil, fmt.Errorf("%s:%d: file must be a .proto path, got %q", name, n, e.File)
		}
		if !workItemRE.MatchString(e.RetiredBy) {
			return nil, fmt.Errorf("%s:%d: %q must name the work item that retires it (wi_...)", name, n, e.RetiredBy)
		}
		if prev, ok := seen[e.key()]; ok {
			return nil, fmt.Errorf("%s:%d: duplicate of line %d", name, n, prev)
		}
		seen[e.key()] = n
		out = append(out, e)
	}
	return out, sc.Err()
}

// Check scans every .proto file under root and returns the violations not
// covered by an exception, plus the exceptions that matched nothing (stale
// entries must be removed when their declaration goes).
func Check(fsys fs.FS, exceptions []Exception) (violations []Violation, stale []Exception, err error) {
	all, err := Scan(fsys)
	if err != nil {
		return nil, nil, err
	}
	allowed := map[string]bool{}
	for _, e := range exceptions {
		allowed[e.key()] = true
	}
	used := map[string]bool{}
	for _, v := range all {
		if allowed[v.key()] {
			used[v.key()] = true
			continue
		}
		violations = append(violations, v)
	}
	for _, e := range exceptions {
		if !used[e.key()] {
			stale = append(stale, e)
		}
	}
	return violations, stale, nil
}

// Scan returns every violation in the tree, ignoring exceptions.
func Scan(fsys fs.FS) ([]Violation, error) {
	var out []Violation
	err := fs.WalkDir(fsys, ".", func(p string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() || !strings.HasSuffix(p, ".proto") {
			return nil
		}
		src, err := fs.ReadFile(fsys, p)
		if err != nil {
			return err
		}
		vs, err := checkFile(p, string(src))
		if err != nil {
			return fmt.Errorf("%s: %w", p, err)
		}
		out = append(out, vs...)
		return nil
	})
	sort.SliceStable(out, func(i, j int) bool { return out[i].key() < out[j].key() })
	return out, err
}

func checkFile(name, src string) ([]Violation, error) {
	f, err := parse(src)
	if err != nil {
		return nil, err
	}
	var out []Violation
	if t := productTerm(strings.TrimSuffix(path.Base(name), ".proto")); t != "" {
		out = append(out, Violation{KindFile, name, path.Base(name), fmt.Sprintf("file name contains product term %q", t)})
	}
	if f.pkg == "" {
		return nil, fmt.Errorf("no package statement")
	}
	if t := productTerm(f.pkg); t != "" {
		out = append(out, Violation{KindPackage, name, f.pkg, fmt.Sprintf("package contains product term %q", t)})
	}
	own := strings.ReplaceAll(f.pkg, ".", "/") + "/"
	for _, imp := range f.imports {
		if strings.HasPrefix(imp, own) || hasAnyPrefix(imp, sharedPrefixes) {
			continue
		}
		out = append(out, Violation{KindImport, name, imp,
			"service packages may import only workfort.common.v1, workfort.policy.v1, google/protobuf and their own package"})
	}
	for _, d := range f.decls {
		if t := productTerm(d.name); t != "" {
			out = append(out, Violation{KindDecl, name, f.pkg + "." + d.fqn,
				fmt.Sprintf("%s name contains product term %q", d.kind, t)})
		}
	}
	return out, nil
}

func hasAnyPrefix(s string, prefixes []string) bool {
	for _, p := range prefixes {
		if strings.HasPrefix(s, p) {
			return true
		}
	}
	return false
}

// productTerm returns the first product word in an identifier, or "".
func productTerm(ident string) string {
	for _, w := range Words(ident) {
		if ProductTerms[w] {
			return w
		}
	}
	return ""
}

// Words splits snake_case, SCREAMING_CASE, dotted and CamelCase identifiers
// into lowercase words: "GameLaunchError" -> game, launch, error;
// "A2UIResponded" -> a2, ui, responded; "game_id" -> game, id.
func Words(ident string) []string {
	var words []string
	for _, part := range strings.FieldsFunc(ident, func(r rune) bool { return r == '_' || r == '.' || r == '-' }) {
		rs := []rune(part)
		start := 0
		for i := 1; i < len(rs); i++ {
			prev, cur := rs[i-1], rs[i]
			split := false
			switch {
			case unicode.IsLower(prev) && unicode.IsUpper(cur):
				split = true
			case unicode.IsDigit(prev) && unicode.IsUpper(cur):
				split = true
			case unicode.IsUpper(prev) && unicode.IsUpper(cur) && i+1 < len(rs) && unicode.IsLower(rs[i+1]):
				split = true
			}
			if split {
				words = append(words, strings.ToLower(string(rs[start:i])))
				start = i
			}
		}
		words = append(words, strings.ToLower(string(rs[start:])))
	}
	return words
}
