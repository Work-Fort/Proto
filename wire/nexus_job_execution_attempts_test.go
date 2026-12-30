package wire_test

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"slices"
	"strings"
	"testing"

	"google.golang.org/protobuf/proto"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

const (
	roleWorker      = nexusv1.JobExecutionRole_JOB_EXECUTION_ROLE_WORKER
	roleHead        = nexusv1.JobExecutionRole_JOB_EXECUTION_ROLE_HEAD
	phaseMixed      = nexusv1.JobExecutionPhaseKind_JOB_EXECUTION_PHASE_KIND_UNSPECIFIED
	phaseFetch      = nexusv1.JobExecutionPhaseKind_JOB_EXECUTION_PHASE_KIND_FETCH
	phaseCommand    = nexusv1.JobExecutionPhaseKind_JOB_EXECUTION_PHASE_KIND_COMMAND
	evidenceMeasure = nexusv1.JobExecutionEvidence_JOB_EXECUTION_EVIDENCE_MEASURED
	evidenceApprox  = nexusv1.JobExecutionEvidence_JOB_EXECUTION_EVIDENCE_APPROXIMATE
	evidenceUnknown = nexusv1.JobExecutionEvidence_JOB_EXECUTION_EVIDENCE_UNKNOWN
)

type executionAttemptVectors struct {
	Answers []struct {
		ID              string          `json:"id"`
		Workers         int             `json:"workers"`
		CommandMs       int64           `json:"command_ms"`
		CommandComplete bool            `json:"command_complete"`
		Body            json.RawMessage `json:"body"`
	} `json:"answers"`
	Rereads []struct {
		ID            string          `json:"id"`
		Before        json.RawMessage `json:"before"`
		After         json.RawMessage `json:"after"`
		NewAttemptIDs []string        `json:"new_attempt_ids"`
	} `json:"rereads"`
	Invalid []struct {
		ID   string          `json:"id"`
		Body json.RawMessage `json:"body"`
	} `json:"invalid"`
}

func loadExecutionAttemptVectors(t *testing.T) executionAttemptVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/nexus_job_execution_attempts.json")
	if err != nil {
		t.Fatal(err)
	}
	var v executionAttemptVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	if len(v.Answers) == 0 || len(v.Rereads) == 0 || len(v.Invalid) == 0 {
		t.Fatal("no vectors")
	}
	return v
}

func decodeExecutionAttempts(t *testing.T, raw json.RawMessage) *nexusv1.ListJobExecutionAttemptsResponse {
	t.Helper()
	m := decodeStrict(t, "workfort.nexus.v1.ListJobExecutionAttemptsResponse", raw).(*nexusv1.ListJobExecutionAttemptsResponse)
	checkBinary(t, m)
	return m
}

// executionAnswer returns the vector with this ID.
func executionAnswer(t *testing.T, id string) *nexusv1.ListJobExecutionAttemptsResponse {
	t.Helper()
	for _, v := range loadExecutionAttemptVectors(t).Answers {
		if v.ID == id {
			return decodeExecutionAttempts(t, v.Body)
		}
	}
	t.Fatalf("no vector %s", id)
	return nil
}

func phaseOf(t *testing.T, a *nexusv1.JobExecutionAttempt, kind nexusv1.JobExecutionPhaseKind) *nexusv1.JobExecutionPhase {
	t.Helper()
	for _, p := range a.Phases {
		if p.Phase == kind {
			return p
		}
	}
	t.Fatalf("%s has no phase %s", a.AttemptId, kind)
	return nil
}

func checkExecutionPhase(p *nexusv1.JobExecutionPhase) error {
	switch {
	case p.PhaseId == "":
		return errors.New("no phase_id")
	case p.GetDurationMs() < 0:
		return errors.New("negative duration")
	case p.Evidence != evidenceMeasure && p.EvidenceReason == "":
		return errors.New("no evidence_reason")
	}
	switch p.Evidence {
	case evidenceMeasure:
		if p.DurationMs == nil {
			return errors.New("measured without a duration")
		}
		if p.EvidenceReason == "not_launched" {
			if p.Phase != phaseCommand || *p.DurationMs != 0 || p.StartedAt != "" || p.FinishedAt != "" {
				return errors.New("not launched, but it has a time")
			}
		} else if p.StartedAt == "" || p.FinishedAt == "" {
			return errors.New("measured without a start and an end")
		}
	case evidenceApprox:
		if p.DurationMs == nil {
			return errors.New("approximate without a duration")
		}
	case evidenceUnknown:
		if p.DurationMs != nil {
			return errors.New("unknown with a duration")
		}
	default:
		return errors.New("no evidence")
	}
	return nil
}

