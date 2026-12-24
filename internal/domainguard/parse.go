package domainguard

import (
	"fmt"
	"regexp"
	"strings"
)

// file is the part of a .proto file the guard needs.
type file struct {
	pkg     string
	imports []string
	decls   []decl
}

// decl is one named declaration. fqn is relative to the package
// (Message.Nested.field, Enum.VALUE, Service.Rpc).
type decl struct {
	kind string // message, enum, enum value, service, rpc, oneof, field
	name string
	fqn  string
}

var tokenRE = regexp.MustCompile(`"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|[A-Za-z_][A-Za-z0-9_.]*|[0-9][0-9A-Za-z_.+-]*|-|[{}()\[\];=<>,:]`)

// tokenize drops comments and returns the remaining tokens.
func tokenize(src string) []string {
	var b strings.Builder
	for i := 0; i < len(src); i++ {
		c := src[i]
		switch {
		case c == '"' || c == '\'':
			j := i + 1
			for j < len(src) && src[j] != c {
				if src[j] == '\\' {
					j++
				}
				j++
			}
			if j >= len(src) {
				j = len(src) - 1
			}
			b.WriteString(src[i : j+1])
			i = j
		case c == '/' && i+1 < len(src) && src[i+1] == '/':
			for i < len(src) && src[i] != '\n' {
				i++
			}
			b.WriteByte('\n')
		case c == '/' && i+1 < len(src) && src[i+1] == '*':
			end := strings.Index(src[i+2:], "*/")
			if end < 0 {
				i = len(src)
			} else {
				i += end + 3
			}
			b.WriteByte(' ')
		default:
			b.WriteByte(c)
		}
	}
	return tokenRE.FindAllString(b.String(), -1)
}

type scope struct {
	kind string // message, enum, service, oneof, other
	path string // fqn relative to the package; for oneof, its message's path
}

// parse reads the package, imports and declarations of a proto3 file. It is
// a small recursive scanner, not a full parser: buf lint guarantees the file
// is valid, so it only needs to find names.
func parse(src string) (*file, error) {
	toks := tokenize(src)
	f := &file{}
	var stack []scope
	cur := func() scope {
		if len(stack) == 0 {
			return scope{kind: "file"}
		}
		return stack[len(stack)-1]
	}
	join := func(a, b string) string {
		if a == "" {
			return b
		}
		return a + "." + b
	}
	// skipStatement skips to the ';' that ends a statement, stepping over
	// bracketed option values.
	skipStatement := func(i int) int {
		depth := 0
		for ; i < len(toks); i++ {
			switch toks[i] {
			case "{", "[", "(":
				depth++
			case "}", "]", ")":
				depth--
			case ";":
				if depth <= 0 {
					return i
				}
			}
		}
		return i
	}
	// startsStatement reports whether the token at i opens a statement and is
	// not itself a name there. Keywords are valid names in proto3: in
	// "string option = 1;" the word follows a type, and in an enum's
	// "package = 1;" it is followed by '='.
	startsStatement := func(i int) bool {
		if i > 0 && toks[i-1] != ";" && toks[i-1] != "{" && toks[i-1] != "}" {
			return false
		}
		return len(stack) == 0 || i+1 >= len(toks) || toks[i+1] != "="
	}
	for i := 0; i < len(toks); i++ {
		t := toks[i]
		s := cur()
		start := startsStatement(i)
		switch {
		case t == "}":
			if len(stack) == 0 {
				return nil, fmt.Errorf("unbalanced '}'")
			}
			stack = stack[:len(stack)-1]
		case t == ";":
		case start && (t == "option" || t == "reserved" || t == "extensions"),
			start && s.kind == "file" && (t == "syntax" || t == "edition"):
			i = skipStatement(i)
		case start && s.kind == "file" && t == "package":
			if i+1 < len(toks) {
				f.pkg = toks[i+1]
			}
			i = skipStatement(i)
		case start && s.kind == "file" && t == "import":
			j := i + 1
			if j < len(toks) && (toks[j] == "public" || toks[j] == "weak") {
				j++
			}
			if j < len(toks) {
				f.imports = append(f.imports, strings.Trim(toks[j], `"'`))
			}
			i = skipStatement(i)
		case (t == "message" || t == "enum" || t == "service" || t == "oneof") && i+2 < len(toks) && toks[i+2] == "{" && s.kind != "enum":
			name := toks[i+1]
			p := join(s.path, name)
			f.decls = append(f.decls, decl{kind: t, name: name, fqn: p})
			if t == "oneof" {
				stack = append(stack, scope{kind: "oneof", path: s.path})
			} else {
				stack = append(stack, scope{kind: t, path: p})
			}
			i += 2
		case start && t == "extend":
			for i < len(toks) && toks[i] != "{" {
				i++
			}
			stack = append(stack, scope{kind: "other"})
		case start && t == "rpc" && s.kind == "service" && i+1 < len(toks):
			name := toks[i+1]
			f.decls = append(f.decls, decl{kind: "rpc", name: name, fqn: join(s.path, name)})
			// Skip the signature, then either ';' or an option body.
			j := i + 2
			for j < len(toks) && toks[j] != ";" && toks[j] != "{" {
				j++
			}
			if j < len(toks) && toks[j] == "{" {
				stack = append(stack, scope{kind: "other"})
			}
			i = j
		case t == "=" && i > 0 && (s.kind == "message" || s.kind == "oneof" || s.kind == "enum"):
			name := toks[i-1]
			kind := "field"
			if s.kind == "enum" {
				kind = "enum value"
			}
			f.decls = append(f.decls, decl{kind: kind, name: name, fqn: join(s.path, name)})
			i = skipStatement(i)
		case t == "{":
			// Unknown block (for example an rpc or aggregate option body).
			stack = append(stack, scope{kind: "other"})
		}
	}
	if len(stack) != 0 {
		return nil, fmt.Errorf("unbalanced '{'")
	}
	return f, nil
}
