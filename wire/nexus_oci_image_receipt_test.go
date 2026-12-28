package wire_test

import (
	"encoding/json"
	"os"
	"regexp"
	"testing"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
)

// expectedImage is what a reader recorded when it dispatched the job.
type expectedImage struct {
	JobID                string `json:"job_id"`
	Attempt              int32  `json:"attempt"`
	ResolvedSourceCommit string `json:"resolved_source_commit"`
	RegistryID           string `json:"registry_id"`
	NamespaceID          string `json:"namespace_id"`
	ImageRepoID          string `json:"image_repo_id"`
	OutputKey            string `json:"output_key"`
}

type ociReceiptVectors struct {
	Expected expectedImage `json:"expected"`
	Jobs     []struct {
		ID       string          `json:"id"`
		Verified bool            `json:"verified"`
		Body     json.RawMessage `json:"body"`
	} `json:"jobs"`
	Finished []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"finished"`
}

func loadOciReceiptVectors(t *testing.T) ociReceiptVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_oci_image_receipt.json")
	if err != nil {
		t.Fatal(err)
	}
	var v ociReceiptVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Jobs) == 0 || len(v.Finished) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

var (
	fullCommit = regexp.MustCompile(`^([0-9a-f]{40}|[0-9a-f]{64})$`)
	hexSHA256  = regexp.MustCompile(`^[0-9a-f]{64}$`)
)

// imageVerified applies the rules of OciImageSinkReceipt.
func imageVerified(want expectedImage, job *nexusv1.Job) bool {
	receipt := job.GetSinkReceipt()
	image := receipt.GetOciImage()
	if image == nil {
		return false
	}
	for _, id := range []string{image.RegistryId, image.NamespaceId, image.ImageRepoId, image.OutputKey, image.MediaType} {
		if id == "" {
			return false
		}
	}
	return job.Id == want.JobID && job.Attempt == want.Attempt && job.State == "done" &&
		fullCommit.MatchString(job.ResolvedSourceCommit) && job.ResolvedSourceCommit == want.ResolvedSourceCommit &&
		receipt.Type == "oci-image" &&
		image.RegistryId == want.RegistryID && image.NamespaceId == want.NamespaceID &&
		image.ImageRepoId == want.ImageRepoID && image.OutputKey == want.OutputKey &&
		hexSHA256.MatchString(receipt.Digest) && image.ManifestDigest == "sha256:"+receipt.Digest
}

func TestOciImageReceiptJobs(t *testing.T) {
	vectors := loadOciReceiptVectors(t)
	seen := map[string]bool{}
	for _, v := range vectors.Jobs {
		seen[v.ID] = true
		t.Run(v.ID, func(t *testing.T) {
			job := decodeStrict(t, "workfort.nexus.v1.Job", v.Body).(*nexusv1.Job)
			checkBinary(t, job)
			if got := imageVerified(vectors.Expected, job); got != v.Verified {
				t.Errorf("verified %v, want %v", got, v.Verified)
			}
			// Evidence of an attempt that hasn't run yet would be inherited.
			if job.State == "pending" && (job.SinkReceipt != nil || job.ResolvedSourceCommit != "") {
				t.Error("a pending attempt has evidence")
			}
		})
	}
	for _, id := range []string{"oci-image", "stale-attempt", "requeued", "retry", "mismatched-digest", "web-bundle"} {
		if !seen[id] {
			t.Errorf("no vector %s", id)
		}
	}
}

func TestOciImageReceiptFinished(t *testing.T) {
	for _, v := range loadOciReceiptVectors(t).Finished {
		t.Run(v.ID, func(t *testing.T) {
			event := decodeStrict(t, "workfort.nexus.v1.JobFinished", v.Body).(*nexusv1.JobFinished)
			checkBinary(t, event)
			if got := event.SinkReceipt.OciImage != nil; got != (event.SinkReceipt.Type == "oci-image") {
				t.Errorf("sink type %s has oci_image: %v", event.SinkReceipt.Type, got)
			}
		})
	}
}

func TestOciImageReceiptFieldNumbers(t *testing.T) {
	for _, c := range []struct {
		m    proto.Message
		name protoreflect.Name
		want protoreflect.FieldNumber
	}{
		{&nexusv1.OutputSinkReceipt{}, "type", 1},
		{&nexusv1.OutputSinkReceipt{}, "ref", 2},
		{&nexusv1.OutputSinkReceipt{}, "digest", 3},
		{&nexusv1.OutputSinkReceipt{}, "oci_image", 4},
		{&nexusv1.Job{}, "sink_receipt", 27},
		{&nexusv1.Job{}, "resolved_source_commit", 29},
	} {
		if got := c.m.ProtoReflect().Descriptor().Fields().ByName(c.name).Number(); got != c.want {
			t.Errorf("%T.%s is field %d, want %d", c.m, c.name, got, c.want)
		}
	}
}
