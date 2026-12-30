package wire_test

import (
	"cmp"
	"encoding/json"
	"os"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protoreflect"

	replicatorv1 "github.com/Work-Fort/Proto/gen/go/workfort/replicator/v1"
	"github.com/Work-Fort/Proto/wire"
)

type queueToken struct {
	Caller    string `json:"caller"`
	PrinterID string `json:"printer_id"`
}

type queueStep struct {
	Type      string `json:"type"`
	JobStatus string `json:"job_status"`
	Status    int    `json:"status"`
	Code      string `json:"code"`

	Ready          bool    `json:"ready"`
	State          string  `json:"state"`
	FileName       string  `json:"file_name"`
	AttemptID      string  `json:"attempt_id"`
	PrinterJobUUID string  `json:"printer_job_uuid"`
	CallerKind     string  `json:"caller_kind"`
	MayReconcile   bool    `json:"may_reconcile"`
	Outcome        string  `json:"outcome"`
	ObservedUUID   *string `json:"observed_printer_job_uuid"`
}

type queueJobRow struct {
	JobID     string    `json:"job_id"`
	PrinterID string    `json:"printer_id"`
	Position  int32     `json:"position"`
	UpdatedAt time.Time `json:"updated_at"`
}

type queueVectors struct {
	Jobs        []artifactBody `json:"jobs"`
	InvalidJobs []artifactBody `json:"invalid_jobs"`
	Statuses    []struct {
		Status  int32 `json:"status"`
		MayRun  bool  `json:"may_run"`
		Fences  bool  `json:"fences"`
		InQueue bool  `json:"in_queue"`
	} `json:"statuses"`
	Lists     []artifactBody `json:"lists"`
	PageSizes []struct {
		PageSize int32 `json:"page_size"`
		Limit    *int  `json:"limit"`
	} `json:"page_sizes"`
	PageTokens []struct {
		ID       string      `json:"id"`
		IssuedTo *queueToken `json:"issued_to"`
		SentBy   queueToken  `json:"sent_by"`
		Status   int         `json:"status"`
	} `json:"page_tokens"`
	Access struct {
		Callers map[string]struct {
			Kind   string              `json:"kind"`
			Grants map[string][]string `json:"grants"`
		} `json:"callers"`
		Printers []string `json:"printers"`
		Calls    []struct {
			Caller    string `json:"caller"`
			Call      string `json:"call"`
			PrinterID string `json:"printer_id"`
			Status    int    `json:"status"`
		} `json:"calls"`
		Jobs  []queueJobRow `json:"jobs"`
		Lists []struct {
			Caller    string     `json:"caller"`
			PrinterID string     `json:"printer_id"`
			PageSize  int32      `json:"page_size"`
			Pages     [][]string `json:"pages"`
		} `json:"lists"`
	} `json:"access"`
	Enqueues []struct {
		ID            string `json:"id"`
		PathPrinterID string `json:"path_printer_id"`
		// Artifacts that exist and that the caller may read.
		Artifacts map[string]struct {
			Kind      string `json:"kind"`
			PrinterID string `json:"printer_id"`
		} `json:"artifacts"`
		Body   json.RawMessage `json:"body"`
		Status int             `json:"status"`
	} `json:"enqueues"`
	Reorders []struct {
		ID           string          `json:"id"`
		QueueVersion int64           `json:"queue_version"`
		Waiting      []string        `json:"waiting"`
		Fenced       bool            `json:"fenced"`
		Body         json.RawMessage `json:"body"`
		Status       int             `json:"status"`
		Code         string          `json:"code"`
	} `json:"reorders"`
	Challenges        []artifactBody `json:"challenges"`
	InvalidChallenges []artifactBody `json:"invalid_challenges"`
	Confirmations     struct {
		Base  json.RawMessage `json:"base"`
		Cases []struct {
			ID     string         `json:"id"`
			Set    map[string]any `json:"set"`
			Remove []string       `json:"remove"`
			Status int            `json:"status"`
			Code   string         `json:"code"`
		} `json:"cases"`
	} `json:"confirmations"`
	Dispatches []struct {
		ID         string      `json:"id"`
		AttemptID  string      `json:"attempt_id"`
		FileName   string      `json:"file_name"`
		StartsSent int         `json:"starts_sent"`
		Steps      []queueStep `json:"steps"`
	} `json:"dispatches"`
	ReconcileRequests []struct {
		ID        string          `json:"id"`
		PathJobID string          `json:"path_job_id"`
		PrinterID string          `json:"printer_id"`
		Body      json.RawMessage `json:"body"`
		Status    int             `json:"status"`
	} `json:"reconcile_requests"`
	Controls []struct {
		Call         string `json:"call"`
		JobStatus    string `json:"job_status"`
		Status       int    `json:"status"`
		Code         string `json:"code"`
		PrinterWrite bool   `json:"printer_write"`
	} `json:"controls"`
	PathIDs []struct {
		Message string          `json:"message"`
		Field   string          `json:"field"`
		PathID  string          `json:"path_id"`
		Body    json.RawMessage `json:"body"`
		Status  int             `json:"status"`
	} `json:"path_ids"`
	EmergencyStops []struct {
		ID             string `json:"id"`
		Link           string `json:"link"`
		JobStatus      string `json:"job_status"`
		Status         int    `json:"status"`
		Sent           bool   `json:"sent"`
		JobStatusAfter string `json:"job_status_after"`
	} `json:"emergency_stops"`
	Enums  map[string]map[string]int32 `json:"enums"`
	Fields map[string][]string         `json:"fields"`
}

