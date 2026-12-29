package wire_test

import (
	"encoding/json"
	"os"
	"strconv"
	"testing"

	"google.golang.org/protobuf/proto"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

type delegatedReadVectors struct {
	Messages []struct {
		ID   string          `json:"id"`
		Type string          `json:"type"`
		Body json.RawMessage `json:"body"`
	} `json:"messages"`
	Calls []struct {
		ID      string          `json:"id"`
		Route   string          `json:"route"`
		PathID  string          `json:"path_id"`
		Type    string          `json:"type"`
		Body    json.RawMessage `json:"body"`
		Refused string          `json:"refused"`
	} `json:"calls"`
	UnknownNames []struct {
		ID      string          `json:"id"`
		Body    json.RawMessage `json:"body"`
		Refused string          `json:"refused"`
	} `json:"unknown_names"`
	Links []struct {
		ID       string          `json:"id"`
		Bytes    string          `json:"bytes"`
		Complete bool            `json:"complete"`
		Body     json.RawMessage `json:"body"`
	} `json:"links"`
	NumericBytes struct {
		Bytes string          `json:"bytes"`
		Body  json.RawMessage `json:"body"`
	} `json:"numeric_bytes"`
}

func loadDelegatedReadVectors(t *testing.T) delegatedReadVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_delegated_job_read.json")
	if err != nil {
		t.Fatal(err)
	}
	var v delegatedReadVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Messages) == 0 || len(v.Calls) == 0 || len(v.UnknownNames) == 0 || len(v.Links) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

// binaryTrip returns a copy that went through the binary format.
func binaryTrip[T proto.Message](t *testing.T, m T) T {
	t.Helper()
	b, err := proto.Marshal(m)
	if err != nil {
		t.Fatal(err)
	}
	out := m.ProtoReflect().New().Interface()
	if err := proto.Unmarshal(b, out); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(m, out) {
		t.Errorf("%T changes in the binary format", m)
	}
	return out.(T)
}

// delegatedJobs are the jobs that Nexus has in the vectors.
func delegatedJobs(t *testing.T, v delegatedReadVectors) map[string]*nexusv1.Job {
	t.Helper()
	jobs := map[string]*nexusv1.Job{}
	for _, m := range v.Messages {
		if m.Type == "workfort.nexus.v1.Job" {
			job := decodeStrict(t, m.Type, m.Body).(*nexusv1.Job)
			jobs[job.Id] = job
		}
	}
	return jobs
}

// refusedContext applies the checks of delegated_job_read.proto that need only
// the request and the stored job, for a read for a work item. It returns what is
// refused first.
func refusedContext(c *nexusv1.DelegatedJobReadContext, route, pathID string, jobs map[string]*nexusv1.Job) string {
	const agents = "urn:workfort:hive:agents"
	operation := map[string]nexusv1.DelegatedJobReadOperation{
		"read":     nexusv1.DelegatedJobReadOperation_DELEGATED_JOB_READ_OPERATION_READ_JOB,
		"log":      nexusv1.DelegatedJobReadOperation_DELEGATED_JOB_READ_OPERATION_READ_LOG,
		"artifact": nexusv1.DelegatedJobReadOperation_DELEGATED_JOB_READ_OPERATION_GET_ARTIFACT_LINK,
	}[route]
	human := c.GetActingKind() == commonv1.ActingPrincipalKind_ACTING_PRINCIPAL_KIND_HUMAN
	agent := c.GetActingKind() == commonv1.ActingPrincipalKind_ACTING_PRINCIPAL_KIND_AGENT
	job := jobs[pathID]
	switch {
	case c == nil:
		return "context"
	case !human && !agent:
		return "acting_kind"
	case c.ActorIssuer == "", c.ActorSubject == "", agent != (c.ActorIssuer == agents):
		return "actor"
	case operation == 0 || c.Operation != operation:
		return "operation"
	case c.JobId == "" || c.JobId != pathID:
		return "job_id"
	case c.WorkItemId == "":
		return "work_item_id"
	case c.InstanceId == "":
		return "instance_id"
	case c.HiveProjectId == "" || c.HiveProjectId != job.GetHiveProjectId():
		return "hive_project_id"
	case c.Attempt < 1 || c.Attempt != job.GetAttempt():
		return "attempt"
	}
	return ""
}

