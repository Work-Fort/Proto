package wire_test

import (
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	"github.com/Work-Fort/Proto/wire"
)

// workerJobSamples are the bodies of Flow's /v1/items/{id}/jobs routes.
func workerJobSamples() map[string]proto.Message {
	commit := strings.Repeat("0123456789", 4)
	created := time.Date(2026, 12, 24, 12, 0, 0, 0, time.UTC)
	done := &flowv1.WorkerJob{
		JobId: "job_1", WorkItemId: "wi_1", State: "done", Ended: true, Succeeded: true,
		Commit: commit, WebUrl: "https://nexus.example/jobs/job_1",
		Artifacts: []*flowv1.JobArtifact{
			{Name: "dist/report.txt", Bytes: 5120, Sha256: strings.Repeat("ab", 32)},
		},
		CreatedAt: timestamppb.New(created), UpdatedAt: timestamppb.New(created.Add(5 * time.Minute)),
		ArtifactsKnown: true, Profile: "go-large",
	}
	return map[string]proto.Message{
		"flow/v1/run_worker_job_request.json": &flowv1.RunWorkerJobRequest{
			Commands: []string{"mise run lint", "mise run test"}, Commit: commit,
			Branch: "feature-1", Env: map[string]string{"CI": "true"},
			Profile: "go", Large: true, SpawnAttemptId: "attempt_1", IdempotencyKey: "key_1",
		},
		"flow/v1/run_worker_job_request_minimal.json": &flowv1.RunWorkerJobRequest{
			Commands: []string{"mise run ci"}, Commit: commit, SpawnAttemptId: "attempt_1",
		},
		"flow/v1/worker_job.json": done,
		"flow/v1/list_worker_jobs_response.json": &flowv1.ListWorkerJobsResponse{
			Jobs: []*flowv1.WorkerJob{
				done,
				{
					JobId: "job_2", WorkItemId: "wi_1", State: "submit_failed", Ended: true,
					Error: "unknown profile", Commit: commit, Profile: "go",
					CreatedAt: timestamppb.New(created.Add(10 * time.Minute)),
					UpdatedAt: timestamppb.New(created.Add(10 * time.Minute)),
				},
				{
					JobId: "job_3", WorkItemId: "wi_1", State: "submitting", Commit: commit, Profile: "go",
					CreatedAt: timestamppb.New(created.Add(20 * time.Minute)),
					UpdatedAt: timestamppb.New(created.Add(20 * time.Minute)),
				},
			},
		},
	}
}

func TestWorkerJobRoundTrip(t *testing.T) {
	for name, msg := range workerJobSamples() {
		raw, err := wire.Marshal(msg)
		if err != nil {
			t.Fatal(err)
		}
		back := msg.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, back); err != nil {
			t.Fatal(err)
		}
		if !proto.Equal(msg, back) {
			t.Errorf("%s: got %v, want %v", name, back, msg)
		}
	}
}

// A running job leaves its false fields out, and explicit ones read the same.
func TestWorkerJobFalseIsOmitted(t *testing.T) {
	const want = `{"job_id":"job_1","work_item_id":"wi_1","state":"running"}`
	for _, raw := range []string{
		want,
		`{"job_id":"job_1","work_item_id":"wi_1","state":"running","ended":false,"succeeded":false,"artifacts":[],"artifacts_known":false}`,
	} {
		var msg flowv1.WorkerJob
		if err := wire.Unmarshal([]byte(raw), &msg); err != nil {
			t.Fatal(err)
		}
		if msg.Ended || msg.Succeeded || msg.ArtifactsKnown {
			t.Errorf("%s: got %v, want all false", raw, &msg)
		}
		got, err := wire.Marshal(&msg)
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != want {
			t.Errorf("got %s, want %s", got, want)
		}
	}
}