func loadQueueVectors(t *testing.T) queueVectors {
	t.Helper()
	raw, err := os.ReadFile("../contract-tests/replicator_queue_v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var v queueVectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatal(err)
	}
	for name, n := range map[string]int{
		"jobs": len(v.Jobs), "invalid_jobs": len(v.InvalidJobs), "statuses": len(v.Statuses), "lists": len(v.Lists),
		"page_sizes": len(v.PageSizes), "page_tokens": len(v.PageTokens), "access.calls": len(v.Access.Calls),
		"access.lists": len(v.Access.Lists), "enqueues": len(v.Enqueues), "reorders": len(v.Reorders),
		"challenges": len(v.Challenges), "invalid_challenges": len(v.InvalidChallenges),
		"confirmations.cases": len(v.Confirmations.Cases), "dispatches": len(v.Dispatches),
		"reconcile_requests": len(v.ReconcileRequests), "controls": len(v.Controls), "path_ids": len(v.PathIDs),
		"emergency_stops": len(v.EmergencyStops), "enums": len(v.Enums), "fields": len(v.Fields),
	} {
		if n == 0 {
			t.Fatalf("no vectors in %s", name)
		}
	}
	return v
}

var (
	queueJobID    = regexp.MustCompile(`^pjob_.+$`)
	queueOpenCode = regexp.MustCompile(`^[a-z][a-z0-9_]{0,63}$`)
	// queueBedTypes are the names that the driver in the vectors knows.
	queueBedTypes = []string{"Textured PEI Plate", "High Temp Plate"}
)

func jobStatusOf(name string) replicatorv1.JobStatus {
	return replicatorv1.JobStatus(replicatorv1.JobStatus_value[name])
}

// The three properties of a status. An unknown one counts as DISPATCH_UNKNOWN.
func jobStatusProperties(s replicatorv1.JobStatus) (mayRun, fences, inQueue bool) {
	switch s {
	case replicatorv1.JobStatus_JOB_STATUS_QUEUED, replicatorv1.JobStatus_JOB_STATUS_AWAITING_CONFIRMATION:
		return false, false, true
	case replicatorv1.JobStatus_JOB_STATUS_DISPATCHING, replicatorv1.JobStatus_JOB_STATUS_PRINTING, replicatorv1.JobStatus_JOB_STATUS_PAUSED:
		return true, false, true
	case replicatorv1.JobStatus_JOB_STATUS_COMPLETED, replicatorv1.JobStatus_JOB_STATUS_FAILED, replicatorv1.JobStatus_JOB_STATUS_CANCELLED:
		return false, false, false
	}
	return true, true, true
}

