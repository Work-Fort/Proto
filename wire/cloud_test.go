package wire_test

import (
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

func samplePoolCheck() *nexusv1.CloudPoolCheck {
	return &nexusv1.CloudPoolCheck{
		Pool: "burst", Healthy: false, CheckedAt: timestamppb.New(firedAt),
		Items: []*nexusv1.CloudPoolCheckItem{
			{Name: "credentials", Required: true, Status: "ok", Detail: "expires in 55m"},
			{Name: "queue_time_limit", Required: true, Status: "failed", Detail: "no time-limit action on the queue"},
			{Name: "instance_metadata", Required: false, Status: "warning", Detail: "options not readable by the pool identity"},
		},
	}
}

func samplePool() *nexusv1.CloudPool {
	return &nexusv1.CloudPool{
		Name: "burst", Provider: "aws-batch",
		Limits:        &nexusv1.CloudPoolLimits{Vcpus: 16, MemoryGib: 64, DiskGib: 100},
		MaxConcurrent: 4, MaxJobMinutes: 120, MaxQueueMinutes: 30,
		Running: 2, Pending: 1, Healthy: true, Brokered: true,
		EstimatedSpendToday: 1.25, Currency: "USD", DailyBudget: 20,
		UnfitProfiles: []*nexusv1.CloudProfileMisfit{
			{Profile: "big-shard", Reason: "memory_gib 128 exceeds the pool limit 64"},
		},
		Architectures: []string{"amd64"},
	}
}

// cloudSamples are the Nexus cloud runtime bodies (Nexus BYOC design, 8.2).
func cloudSamples() map[string]proto.Message {
	detail := samplePool()
	detail.Account, detail.Region, detail.Queue = "main", "region-1", "nexus-burst"
	detail.ExecutionRole, detail.Bucket = "nexus-exec", "nexus-staging"
	detail.LastCheck = samplePoolCheck()
	started := firedAt.Add(2 * time.Minute)
	finished := started.Add(10 * time.Minute)
	return map[string]proto.Message{
		"nexus/v1/list_cloud_pools_response.json": &nexusv1.ListCloudPoolsResponse{
			Pools: []*nexusv1.CloudPool{samplePool()},
		},
		"nexus/v1/cloud_pool_detail.json": detail,
		"nexus/v1/cloud_pool_check.json":  samplePoolCheck(),
		"nexus/v1/cloud_usage_response.json": &nexusv1.CloudUsageResponse{
			Rows: []*nexusv1.CloudUsageRow{{
				JobId: "job_41", Attempt: 1, Owner: "flow", Pool: "burst", Provider: "aws-batch",
				ProviderJobId: "task-0001", VcpusMilli: 2000, MemoryMib: 8192, DiskGib: 40, Arch: "amd64",
				SubmittedAt: timestamppb.New(firedAt), StartedAt: timestamppb.New(started),
				FinishedAt: timestamppb.New(finished), BilledSeconds: 600, Outcome: "done",
				EstimatedCost: 0.0198, Currency: "USD",
			}},
			Totals: []*nexusv1.CloudUsageTotal{{Currency: "USD", Tasks: 1, BilledSeconds: 600, EstimatedCost: 0.0198}},
		},
		"nexus/v1/job_remote_status.json": &nexusv1.JobRemoteStatus{
			Pool: "burst", Provider: "aws-batch", TaskName: "nexus-job_41-1", ProviderJobId: "task-0001",
			LogCursor: "c1", State: "running", StatusReason: "Task started",
			QueuedSeconds: 42, RunningSeconds: 120, EstimatedCost: 0.004, Currency: "USD",
		},
		"nexus/v1/job_started_cloud.json": &nexusv1.JobStarted{
			JobId: "job_41", Owner: "flow", State: "running", At: timestamppb.New(started),
			Lane: "cloud", Attempt: 1, Runtime: "cloud:burst", CloudPool: "burst",
		},
		"nexus/v1/job_finished_cloud.json": &nexusv1.JobFinished{
			JobId: "job_41", Owner: "flow", State: "done", At: timestamppb.New(finished),
			Runtime: "cloud:burst", CloudPool: "burst",
		},
	}
}

func TestCloudPoolListOmitsAdminDetail(t *testing.T) {
	raw, err := wire.Marshal(samplePool())
	if err != nil {
		t.Fatal(err)
	}
	for _, key := range []string{"account", "region", "queue", "execution_role", "job_role", "bucket", "last_check"} {
		if strings.Contains(string(raw), `"`+key+`"`) {
			t.Errorf("list view carries admin key %q: %s", key, raw)
		}
	}
}

func TestLocalJobEventsOmitCloudFields(t *testing.T) {
	raw, err := wire.Marshal(&nexusv1.JobFinished{JobId: "job_1", State: "done"})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(raw), "runtime") || strings.Contains(string(raw), "cloud_pool") {
		t.Fatalf("local job event carries cloud fields: %s", raw)
	}
}

func TestCloudInt64AcceptsNumbers(t *testing.T) {
	var row nexusv1.CloudUsageRow
	if err := wire.Unmarshal([]byte(`{"job_id":"job_1","billed_seconds":600}`), &row); err != nil {
		t.Fatal(err)
	}
	if row.GetBilledSeconds() != 600 {
		t.Fatalf("billed_seconds = %d", row.GetBilledSeconds())
	}
}
