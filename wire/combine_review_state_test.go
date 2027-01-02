package wire_test

import (
	"encoding/json"
	"os"
	"reflect"
	"slices"
	"testing"

	"google.golang.org/protobuf/proto"

	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
)

func TestPullRequestReviewState(t *testing.T) {
	raw, err := os.ReadFile("../contract-tests/combine_review_state.json")
	if err != nil {
		t.Fatal(err)
	}
	var v struct {
		States []struct {
			ID          string          `json:"id"`
			Body        json.RawMessage `json:"body"`
			HeadSHA     string          `json:"head_sha"`
			ViewedFiles []string        `json:"viewed_files"`
			Drafts      [][]any         `json:"drafts"`
		} `json:"states"`
	}
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.States) == 0 {
		t.Fatal("no states")
	}
	for _, c := range v.States {
		t.Run(c.ID, func(t *testing.T) {
			state := decodeStrict(t, "workfort.combine.v1.PullRequestReviewState", c.Body).(*combinev1.PullRequestReviewState)
			drafts := [][]any{}
			for _, d := range state.GetDrafts() {
				// JSON numbers are read as float64.
				drafts = append(drafts, []any{d.GetId(), d.GetPath(), float64(d.GetLine()), d.GetSide(), d.GetBody()})
			}
			if state.GetHeadSha() != c.HeadSHA || !slices.Equal(state.GetViewedFiles(), c.ViewedFiles) ||
				!reflect.DeepEqual(drafts, c.Drafts) {
				t.Errorf("read as %v", state)
			}
			bin, err := proto.Marshal(state)
			if err != nil {
				t.Fatal(err)
			}
			back := &combinev1.PullRequestReviewState{}
			if err := proto.Unmarshal(bin, back); err != nil || !proto.Equal(state, back) {
				t.Errorf("read back as %v (%v)", back, err)
			}
		})
	}
	// Nothing may name a user: the state is always the caller's.
	checkFieldNames(t, &combinev1.PullRequestReviewState{}, "head_sha", "viewed_files", "drafts")
	checkFieldNames(t, &combinev1.ReviewDraftComment{}, "id", "path", "line", "side", "body")
}