func printOptionsProblem(o *replicatorv1.PrintOptions) string {
	if o == nil {
		return "no options"
	}
	if !slices.Contains(queueBedTypes, o.GetBedType()) {
		return "bed_type"
	}
	tools := map[int32]bool{}
	for _, s := range o.GetSlotMap() {
		if s.GetTool() < 0 || s.GetUnitId() < 0 || s.GetSlotId() < 0 || tools[s.GetTool()] {
			return "slot_map"
		}
		tools[s.GetTool()] = true
	}
	return ""
}

// printJobProblem names the rule of queue.proto that a job breaks, or is empty.
func printJobProblem(j *replicatorv1.PrintJob) string {
	mayRun, _, inQueue := jobStatusProperties(j.GetStatus())
	unknown := j.GetStatus() == replicatorv1.JobStatus_JOB_STATUS_DISPATCH_UNKNOWN
	switch {
	case !queueJobID.MatchString(j.GetJobId()):
		return "job_id"
	case j.GetPrinterId() == "":
		return "no printer_id"
	case j.GetQueueVersion() < 1:
		return "queue_version"
	case j.GetStatus() == replicatorv1.JobStatus_JOB_STATUS_UNSPECIFIED:
		return "no status"
	case j.GetPosition() < 0, inQueue != (j.GetPosition() > 0), mayRun && j.GetPosition() != 1:
		return "position"
	case j.SourceArtifactId != nil && j.GetSourceArtifactId() == "":
		return "empty source_artifact_id"
	case j.GetPrintableArtifactId() == "":
		return "no printable_artifact_id"
	case !artifactDigest.MatchString(j.GetPrintableSha256()):
		return "printable_sha256"
	case !artifactDigest.MatchString(j.GetOptionsHash()):
		return "options_hash"
	case j.GetCreatedAt() == nil, j.GetUpdatedAt() == nil:
		return "no time"
	case unknown && !queueOpenCode.MatchString(j.GetDispatchFenceReason()), !unknown && j.GetDispatchFenceReason() != "":
		return "dispatch_fence_reason"
	}
	return printOptionsProblem(j.GetOptions())
}

func challengeProblem(c *replicatorv1.ConfirmationChallenge) string {
	switch {
	case c.GetConfirmationToken() == "", c.GetPrinterId() == "", c.GetJobId() == "":
		return "no token, printer or job"
	case c.GetQueueVersion() < 1, c.GetConnectionGeneration() < 1:
		return "no version or generation"
	case !artifactDigest.MatchString(c.GetPrintableSha256()), !artifactDigest.MatchString(c.GetOptionsHash()):
		return "digest"
	case c.GetBoundHumanIssuer() == "", c.GetBoundHumanSubject() == "":
		return "no person"
	case c.GetExpiresAt() == nil:
		return "no expires_at"
	}
	return ""
}

func TestReplicatorQueueMessages(t *testing.T) {
	v := loadQueueVectors(t)
	for _, c := range v.Jobs {
		t.Run(c.ID, func(t *testing.T) {
			res := decodeStrict(t, "workfort.replicator.v1.PrintJobResponse", c.Body).(*replicatorv1.PrintJobResponse)
			checkPrinterBinary(t, res, &replicatorv1.PrintJobResponse{}, c.BinaryHex)
			if p := printJobProblem(res.GetJob()); p != "" {
				t.Error(p)
			}
		})
	}
	for _, c := range v.InvalidJobs {
		t.Run("never "+c.ID, func(t *testing.T) {
			j := &replicatorv1.PrintJob{}
			if err := protojson.Unmarshal(c.Body, j); err != nil {
				t.Fatal(err)
			}
			if printJobProblem(j) == "" {
				t.Error("accepted")
			}
		})
	}
	for _, c := range v.Lists {
		res := decodeStrict(t, "workfort.replicator.v1.ListJobsResponse", c.Body)
		checkPrinterBinary(t, res, &replicatorv1.ListJobsResponse{}, c.BinaryHex)
	}
	for _, c := range v.Challenges {
		res := decodeStrict(t, "workfort.replicator.v1.ConfirmationChallengeResponse", c.Body).(*replicatorv1.ConfirmationChallengeResponse)
		checkPrinterBinary(t, res, &replicatorv1.ConfirmationChallengeResponse{}, c.BinaryHex)
		if p := challengeProblem(res.GetChallenge()); p != "" {
			t.Errorf("%s: %s", c.ID, p)
		}
	}
	for _, c := range v.InvalidChallenges {
		m := &replicatorv1.ConfirmationChallenge{}
		if err := protojson.Unmarshal(c.Body, m); err != nil {
			t.Fatal(err)
		}
		if challengeProblem(m) == "" {
			t.Errorf("accepted: %s", c.ID)
		}
	}
	for _, c := range v.Statuses {
		j := &replicatorv1.PrintJob{}
		raw, _ := json.Marshal(map[string]int32{"status": c.Status})
		if err := wire.Unmarshal(raw, j); err != nil {
			t.Fatal(err)
		}
		mayRun, fences, inQueue := jobStatusProperties(j.GetStatus())
		if mayRun != c.MayRun || fences != c.Fences || inQueue != c.InQueue {
			t.Errorf("status %d: %v, %v, %v", c.Status, mayRun, fences, inQueue)
		}
	}
}

