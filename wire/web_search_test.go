package wire_test

import (
	"testing"

	"google.golang.org/protobuf/proto"

	adjutantv1 "github.com/Work-Fort/Proto/gen/go/workfort/adjutant/v1"
	"github.com/Work-Fort/Proto/wire"
)

// webSearchSamples are outputs of Adjutant's websearch command.
func webSearchSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"adjutant/v1/web_search_response.json": &adjutantv1.WebSearchResponse{
			Query: proto.String("net/http timeouts"), Provider: proto.String("brave"),
			Results: []*adjutantv1.WebSearchResult{
				{Rank: 1, Title: proto.String("http package - net/http"), Url: "https://pkg.go.dev/net/http",
					Snippet: "Package http provides HTTP client and server implementations.", Provider: "brave"},
				// The provider gave neither a title nor an extract.
				{Rank: 2, Title: proto.String(""), Url: "https://example.com/timeouts", Provider: "brave"},
			},
		},
		"adjutant/v1/web_search_response_empty.json": &adjutantv1.WebSearchResponse{
			Query: proto.String("nothing"), Provider: proto.String("brave"),
		},
		"adjutant/v1/web_search_response_error.json": &adjutantv1.WebSearchResponse{
			Query: proto.String(""), Provider: proto.String("brave"),
			Error: &adjutantv1.WebSearchError{Code: "usage", Message: "give a query"},
		},
		"adjutant/v1/web_search_providers.json": &adjutantv1.WebSearchProviders{
			Providers: []*adjutantv1.WebSearchProvider{
				{Name: "brave", Default: proto.Bool(true), Ready: proto.Bool(true)},
				{Name: "gemini", Default: proto.Bool(false), Ready: proto.Bool(false),
					Error: &adjutantv1.WebSearchError{Code: "key_missing", Message: "no key is set up for this provider"}},
			},
		},
	}
}

// Output of Adjutant's hand-written structs is written back byte for byte,
// except that the wire helpers leave out an empty results list.
func TestWebSearchKeepsAdjutantOutput(t *testing.T) {
	for _, tc := range []struct {
		name, in, want string // want "" means in
		msg            proto.Message
	}{
		{"results", `{"query":"q","provider":"brave","results":[{"rank":1,"title":"","url":"https://go.dev","provider":"brave"},{"rank":2,"title":"Go","url":"https://go.dev/doc","snippet":"Docs","provider":"brave"}]}`, "", &adjutantv1.WebSearchResponse{}},
		{"nothing found", `{"query":"nothing","provider":"brave","results":[]}`, `{"query":"nothing","provider":"brave"}`, &adjutantv1.WebSearchResponse{}},
		{"failure", `{"query":"","provider":"","results":[],"error":{"code":"usage","message":"give a query"}}`, `{"query":"","provider":"","error":{"code":"usage","message":"give a query"}}`, &adjutantv1.WebSearchResponse{}},
		{"providers", `{"providers":[{"name":"brave","default":true,"ready":false,"error":{"code":"key_missing","message":"no key"}},{"name":"other","default":false,"ready":true}]}`, "", &adjutantv1.WebSearchProviders{}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if err := wire.Unmarshal([]byte(tc.in), tc.msg); err != nil {
				t.Fatal(err)
			}
			got, err := wire.Marshal(tc.msg)
			if err != nil {
				t.Fatal(err)
			}
			want := tc.want
			if want == "" {
				want = tc.in
			}
			if string(got) != want {
				t.Errorf("got  %s\nwant %s", got, want)
			}
		})
	}
}