func TestDelegatedJobReadMessages(t *testing.T) {
	v := loadDelegatedReadVectors(t)
	project := map[string]string{}
	for _, m := range v.Messages {
		switch msg := binaryTrip(t, decodeStrict(t, m.Type, m.Body)).(type) {
		case *nexusv1.SubmitJobRequest:
			project[m.ID] = msg.HiveProjectId
		case *nexusv1.Job:
			project[m.ID] = msg.HiveProjectId
		}
	}
	const prj = "prj_7d1e4c52-0b8f-4c57-9a34-2f6f1f0c9b11"
	for id, want := range map[string]string{
		"submit-with-project": prj, "submit-without-project": "", "job-with-project": prj, "job-legacy": "",
	} {
		if got, ok := project[id]; !ok || got != want {
			t.Errorf("%s: hive_project_id %q, want %q", id, got, want)
		}
	}
}

func TestDelegatedJobReadCalls(t *testing.T) {
	v := loadDelegatedReadVectors(t)
	jobs := delegatedJobs(t, v)
	for _, c := range v.Calls {
		t.Run(c.ID, func(t *testing.T) {
			var got string
			switch req := binaryTrip(t, decodeStrict(t, c.Type, c.Body)).(type) {
			case *nexusv1.DelegatedJobReadRequest:
				got = refusedContext(req.Context, c.Route, c.PathID, jobs)
			case *nexusv1.DelegatedJobLogRequest:
				got = refusedContext(req.Context, c.Route, c.PathID, jobs)
				if got == "" && req.Step == "" {
					got = "step"
				} else if got == "" && req.Tail < 0 {
					got = "tail"
				}
			case *nexusv1.DelegatedJobArtifactLinkRequest:
				got = refusedContext(req.Context, c.Route, c.PathID, jobs)
				if got == "" && req.Name == "" {
					got = "name"
				}
			default:
				t.Fatalf("%T is no request", req)
			}
			if got != c.Refused {
				t.Errorf("refused %q, want %q", got, c.Refused)
			}
		})
	}
}

// The wire helpers read an enum name that isn't defined as unspecified.
func TestDelegatedJobReadUnknownNames(t *testing.T) {
	v := loadDelegatedReadVectors(t)
	jobs := delegatedJobs(t, v)
	for _, u := range v.UnknownNames {
		var req nexusv1.DelegatedJobReadRequest
		if err := wire.Unmarshal(u.Body, &req); err != nil {
			t.Errorf("%s: %v", u.ID, err)
			continue
		}
		if got := refusedContext(req.Context, "read", req.Context.GetJobId(), jobs); got != u.Refused {
			t.Errorf("%s: refused %q, want %q", u.ID, got, u.Refused)
		}
	}
}

// An enum value added later reaches an older binary reader as a number.
func TestDelegatedJobReadUnknownNumbersInBinary(t *testing.T) {
	v := loadDelegatedReadVectors(t)
	jobs := delegatedJobs(t, v)
	call := v.Calls[0]
	for _, tc := range []struct {
		want   string
		change func(*nexusv1.DelegatedJobReadContext)
	}{
		{"", func(*nexusv1.DelegatedJobReadContext) {}},
		{"acting_kind", func(c *nexusv1.DelegatedJobReadContext) { c.ActingKind = 99 }},
		{"operation", func(c *nexusv1.DelegatedJobReadContext) { c.Operation = 99 }},
	} {
		req := decodeStrict(t, call.Type, call.Body).(*nexusv1.DelegatedJobReadRequest)
		tc.change(req.Context)
		if got := refusedContext(binaryTrip(t, req).Context, call.Route, call.PathID, jobs); got != tc.want {
			t.Errorf("refused %q, want %q", got, tc.want)
		}
	}
}

func TestDelegatedJobReadLinks(t *testing.T) {
	v := loadDelegatedReadVectors(t)
	for _, l := range v.Links {
		link := binaryTrip(t, decodeStrict(t, "workfort.nexus.v1.DelegatedJobArtifactLinkResponse", l.Body).(*nexusv1.DelegatedJobArtifactLinkResponse))
		if got := strconv.FormatInt(link.Bytes, 10); got != l.Bytes {
			t.Errorf("%s: bytes %s, want %s", l.ID, got, l.Bytes)
		}
		if got := link.Name != "" && link.Sha256 != "" && link.Url != "" && link.ExpiresAt != nil; got != l.Complete {
			t.Errorf("%s: complete %v, want %v", l.ID, got, l.Complete)
		}
	}
	var link nexusv1.DelegatedJobArtifactLinkResponse
	if err := wire.Unmarshal(v.NumericBytes.Body, &link); err != nil {
		t.Fatal(err)
	}
	out, err := wire.Marshal(&link)
	if err != nil {
		t.Fatal(err)
	}
	var written map[string]any
	if err := json.Unmarshal(out, &written); err != nil {
		t.Fatal(err)
	}
	if written["bytes"] != v.NumericBytes.Bytes {
		t.Errorf("bytes is written as %v, want the string %q", written["bytes"], v.NumericBytes.Bytes)
	}
}