func TestReplicatorQueueAccess(t *testing.T) {
	v := loadQueueVectors(t)
	may := func(caller, permission, printer string) bool {
		c, ok := v.Access.Callers[caller]
		if !ok {
			t.Fatalf("unknown caller %q", caller)
		}
		return slices.Contains(v.Access.Printers, printer) && slices.Contains(c.Grants[printer], permission)
	}
	permission := map[string]string{
		"list": "read", "get": "read", "enqueue": "enqueue", "reorder": "reorder", "pause": "control", "resume": "control",
		"cancel": "control", "confirmation-challenge": "confirm", "confirm-start": "confirm",
		"reconcile-dispatch": "reconcile", "emergency-stop": "emergency_stop",
	}
	humanOnly := []string{"confirmation-challenge", "confirm-start", "reconcile-dispatch"}
	for _, c := range v.Access.Calls {
		need, ok := permission[c.Call]
		if !ok {
			t.Fatalf("unknown call %q", c.Call)
		}
		want := 200
		switch {
		case c.Call == "emergency-stop" && may(c.Caller, need, c.PrinterID):
			want = 204
		case !may(c.Caller, "read", c.PrinterID):
			want = 404
		case !may(c.Caller, need, c.PrinterID),
			slices.Contains(humanOnly, c.Call) && v.Access.Callers[c.Caller].Kind != "interactive_human":
			want = 403
		case c.Call == "enqueue":
			want = 201
		}
		if c.Status != want {
			t.Errorf("%s, %s on %s: %d, want %d", c.Caller, c.Call, c.PrinterID, c.Status, want)
		}
	}
	jobs := slices.Clone(v.Access.Jobs)
	slices.SortFunc(jobs, func(a, b queueJobRow) int {
		switch {
		case a.Position > 0 && b.Position > 0:
			return cmp.Compare(a.Position, b.Position)
		case a.Position > 0:
			return -1
		case b.Position > 0:
			return 1
		}
		return cmp.Or(b.UpdatedAt.Compare(a.UpdatedAt), strings.Compare(a.JobID, b.JobID))
	})
	for _, c := range v.Access.Lists {
		var ids []string
		for _, j := range jobs {
			if j.PrinterID == c.PrinterID && may(c.Caller, "read", j.PrinterID) {
				ids = append(ids, j.JobID)
			}
		}
		limit, _ := printerPageLimit(c.PageSize)
		if pages := slices.Collect(slices.Chunk(ids, limit)); !reflect.DeepEqual(pages, c.Pages) {
			t.Errorf("%s: pages %v, want %v", c.Caller, pages, c.Pages)
		}
	}
	for _, c := range v.PageSizes {
		limit, ok := printerPageLimit(c.PageSize)
		if ok != (c.Limit != nil) || ok && limit != *c.Limit {
			t.Errorf("page_size %d: %d, %v", c.PageSize, limit, ok)
		}
	}
	for _, c := range v.PageTokens {
		want := 400
		if c.IssuedTo != nil && *c.IssuedTo == c.SentBy {
			want = 200
		}
		if c.Status != want {
			t.Errorf("%s: %d, want %d", c.ID, c.Status, want)
		}
	}
}