// checkExecutionAttempts applies the rules of job_execution_attempts.proto.
func checkExecutionAttempts(r *nexusv1.ListJobExecutionAttemptsResponse) error {
	seen := map[string]bool{}
	for _, a := range r.Attempts {
		if a.AttemptId == "" || seen[a.AttemptId] {
			return fmt.Errorf("attempt_id %q is empty or not unique", a.AttemptId)
		}
		seen[a.AttemptId] = true
		running := a.TerminalState == nexusv1.JobExecutionState_JOB_EXECUTION_STATE_RUNNING
		switch {
		case a.JobId == "" || a.Attempt < 1 || a.NodeId == "":
			return errors.New("not bound to a job, an attempt and a node")
		case a.JobId != r.JobId && a.HeadJobId != r.JobId:
			return errors.New("belongs to another job")
		case a.TerminalState == nexusv1.JobExecutionState_JOB_EXECUTION_STATE_UNSPECIFIED:
			return errors.New("no state")
		case running && a.FinishedAt != "":
			return errors.New("running, but ended")
		case a.Evidence == nexusv1.JobExecutionEvidence_JOB_EXECUTION_EVIDENCE_UNSPECIFIED:
			return errors.New("no evidence")
		case a.Evidence != evidenceMeasure && a.EvidenceReason == "":
			return errors.New("no evidence_reason")
		case a.Evidence == evidenceMeasure && (a.StartedAt == "" || a.FinishedAt == ""):
			return errors.New("measured without a start and an end")
		}
		switch a.Role {
		case roleWorker:
			if a.MemberJobId != "" {
				return errors.New("a worker with a member")
			}
		case roleHead:
			if a.HeadJobId != "" || len(a.Phases) != 0 || a.AllocatedMemoryMib != nil || a.AllocatedVcpus != nil || a.AllocatedDeviceClasses != nil {
				return errors.New("a head that ran something")
			}
		default:
			return errors.New("no role")
		}
		phases := map[string]bool{}
		for _, p := range a.Phases {
			if err := checkExecutionPhase(p); err != nil {
				return fmt.Errorf("phase %s: %w", p.PhaseId, err)
			}
			if phases[p.PhaseId] {
				return fmt.Errorf("phase_id %s is not unique", p.PhaseId)
			}
			phases[p.PhaseId] = true
		}
	}
	return nil
}

// commandRuntime counts the workers and adds up the known command runtime.
// complete is false when any part of it is unknown.
func commandRuntime(r *nexusv1.ListJobExecutionAttemptsResponse) (workers int, ms int64, complete bool) {
	complete = len(r.Attempts) > 0
	ran := map[string]bool{}
	for _, a := range r.Attempts {
		if a.Role != roleWorker {
			continue
		}
		workers++
		ran[a.JobId] = true
		command := false
		for _, p := range a.Phases {
			switch {
			case p.Phase == phaseMixed:
				complete = false
			case p.Phase == phaseCommand:
				command = true
				if p.DurationMs == nil {
					complete = false
				}
				ms += p.GetDurationMs()
			}
		}
		complete = complete && command
	}
	for _, a := range r.Attempts {
		if a.Role == roleHead && !ran[a.MemberJobId] {
			complete = false
		}
	}
	return workers, ms, complete
}

func TestJobExecutionAttemptAnswers(t *testing.T) {
	for _, v := range loadExecutionAttemptVectors(t).Answers {
		t.Run(v.ID, func(t *testing.T) {
			r := decodeExecutionAttempts(t, v.Body)
			if err := checkExecutionAttempts(r); err != nil {
				t.Error(err)
			}
			workers, ms, complete := commandRuntime(r)
			if workers != v.Workers || ms != v.CommandMs || complete != v.CommandComplete {
				t.Errorf("%d workers, %d ms, complete %v; want %d, %d, %v", workers, ms, complete, v.Workers, v.CommandMs, v.CommandComplete)
			}
		})
	}
}

func TestJobExecutionAttemptInvalid(t *testing.T) {
	for _, v := range loadExecutionAttemptVectors(t).Invalid {
		t.Run(v.ID, func(t *testing.T) {
			if checkExecutionAttempts(decodeExecutionAttempts(t, v.Body)) == nil {
				t.Error("accepted")
			}
		})
	}
}

func TestJobExecutionKnownZeroIsNotUnknownDuration(t *testing.T) {
	zero := phaseOf(t, executionAnswer(t, "known-zero").Attempts[0], phaseCommand)
	if zero.DurationMs == nil || *zero.DurationMs != 0 || zero.Evidence != evidenceMeasure {
		t.Errorf("known zero is %v", zero)
	}
	unknown := phaseOf(t, executionAnswer(t, "unknown-duration").Attempts[0], phaseCommand)
	if unknown.DurationMs != nil || unknown.Evidence != evidenceUnknown || unknown.EvidenceReason == "" {
		t.Errorf("unknown is %v", unknown)
	}
	for body, present := range map[string]bool{
		`{}`: false, `{"duration_ms":null}`: false, `{"duration_ms":"0"}`: true, `{"duration_ms":0}`: true,
	} {
		var p nexusv1.JobExecutionPhase
		if err := wire.Unmarshal([]byte(body), &p); err != nil {
			t.Fatalf("%s: %v", body, err)
		}
		checkBinary(t, &p)
		out, err := wire.Marshal(&p)
		if err != nil {
			t.Fatal(err)
		}
		if (p.DurationMs != nil) != present || strings.Contains(string(out), "duration_ms") != present {
			t.Errorf("%s: read as %v, written as %s", body, p.DurationMs, out)
		}
	}
}

