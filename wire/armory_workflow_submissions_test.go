package wire_test

import (
	"encoding/json"
	"os"
	"slices"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	armoryv1 "github.com/Work-Fort/Proto/gen/go/workfort/armory/v1"
)

type workflowSubmissionVectors struct {
	ArmoryWritten map[string][]string `json:"armory_written"`
	Bodies        []catalogEntryBody
}

func loadWorkflowSubmissionVectors(t *testing.T) workflowSubmissionVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/armory_workflow_submissions_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v workflowSubmissionVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Bodies) == 0 || len(v.ArmoryWritten) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func TestArmoryWorkflowSubmissionBodies(t *testing.T) {
	keys := loadWorkflowVectors(t).ManifestKeys
	checkWorkflow := func(t *testing.T, w *armoryv1.CatalogWorkflow) {
		t.Helper()
		if got := sha256Digest([]byte(canonicalWorkflow(t, keys, writeCatalogJSON(t, w)))); got != w.GetEntryDigest() {
			t.Errorf("%s: digest %s, want %s", w.GetId(), got, w.GetEntryDigest())
		}
	}
	// The text comes out of JSON and the binary format byte for byte.
	checkBundle := func(t *testing.T, w *armoryv1.CatalogWorkflow, bundle string) {
		t.Helper()
		if sha256Digest([]byte(bundle)) != w.GetBundleDigest() || len(bundle) != int(w.GetBundleSizeBytes()) {
			t.Errorf("%s: the bundle is not the one in the entry", w.GetId())
		}
	}
	checkReview := func(t *testing.T, r *armoryv1.WorkflowReview) {
		t.Helper()
		checkWorkflow(t, r.GetSubmission().GetWorkflow())
		if !proto.Equal(r.SecurityScan, r.GetSubmission().SecurityScan) {
			t.Error("the review has another security_scan than its submission")
		}
		if r.PublishedWorkflow != nil {
			checkWorkflow(t, r.PublishedWorkflow)
		}
	}
	types, statuses := map[string]bool{}, map[string]bool{}
	for _, c := range loadWorkflowSubmissionVectors(t).Bodies {
		t.Run(c.ID, func(t *testing.T) {
			m := decodeStrict(t, c.Type, c.Body)
			checkBinary(t, m)
			types[c.Type] = true
			// Armory can also write empty lists and zeros: they read the same.
			again := m.ProtoReflect().New().Interface()
			if err := protojson.Unmarshal(writeCatalogJSON(t, m), again); err != nil || !proto.Equal(again, m) {
				t.Errorf("with empty values: %v, %v", again, err)
			}
			switch m := m.(type) {
			case *armoryv1.SubmitWorkflowRequest:
				if m.GetBundle() == "" {
					t.Error("no bundle")
				}
			case *armoryv1.WorkflowSubmissionResponse:
				statuses[m.GetSubmission().GetStatus()] = true
				checkWorkflow(t, m.GetSubmission().GetWorkflow())
				if m.Bundle != nil {
					checkBundle(t, m.GetSubmission().GetWorkflow(), m.GetBundle())
				}
			case *armoryv1.ListMyWorkflowSubmissionsResponse:
				for _, s := range m.GetItems() {
					checkWorkflow(t, s.GetWorkflow())
				}
			case *armoryv1.WorkflowReviewResponse:
				checkReview(t, m.GetReview())
				checkBundle(t, m.GetReview().GetSubmission().GetWorkflow(), m.GetBundle())
				if (m.PublishedBundle != nil) != (m.GetReview().PublishedWorkflow != nil) {
					t.Error("only one of published_bundle and published_workflow is there")
				}
				if m.PublishedBundle != nil {
					checkBundle(t, m.GetReview().GetPublishedWorkflow(), m.GetPublishedBundle())
				}
			case *armoryv1.ListWorkflowReviewsResponse:
				for _, r := range m.GetItems() {
					checkReview(t, r)
				}
			default:
				t.Errorf("unexpected type %s", c.Type)
			}
		})
	}
	if len(types) != 5 || len(statuses) != 4 {
		t.Errorf("only types %v and statuses %v", types, statuses)
	}
}

// What only Armory writes is in no request, and the vectors name all of it.
func TestArmoryWorkflowRequestsHaveNoArmoryKeys(t *testing.T) {
	v := loadWorkflowSubmissionVectors(t)
	want := append(slices.Clone(loadWorkflowVectors(t).ArmoryKeys["workflow"]), "bundle_digest", "bundle_size_bytes")
	slices.Sort(want)
	if !slices.Equal(v.ArmoryWritten["workflow"], want) {
		t.Errorf("armory_written has %v, want %v", v.ArmoryWritten["workflow"], want)
	}
	requests := 0
	for _, c := range v.Bodies {
		if c.Type != "workfort.armory.v1.SubmitWorkflowRequest" {
			continue
		}
		requests++
		var body struct{ Workflow map[string]json.RawMessage }
		if err := json.Unmarshal(c.Body, &body); err != nil {
			t.Fatal(err)
		}
		for _, k := range v.ArmoryWritten["workflow"] {
			if body.Workflow[k] != nil {
				t.Errorf("%s has workflow.%s", c.ID, k)
			}
		}
		var assets []map[string]json.RawMessage
		if raw := body.Workflow["preview_assets"]; raw != nil {
			if err := json.Unmarshal(raw, &assets); err != nil {
				t.Fatal(err)
			}
		}
		for _, a := range assets {
			for _, k := range v.ArmoryWritten["preview_asset"] {
				if a[k] != nil {
					t.Errorf("%s has %s in a preview asset", c.ID, k)
				}
			}
		}
	}
	if requests == 0 {
		t.Error("no requests")
	}
}

// A WorkflowSubmission is a Submission with a workflow instead of an app, and without
// verifications: every other field is the same, also its number.
func TestArmoryWorkflowSubmissionMirrorsSubmission(t *testing.T) {
	app := (&armoryv1.Submission{}).ProtoReflect().Descriptor().Fields()
	workflow := (&armoryv1.WorkflowSubmission{}).ProtoReflect().Descriptor().Fields()
	for i := range app.Len() {
		a := app.Get(i)
		if a.Name() == "verifications" {
			if workflow.ByNumber(a.Number()) != nil {
				t.Errorf("%d is in use", a.Number())
			}
			continue
		}
		w := workflow.ByNumber(a.Number())
		if a.Name() == "app" {
			if w == nil || w.Name() != "workflow" {
				t.Errorf("no workflow: %v", w)
			}
			continue
		}
		if w == nil || w.Name() != a.Name() || w.Kind() != a.Kind() || w.HasPresence() != a.HasPresence() {
			t.Errorf("%s: got %v", a.Name(), w)
		}
	}
	if workflow.Len() != app.Len()-1 {
		t.Errorf("%d fields, want %d", workflow.Len(), app.Len()-1)
	}
}