// strictBody reads a body as Replicator does: an unknown field is an error. It
// also checks the ID that may be repeated from the path.
func strictBody(raw json.RawMessage, m proto.Message, idField, pathID string) bool {
	if protojson.Unmarshal(raw, m) != nil {
		return false
	}
	r := m.ProtoReflect()
	id := r.Get(r.Descriptor().Fields().ByName(protoreflect.Name(idField))).String()
	return id == "" || id == pathID
}

func TestReplicatorQueueRequests(t *testing.T) {
	v := loadQueueVectors(t)
	for _, c := range v.Enqueues {
		req, got := &replicatorv1.EnqueueJobRequest{}, 201
		if !strictBody(c.Body, req, "printer_id", c.PathPrinterID) || req.GetPrintableArtifactId() == "" ||
			req.SourceArtifactId != nil && req.GetSourceArtifactId() == "" || printOptionsProblem(req.GetOptions()) != "" {
			got = 400
		} else {
			file, ok := c.Artifacts[req.GetPrintableArtifactId()]
			_, sourceOK := c.Artifacts[req.GetSourceArtifactId()]
			switch {
			case !ok, req.SourceArtifactId != nil && !sourceOK:
				got = 404
			case file.Kind != "ARTIFACT_KIND_GCODE", file.PrinterID != "" && file.PrinterID != c.PathPrinterID:
				got = 400
			}
		}
		if got != c.Status {
			t.Errorf("enqueue, %s: %d, want %d", c.ID, got, c.Status)
		}
	}
	for _, c := range v.Reorders {
		req, got, code := &replicatorv1.ReorderQueueRequest{}, 200, ""
		valid := strictBody(c.Body, req, "printer_id", v.Access.Printers[0]) && req.GetExpectedQueueVersion() > 0
		switch {
		case !valid:
			got = 400
		case c.Fenced:
			got, code = 409, "dispatch_unknown"
		case req.GetExpectedQueueVersion() != c.QueueVersion:
			got, code = 409, "queue_changed"
		case !slices.Equal(slices.Sorted(slices.Values(req.GetJobIds())), slices.Sorted(slices.Values(c.Waiting))):
			got = 400
		}
		if got != c.Status || code != c.Code {
			t.Errorf("reorder, %s: %d %q, want %d %q", c.ID, got, code, c.Status, c.Code)
		}
	}
	for _, c := range v.ReconcileRequests {
		req, got := &replicatorv1.ReconcileDispatchUnknownRequest{}, 200
		if !strictBody(c.Body, req, "job_id", c.PathJobID) || req.GetPrinterId() != c.PrinterID || !knownOutcome(req.GetOutcome()) ||
			len(req.GetNote()) > 2000 || req.ObservedPrinterJobUuid != nil && req.GetObservedPrinterJobUuid() == "" {
			got = 400
		}
		if got != c.Status {
			t.Errorf("reconcile, %s: %d, want %d", c.ID, got, c.Status)
		}
	}
	for _, c := range v.PathIDs {
		m := map[string]proto.Message{
			"CreateConfirmationChallengeRequest": &replicatorv1.CreateConfirmationChallengeRequest{},
			"JobControlRequest":                  &replicatorv1.JobControlRequest{},
			"EmergencyStopRequest":               &replicatorv1.EmergencyStopRequest{},
		}[c.Message]
		if m == nil {
			t.Fatalf("unknown message %q", c.Message)
		}
		if got := strictBody(c.Body, m, c.Field, c.PathID); got != (c.Status != 400) {
			t.Errorf("%s %s: %v, want %d", c.Message, c.Body, got, c.Status)
		}
	}
}

func knownOutcome(o replicatorv1.DispatchReconciliationOutcome) bool {
	return o == replicatorv1.DispatchReconciliationOutcome_DISPATCH_RECONCILIATION_OUTCOME_RUNNING_ON_PRINTER ||
		o == replicatorv1.DispatchReconciliationOutcome_DISPATCH_RECONCILIATION_OUTCOME_NOT_RUNNING_CLEAR_FENCE
}