// TestJobExecutionReattachKeepsAttemptID checks that only a new execution gets a
// new attempt_id, and that a record that stays keeps what identifies it.
func TestJobExecutionReattachKeepsAttemptID(t *testing.T) {
	for _, v := range loadExecutionAttemptVectors(t).Rereads {
		t.Run(v.ID, func(t *testing.T) {
			before, after := decodeExecutionAttempts(t, v.Before), decodeExecutionAttempts(t, v.After)
			old := map[string]*nexusv1.JobExecutionAttempt{}
			for _, r := range []*nexusv1.ListJobExecutionAttemptsResponse{before, after} {
				if err := checkExecutionAttempts(r); err != nil {
					t.Error(err)
				}
			}
			for _, a := range before.Attempts {
				old[a.AttemptId] = a
			}
			fresh := []string{}
			for _, a := range after.Attempts {
				b := old[a.AttemptId]
				if b == nil {
					fresh = append(fresh, a.AttemptId)
					continue
				}
				delete(old, a.AttemptId)
				if a.JobId != b.JobId || a.Attempt != b.Attempt || a.NodeId != b.NodeId || a.Role != b.Role || a.StartedAt != b.StartedAt {
					t.Errorf("%s is another execution now", a.AttemptId)
				}
				for i, p := range b.Phases {
					if i >= len(a.Phases) || a.Phases[i].PhaseId != p.PhaseId || a.Phases[i].Phase != p.Phase || a.Phases[i].StepId != p.StepId {
						t.Errorf("%s: phase %s changed", a.AttemptId, p.PhaseId)
					}
				}
			}
			if !slices.Equal(fresh, v.NewAttemptIDs) {
				t.Errorf("new attempts %v, want %v", fresh, v.NewAttemptIDs)
			}
			if after.JobId == before.JobId && len(old) != 0 {
				t.Errorf("records are gone: %v", old)
			}
		})
	}
}

func TestJobExecutionCancelledBeforeLaunch(t *testing.T) {
	a := executionAnswer(t, "cancelled-before-launch").Attempts[0]
	fetch, command := phaseOf(t, a, phaseFetch), phaseOf(t, a, phaseCommand)
	if a.TerminalState != nexusv1.JobExecutionState_JOB_EXECUTION_STATE_CANCELLED || fetch.GetDurationMs() == 0 {
		t.Errorf("not cancelled during the fetch: %v", a)
	}
	if fetch.StepId != command.StepId || fetch.PhaseId == command.PhaseId {
		t.Errorf("not two phases of one step: %v, %v", fetch, command)
	}
	if command.DurationMs == nil || *command.DurationMs != 0 || command.StartedAt != "" || command.EvidenceReason != "not_launched" {
		t.Errorf("command is %v", command)
	}
}

func TestJobExecutionInterruptedWithoutEndIsNeverZero(t *testing.T) {
	a := executionAnswer(t, "interrupted-missing-end").Attempts[0]
	p := phaseOf(t, a, phaseCommand)
	if a.FinishedAt != "" || a.Evidence != evidenceUnknown || p.FinishedAt != "" || p.DurationMs != nil || p.Evidence != evidenceUnknown || p.EvidenceReason == "" {
		t.Errorf("missing end is %v", a)
	}
	p = phaseOf(t, executionAnswer(t, "interrupted-approximate-end").Attempts[0], phaseCommand)
	if p.DurationMs == nil || p.Evidence != evidenceApprox || p.EvidenceReason == "" {
		t.Errorf("derived end is %v", p)
	}
}

func TestJobExecutionHeadIsNoWorker(t *testing.T) {
	r, member := executionAnswer(t, "head-and-member"), executionAnswer(t, "member").Attempts[0]
	head, worker := r.Attempts[0], r.Attempts[1]
	if head.Role != roleHead || worker.Role != roleWorker || head.MemberJobId != worker.JobId || worker.HeadJobId != head.JobId {
		t.Errorf("not head and member: %v", r)
	}
	if !proto.Equal(worker, member) {
		t.Errorf("the member's job has another record:\n got %v\nwant %v", member, worker)
	}
	requeued := executionAnswer(t, "requeued").Attempts[0]
	if requeued.RetryOf == "" || requeued.RetryOf == requeued.JobId || requeued.Attempt != 2 {
		t.Errorf("requeued is %v", requeued)
	}
}

// TestJobExecutionUnknownEnums checks that values from a newer version count as
// neither a worker, command runtime nor a measurement.
func TestJobExecutionUnknownEnums(t *testing.T) {
	var a nexusv1.JobExecutionAttempt
	body := `{"role":"JOB_EXECUTION_ROLE_FUTURE","phases":[{"phase":"JOB_EXECUTION_PHASE_KIND_FUTURE","evidence":"JOB_EXECUTION_EVIDENCE_FUTURE"}]}`
	if err := wire.Unmarshal([]byte(body), &a); err != nil {
		t.Fatal(err)
	}
	if a.Role != 0 || len(a.Phases) != 1 || a.Phases[0].Phase != 0 || a.Phases[0].Evidence != 0 {
		t.Errorf("read as %v", &a)
	}
}