// confirmationState is what Replicator knows when a confirmation arrives.
type confirmationState struct {
	Now       time.Time `json:"now"`
	PathJobID string    `json:"path_job_id"`
	Caller    struct {
		Kind       string `json:"kind"`
		Issuer     string `json:"issuer"`
		Subject    string `json:"subject"`
		MayRead    bool   `json:"may_read"`
		MayConfirm bool   `json:"may_confirm"`
	} `json:"caller"`
	Challenge struct {
		Token        string    `json:"confirmation_token"`
		PrinterID    string    `json:"printer_id"`
		JobID        string    `json:"job_id"`
		QueueVersion int64     `json:"queue_version"`
		Generation   uint64    `json:"connection_generation"`
		SHA256       string    `json:"printable_sha256"`
		OptionsHash  string    `json:"options_hash"`
		Issuer       string    `json:"bound_human_issuer"`
		Subject      string    `json:"bound_human_subject"`
		ExpiresAt    time.Time `json:"expires_at"`
		State        string    `json:"state"`
	} `json:"challenge"`
	Current struct {
		PrinterID    string `json:"printer_id"`
		JobID        string `json:"job_id"`
		JobStatus    string `json:"job_status"`
		Position     int    `json:"position"`
		QueueVersion int64  `json:"queue_version"`
		Generation   uint64 `json:"connection_generation"`
		SHA256       string `json:"printable_sha256"`
		OptionsHash  string `json:"options_hash"`
		Fenced       bool   `json:"fenced"`
		Printer      struct {
			Link               string  `json:"link"`
			Freshness          string  `json:"freshness"`
			ObservedGeneration uint64  `json:"observed_generation"`
			State              string  `json:"state"`
			ExceptionCodes     []int32 `json:"exception_codes"`
		} `json:"printer"`
	} `json:"current"`
	Body json.RawMessage `json:"body"`
}

// confirmStart decides a confirmation in the order of queue.proto.
func confirmStart(s confirmationState) (int, string) {
	switch {
	case !s.Caller.MayRead:
		return 404, ""
	case !s.Caller.MayConfirm, s.Caller.Kind != "interactive_human":
		return 403, ""
	}
	req := &replicatorv1.ConfirmStartRequest{}
	if !strictBody(s.Body, req, "job_id", s.PathJobID) || req.GetConfirmationToken() == "" || !req.GetBedClearConfirmed() ||
		req.GetExpectedQueueVersion() < 1 || req.GetExpectedConnectionGeneration() < 1 ||
		req.GetExpectedPrintableSha256() == "" || req.GetExpectedOptionsHash() == "" {
		return 400, ""
	}
	ch, now, printer := s.Challenge, s.Current, s.Current.Printer
	switch {
	case now.Fenced:
		return 409, "dispatch_unknown"
	case now.JobStatus != "JOB_STATUS_AWAITING_CONFIRMATION", now.Position != 1:
		return 409, "job_state"
	case req.GetConfirmationToken() != ch.Token, ch.State != "valid", !s.Now.Before(ch.ExpiresAt),
		ch.Issuer != s.Caller.Issuer, ch.Subject != s.Caller.Subject,
		ch.JobID != s.PathJobID, ch.JobID != now.JobID, ch.PrinterID != now.PrinterID,
		ch.QueueVersion != now.QueueVersion, ch.Generation != now.Generation,
		ch.SHA256 != now.SHA256, ch.OptionsHash != now.OptionsHash:
		return 409, "confirmation_invalid"
	case req.GetExpectedQueueVersion() != ch.QueueVersion, req.GetExpectedConnectionGeneration() != ch.Generation,
		req.GetExpectedPrintableSha256() != ch.SHA256, req.GetExpectedOptionsHash() != ch.OptionsHash:
		return 409, "confirmation_stale"
	case printer.Link != "LINK_PHASE_UP", printer.Freshness != "OBSERVATION_FRESHNESS_FRESH",
		printer.ObservedGeneration != ch.Generation, len(printer.ExceptionCodes) > 0,
		!slices.Contains([]string{"PRINTER_STATE_IDLE", "PRINTER_STATE_COMPLETED", "PRINTER_STATE_STOPPED"}, printer.State):
		return 409, "printer_not_ready"
	}
	return 200, ""
}

func TestReplicatorConfirmStart(t *testing.T) {
	v := loadQueueVectors(t)
	// edit returns the object that has the last name of a dotted path.
	edit := func(root map[string]any, path string) (map[string]any, string) {
		names := strings.Split(path, ".")
		for _, name := range names[:len(names)-1] {
			root = root[name].(map[string]any)
		}
		return root, names[len(names)-1]
	}
	for _, c := range v.Confirmations.Cases {
		t.Run(c.ID, func(t *testing.T) {
			var root map[string]any
			if err := json.Unmarshal(v.Confirmations.Base, &root); err != nil {
				t.Fatal(err)
			}
			for path, value := range c.Set {
				m, name := edit(root, path)
				if _, ok := m[name]; !ok && !strings.HasPrefix(path, "body.") {
					t.Fatalf("no %s to set", path)
				}
				m[name] = value
			}
			for _, path := range c.Remove {
				m, name := edit(root, path)
				delete(m, name)
			}
			raw, err := json.Marshal(root)
			if err != nil {
				t.Fatal(err)
			}
			var s confirmationState
			if err := json.Unmarshal(raw, &s); err != nil {
				t.Fatal(err)
			}
			if status, code := confirmStart(s); status != c.Status || code != c.Code {
				t.Errorf("%d %q, want %d %q", status, code, c.Status, c.Code)
			}
		})
	}
}

// dispatchState follows one confirmed start.
type dispatchState struct {
	status     string
	attemptID  string
	startsSent int
	// The last observation, nil while the link is down or nothing was observed.
	observed *queueStep
}

func (d *dispatchState) apply(e queueStep) (int, string) {
	const unknown = "JOB_STATUS_DISPATCH_UNKNOWN"
	dispatching := d.status == "JOB_STATUS_DISPATCHING"
	switch e.Type {
	case "confirm":
		switch d.status {
		case unknown:
			return 409, "dispatch_unknown"
		case "JOB_STATUS_AWAITING_CONFIRMATION":
			d.status = "JOB_STATUS_DISPATCHING"
			return 200, ""
		}
		return 409, "job_state"
	case "last_check":
		if dispatching && !e.Ready {
			d.status = "JOB_STATUS_QUEUED"
		}
	case "start_sent":
		d.startsSent++
	case "accepted":
		d.status = "JOB_STATUS_PRINTING"
	case "refused":
		d.status = "JOB_STATUS_FAILED"
	case "reply_lost", "link_lost", "restart", "emergency_stop":
		if e.Type != "emergency_stop" {
			d.observed = nil
		}
		if dispatching {
			d.status = unknown
		}
	case "reconnected":
	case "observe":
		d.observed = &e
		// Only the identifier of this attempt says anything about it. The file
		// name, the state and the ID of some printer job don't.
		if d.status == unknown && e.AttemptID != d.attemptID {
			break
		}
		if next, ok := map[string]string{
			"PRINTER_STATE_PRINTING": "JOB_STATUS_PRINTING", "PRINTER_STATE_PAUSED": "JOB_STATUS_PAUSED",
			"PRINTER_STATE_COMPLETED": "JOB_STATUS_COMPLETED", "PRINTER_STATE_ERROR": "JOB_STATUS_FAILED",
		}[e.State]; ok && e.AttemptID == d.attemptID {
			d.status = next
		}
	case "reconcile":
		return d.reconcile(e)
	default:
		return -1, "unknown step " + e.Type
	}
	return 0, ""
}

func (d *dispatchState) reconcile(e queueStep) (int, string) {
	outcome := replicatorv1.DispatchReconciliationOutcome(replicatorv1.DispatchReconciliationOutcome_value[e.Outcome])
	switch {
	case !e.MayReconcile, e.CallerKind != "interactive_human":
		return 403, ""
	case !knownOutcome(outcome):
		return 400, ""
	case d.status != "JOB_STATUS_DISPATCH_UNKNOWN":
		return 409, "job_state"
	case outcome == replicatorv1.DispatchReconciliationOutcome_DISPATCH_RECONCILIATION_OUTCOME_NOT_RUNNING_CLEAR_FENCE:
		d.status = "JOB_STATUS_FAILED"
		return 200, ""
	case d.observed == nil:
		return 409, "printer_not_ready"
	}
	next, ok := map[string]string{
		"PRINTER_STATE_PRINTING": "JOB_STATUS_PRINTING", "PRINTER_STATE_PAUSED": "JOB_STATUS_PAUSED",
	}[d.observed.State]
	if !ok {
		return 409, "printer_not_ready"
	}
	said := ""
	if e.ObservedUUID != nil {
		said = *e.ObservedUUID
	}
	if said != d.observed.PrinterJobUUID {
		return 409, "attempt_mismatch"
	}
	d.status = next
	return 200, ""
}

func TestReplicatorDispatch(t *testing.T) {
	for _, c := range loadQueueVectors(t).Dispatches {
		t.Run(c.ID, func(t *testing.T) {
			d := dispatchState{status: "JOB_STATUS_AWAITING_CONFIRMATION", attemptID: c.AttemptID}
			for i, e := range c.Steps {
				status, code := d.apply(e)
				if d.status != e.JobStatus || status != e.Status || code != e.Code {
					t.Fatalf("step %d, %s: %s %d %q, want %s %d %q", i, e.Type, d.status, status, code, e.JobStatus, e.Status, e.Code)
				}
			}
			if d.startsSent != c.StartsSent || d.startsSent > 1 {
				t.Errorf("start sent %d times, want %d", d.startsSent, c.StartsSent)
			}
		})
	}
}

func TestReplicatorJobControls(t *testing.T) {
	v := loadQueueVectors(t)
	allowed := map[string][]string{
		"pause":  {"JOB_STATUS_PRINTING"},
		"resume": {"JOB_STATUS_PAUSED"},
		"cancel": {"JOB_STATUS_QUEUED", "JOB_STATUS_AWAITING_CONFIRMATION", "JOB_STATUS_PRINTING", "JOB_STATUS_PAUSED"},
	}
	for _, c := range v.Controls {
		status, code := 409, "job_state"
		mayRun, fences, _ := jobStatusProperties(jobStatusOf(c.JobStatus))
		if slices.Contains(allowed[c.Call], c.JobStatus) {
			status, code = 200, ""
		} else if fences {
			code = "dispatch_unknown"
		}
		if status != c.Status || code != c.Code || c.PrinterWrite != (status == 200 && mayRun) {
			t.Errorf("%s from %s: %d %q", c.Call, c.JobStatus, status, code)
		}
	}
	for _, c := range v.EmergencyStops {
		status, after := 503, c.JobStatus
		if c.Link == "LINK_PHASE_UP" {
			status = 204
			switch c.JobStatus {
			case "JOB_STATUS_DISPATCHING":
				after = "JOB_STATUS_DISPATCH_UNKNOWN"
			case "JOB_STATUS_AWAITING_CONFIRMATION":
				after = "JOB_STATUS_QUEUED"
			}
		}
		if status != c.Status || c.Sent != (status == 204) || after != c.JobStatusAfter {
			t.Errorf("emergency stop, %s: %d, %s", c.ID, status, after)
		}
	}
}

// The file has only the enums and fields in the vectors: no request gets a field
// for who the caller is, and no way around the confirmation gets in unnoticed.
func TestReplicatorQueueFields(t *testing.T) {
	v := loadQueueVectors(t)
	file := replicatorv1.File_workfort_replicator_v1_queue_proto
	fields, enums := map[string][]string{}, map[string]map[string]int32{}
	for i := range file.Messages().Len() {
		m := file.Messages().Get(i)
		var names []string
		for j := range m.Fields().Len() {
			names = append(names, string(m.Fields().Get(j).Name()))
		}
		fields[string(m.Name())] = names
	}
	for i := range file.Enums().Len() {
		e := file.Enums().Get(i)
		values := map[string]int32{}
		for j := range e.Values().Len() {
			values[string(e.Values().Get(j).Name())] = int32(e.Values().Get(j).Number())
		}
		enums[string(e.Name())] = values
	}
	if file.Services().Len() != 0 || !reflect.DeepEqual(fields, v.Fields) || !reflect.DeepEqual(enums, v.Enums) {
		t.Errorf("%d services, fields %v, enums %v", file.Services().Len(), fields, enums)
	}
}
