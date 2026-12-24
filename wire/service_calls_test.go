package wire_test

import (
	"encoding/json"
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"

	adjutantv1 "github.com/Work-Fort/Proto/gen/go/workfort/adjutant/v1"
	allotv1 "github.com/Work-Fort/Proto/gen/go/workfort/allot/v1"
	combinev1 "github.com/Work-Fort/Proto/gen/go/workfort/combine/v1"
	flowv1 "github.com/Work-Fort/Proto/gen/go/workfort/flow/v1"
	hivev1 "github.com/Work-Fort/Proto/gen/go/workfort/hive/v1"
	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	sharkfinv1 "github.com/Work-Fort/Proto/gen/go/workfort/sharkfin/v1"
	"github.com/Work-Fort/Proto/wire"
)

// TestServiceCallBodies decodes the hand-written JSON the services send each
// other today. Unknown keys fail, so a misspelled field cannot pass, and the
// wire form must read back as the same message.
func TestServiceCallBodies(t *testing.T) {
	for _, tc := range []struct {
		name, today string
		msg         proto.Message
		want        string
	}{
		{"hive agent, PascalCase", `{"ID":"agt_1","Name":"dev","TeamID":"t1","NexusVMID":"vm-1","AssignedRole":"","LeaseExpiresAt":"0001-01-01T00:00:00Z","Switch":{"enabled":true,"step":"on"},"roles":[{"AgentID":"agt_1","RoleID":"r1","Priority":2}]}`,
			&hivev1.AgentRecord{},
			`{"id":"agt_1","name":"dev","team_id":"t1","nexus_vm_id":"vm-1","lease_expires_at":"0001-01-01T00:00:00Z","switch":{"enabled":true,"step":"on"},"roles":[{"agent_id":"agt_1","role_id":"r1","priority":2}]}`},
		{"hive wake answer, held", `{"status":"held","hold_check":"active","hold_id":"hold_1"}`,
			&hivev1.WakeAgentResponse{}, `{"status":"held","hold_check":"active","hold_id":"hold_1"}`},
		{"hive wake answer, resized", `{"status":"waking","agent_id":"agt_1","nexus_vm_id":"vm-1","recreated":false,"resize":{"from":{"cores":2,"memory_gib":4},"to":{"cores":4,"memory_gib":8}}}`,
			&hivev1.WakeAgentResponse{},
			`{"status":"waking","agent_id":"agt_1","nexus_vm_id":"vm-1","recreated":false,"resize":{"from":{"cores":2,"memory_gib":4},"to":{"cores":4,"memory_gib":8}}}`},
		{"hive wake answer, resize refused", `{"status":"waking","agent_id":"agt_1","resize":{"from":{"cores":2,"memory_gib":4},"to":{"cores":4,"memory_gib":8},"resize_failed":"quota exceeded"}}`,
			&hivev1.WakeAgentResponse{},
			`{"status":"waking","agent_id":"agt_1","resize":{"from":{"cores":2,"memory_gib":4},"to":{"cores":4,"memory_gib":8},"resize_failed":"quota exceeded"}}`},
		{"hive wake spec put, root", `{"cores":2,"memory_gib":4,"allow_root":true,"allow_root_reason":"Runner image starts as root"}`,
			&hivev1.PutWakeSpecRequest{},
			`{"cores":2,"memory_gib":4,"allow_root":true,"allow_root_reason":"Runner image starts as root"}`},
		{"hive wake spec put, root off", `{"cores":2,"memory_gib":4,"allow_root":false}`,
			&hivev1.PutWakeSpecRequest{}, `{"cores":2,"memory_gib":4,"allow_root":false}`},
		{"hive wake spec, root", `{"agent_id":"agt_1","allow_root":true,"allow_root_reason":"Runner image starts as root"}`,
			&hivev1.WakeSpec{},
			`{"agent_id":"agt_1","allow_root":true,"allow_root_reason":"Runner image starts as root"}`},
		{"sharkfin send answer, numeric ids", `{"id":7,"seq":12}`,
			&sharkfinv1.SendMessageResponse{}, `{"id":"7","seq":"12"}`},
		{"sharkfin question", `{"question":"Ship?","options":[{"id":"a","label":"Yes","image":"att_1"}],"other":true}`,
			&sharkfinv1.AskQuestionRequest{},
			`{"question":"Ship?","options":[{"id":"a","label":"Yes","image":"att_1"}],"other":true}`},
		{"nexus vm create", `{"name":"w","env":{"A":"1"}}`,
			&nexusv1.CreateVmRequest{}, `{"name":"w","env":{"A":"1"}}`},
		{"nexus exec", `{"exit_code":0,"stdout":"ok"}`,
			&nexusv1.ExecVmResponse{}, ``},
		{"nexus remote devices", `{"devices":[{"id":"rdev_1","kind":"adb","serial":"s1","owner":"u-1","connected_at":"2026-12-24T04:00:00Z","lease":{"lease_id":"l1","device_id":"rdev_1","vm_id":"vm-1","leased_at":"2026-12-24T04:10:00Z","expires_at":"2026-12-24T05:10:00Z","endpoint":"10.0.0.1:5555","lent_by":"u-1","last_stream_close":{"reason":"busy","side":"client","closed_at":"2026-12-24T04:30:00Z"}},"busy":true},{"id":"rdev_2","kind":"adb"}]}`,
			&nexusv1.RemoteDeviceList{},
			`{"devices":[{"id":"rdev_1","kind":"adb","serial":"s1","owner":"u-1","connected_at":"2026-12-24T04:00:00Z","lease":{"lease_id":"l1","device_id":"rdev_1","vm_id":"vm-1","leased_at":"2026-12-24T04:10:00Z","expires_at":"2026-12-24T05:10:00Z","endpoint":"10.0.0.1:5555","lent_by":"u-1","last_stream_close":{"reason":"busy","side":"client","closed_at":"2026-12-24T04:30:00Z"}},"busy":true},{"id":"rdev_2","kind":"adb"}]}`},
		{"nexus remote device lease", `{"vm_id":"vm-1","ttl_sec":3600}`,
			&nexusv1.LeaseRemoteDeviceRequest{}, `{"vm_id":"vm-1","ttl_sec":3600}`},
		{"nexus remote device lease, job until a time", `{"job_id":"j1","expires_at":"2026-12-25T04:00:00Z"}`,
			&nexusv1.LeaseRemoteDeviceRequest{}, `{"job_id":"j1","expires_at":"2026-12-25T04:00:00Z"}`},
		{"nexus remote device extend", `{"lease_id":"l1","expires_at":"2026-12-25T04:00:00Z"}`,
			&nexusv1.ExtendRemoteDeviceLeaseRequest{}, `{"lease_id":"l1","expires_at":"2026-12-25T04:00:00Z"}`},
		{"combine issue create", `{"title":"T","body":"B"}`,
			&combinev1.CreateIssueRequest{}, `{"title":"T","body":"B"}`},
		{"flow runtime stop", `{}`, &flowv1.StopRuntimeAgentRequest{}, `{}`},
		{"allot select", `{"project":"flow","priority":"high","avoid_cold_start":false,"candidates":[{"id":"c1","tier":"subscription","allot":{"provider":"p","account":"a","group":"g"}}]}`,
			&allotv1.SelectAccountRequest{},
			`{"project":"flow","priority":"high","avoid_cold_start":false,"candidates":[{"id":"c1","tier":"subscription","allot":{"provider":"p","account":"a","group":"g"}}]}`},
		{"allot pools, camelCase", `{"at":1797809994014,"freshForSeconds":21600,"pools":[{"account":"a","fresh":false,"headroom":0,"provider":"p","updatedAt":1797809626000,"windows":[{"primary":true,"resetsAt":1797998400000,"remaining":0},{"primary":false,"resetsAt":null}]}]}`,
			&allotv1.ListPoolsResponse{}, ``},
		{"adjutant drain status", `{"state":"running","since":"2026-12-23T10:00:00.5Z","profile_revision":0,"ready":false,"error":"no credentials","healthy":false,"unhealthy_reason":"sign_in","unhealthy_since":"2026-12-23T10:00:01Z","unhealthy_detail":"waiting for the sign-in file","auth_refs":["claude"],"secret_refs":[],"background_tasks":[],"background_task_count":0}`,
			&adjutantv1.DrainStatus{},
			`{"state":"running","since":"2026-12-23T10:00:00.500Z","profile_revision":0,"ready":false,"error":"no credentials","healthy":false,"unhealthy_reason":"sign_in","unhealthy_since":"2026-12-23T10:00:01Z","unhealthy_detail":"waiting for the sign-in file","auth_refs":["claude"],"background_task_count":0}`},
		{"adjutant drain status, tasks", `{"state":"draining","profile_revision":7,"ready":true,"healthy":true,"auth_refs":[],"secret_refs":["key"],"background_tasks":[{"type":"bash","name":"go test"}],"background_task_count":21}`,
			&adjutantv1.DrainStatus{},
			`{"state":"draining","profile_revision":7,"ready":true,"healthy":true,"secret_refs":["key"],"background_tasks":[{"type":"bash","name":"go test"}],"background_task_count":21}`},
		{"sharkfin session create", `{"expires_at":"2026-12-24T10:00:00Z","identity":{"display_name":"Dev","groups":[],"id":"u-1","role":"user","type":"agent","username":"dev"},"token":"example"}`,
			&sharkfinv1.CreateSessionResponse{},
			`{"token":"example","expires_at":"2026-12-24T10:00:00Z","identity":{"id":"u-1","username":"dev","display_name":"Dev","type":"agent","role":"user"}}`},
		{"sharkfin session get", `{"auth_method":"session","expires_at":"2026-12-24T10:00:00Z","identity":{"display_name":"","groups":["group:leads"],"id":"u-1","role":"user","type":"user","username":"dev"}}`,
			&sharkfinv1.GetSessionResponse{},
			`{"auth_method":"session","identity":{"id":"u-1","username":"dev","type":"user","role":"user","groups":["group:leads"]},"expires_at":"2026-12-24T10:00:00Z"}`},
		{"nexus job submit", `{"id":"bench-1","owner":"agent:a1","priority":-5,"lane":"main","kind":"bench","notes":"n","labels":{"work_item":"wi_1"},"server":{"image_tag":"1.2.3","flags":{"--ctx":8192,"--mlock":true,"--x":null}},"steps":[{"tool":"bench","args":["--n","1"],"timeout_min":30,"stall_fail_min":5,"gpu_clocks":"auto","disk":{"volume":"models","expect_gib":1.5},"skip_when":"false","pass_when":"true"}],"guards":{"min_mem_available_gib":0,"step_timeout_min":60,"job_timeout_min":120},"notify":{"topic":"t","spans":false},"gpu_clocks":{"performance_level":"manual","sclk":[800,900]},"gpu_settle_s":0,"start_when":"true","start_after":["j0"],"quiet":false,"place":{"cluster":true,"machines":2},"device_classes":["gpu"],"capabilities":["kvm"],"tolerations":["gpu=true:NoSchedule",{"key":"a","operator":"Exists"}],"principal":"a1","remote_devices":[{"kind":"adb"}]}`,
			&nexusv1.SubmitJobRequest{}, ``},
		{"nexus build submit", `{"owner":"user:u1","build":{"profile":"go","repo":"flow","ref":"master","params":{"target":"test"},"timeout_min":20},"output_sink":{"type":"blob-store","target":"t1","output_names":["dist"]}}`,
			&nexusv1.SubmitJobRequest{},
			`{"owner":"user:u1","build":{"profile":"go","repo":"flow","ref":"master","params":{"target":"test"},"timeout_min":20},"output_sink":{"type":"blob-store","output_names":["dist"],"target":"t1"}}`},
		{"nexus job", `{"id":"j1","owner":"flow","priority":0,"position":0,"attempt":2,"retry_of":"j0","state":"done","server_key":"any","error":"","cancel_requested":true,"submitted_at":"2026-12-23T10:00:00.123456789Z","started_at":"2026-12-23T10:00:01Z","finished_at":"2026-12-23T10:05:00Z","spec":{"id":"j1","owner":"flow","priority":0,"lane":"build","kind":"build","server":"any","steps":null,"guards":{"min_mem_available_gib":0,"step_timeout_min":0,"job_timeout_min":0},"notify":{"topic":"","spans":true},"build":{"profile":"go","url":"https://git.example/flow.git","ref":"master","memory_gib":8,"timeout_min":20}},"run":{"restarted":false,"build":{"commit":"abc","collected":true,"artifacts":[{"name":"dist/a","bytes":12,"sha256":"00"}]}},"waiting_for":"host","waiting_since":"2026-12-23T10:00:00Z","start_wait":{"since":"2026-12-23T10:00:00Z"},"hold":"memory","dependencies":[{"id":"j0","state":"failed","latest":"j2"}],"dependency_wait":"waits for j0","warnings":["w"],"spans":[{"step":"s1","name":"tokens","data":{"n":1}},{"step":"s1","name":"none","data":null}],"progress":{"done":1},"pause_pending":{"mode":"graceful"},"lease_for":{"machine":"m","job":"j"},"sink_receipt":{"type":"blob-store","ref":"r","digest":"00"}}`,
			&nexusv1.Job{}, ``},
		{"allot ingest", `{"machine":"node-8","messages":[{"provider":"p","id":"r1","ts":1797809994014,"project":"flow","input":120,"output":30,"cw5m":1,"cw1h":2,"cr":3,"session":"s","model":"m","family":"f","account":"a"}],"readings":[{"provider":"p","ts":1797809994014,"source":"statusline","window":"weekly","percent":0,"resetsAt":1797998400000,"session":"","account":"a"}],"limits":[{"provider":"p","account":"a","ts":1797809994014,"session":"","model":"m","code":"429","retryAt":1797810000000,"resetsAt":1797998400000}]}`,
			&allotv1.IngestRequest{},
			`{"machine":"node-8","messages":[{"provider":"p","account":"a","id":"r1","ts":"1797809994014","project":"flow","session":"s","model":"m","family":"f","input":"120","output":"30","cw5m":"1","cw1h":"2","cr":"3"}],"readings":[{"provider":"p","account":"a","ts":"1797809994014","source":"statusline","window":"weekly","percent":0,"resets_at":"1797998400000"}],"limits":[{"provider":"p","account":"a","ts":"1797809994014","retry_at":"1797810000000","resets_at":"1797998400000","model":"m","code":"429"}]}`},
		{"allot ingest answer", `{"duplicates":2,"limits":0,"messages":1,"ok":true,"readings":1,"refused":3}`,
			&allotv1.IngestResponse{}, `{"ok":true,"messages":1,"readings":1,"duplicates":2,"refused":3}`},
		{"allot health", `{"ok":true}`, &allotv1.HubHealthResponse{}, `{"ok":true}`},
		{"allot budget", `{"account":"a","allow":true,"fresh":true,"priority":"normal","project":"flow","provider":"p","reason":"within budget; normal priority may start","resetsAt":null,"stale":false,"verdict":"ok"}`,
			&allotv1.CheckBudgetResponse{},
			`{"provider":"p","account":"a","project":"flow","priority":"normal","verdict":"ok","allow":true,"fresh":true,"reason":"within budget; normal priority may start"}`},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(tc.today), tc.msg); err != nil {
				t.Fatalf("decode today's JSON: %v", err)
			}
			got, err := wire.Marshal(tc.msg)
			if err != nil {
				t.Fatal(err)
			}
			if tc.want != "" && string(got) != tc.want {
				t.Errorf("Marshal:\n got %s\nwant %s", got, tc.want)
			}
			back := tc.msg.ProtoReflect().New().Interface()
			if err := wire.Unmarshal(got, back); err != nil {
				t.Fatal(err)
			}
			if !proto.Equal(tc.msg, back) {
				t.Errorf("round trip mismatch:\n got %v\nwant %v", back, tc.msg)
			}
		})
	}
}

// TestZeroStaysPresent checks values where 0 means something else than absent.
func TestZeroStaysPresent(t *testing.T) {
	var pools allotv1.ListPoolsResponse
	if err := wire.Unmarshal([]byte(`{"pools":[{"account":"spent","headroom":0},{"account":"unknown","headroom":null}]}`), &pools); err != nil {
		t.Fatal(err)
	}
	if p := pools.Pools[0]; p.Headroom == nil || p.GetHeadroom() != 0 {
		t.Errorf("headroom 0 must be present: %v", p)
	}
	if p := pools.Pools[1]; p.Headroom != nil {
		t.Errorf("headroom null must be absent: %v", p)
	}
}

// TestSelectAvoidColdStartKey checks that a plain ProtoJSON writer, without the
// wire helpers, also sends the only key Allot's hub reads.
func TestSelectAvoidColdStartKey(t *testing.T) {
	raw, err := protojson.Marshal(&allotv1.SelectAccountRequest{AvoidColdStart: proto.Bool(true)})
	if err != nil {
		t.Fatal(err)
	}
	var got map[string]any
	if err := json.Unmarshal(raw, &got); err != nil {
		t.Fatal(err)
	}
	if len(got) != 1 || got["avoid_cold_start"] != true {
		t.Errorf("got %s, want only avoid_cold_start: true", raw)
	}
}

// TestJobDefaultsStayPresent checks the job fields whose default is not 0 or
// false: Nexus would apply its default if the wire form left them out.
func TestJobDefaultsStayPresent(t *testing.T) {
	const body = `{"guards":{"min_mem_available_gib":0},"notify":{"spans":false},"gpu_settle_s":0,"quiet":false}`
	var job nexusv1.SubmitJobRequest
	if err := wire.Unmarshal([]byte(body), &job); err != nil {
		t.Fatal(err)
	}
	got, err := wire.Marshal(&job)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != body {
		t.Errorf("Marshal:\n got %s\nwant %s", got, body)
	}
}

// accountReport is Allot's GET /v1/status answer today: the state of each
// window is under a key named after the window.
const accountReport = `{
  "provider":"p","generatedAt":"2026-12-23T10:00:00Z",
  "account":{"id":"a","label":"A","plan":"max","primary":true},
  "windows":[{"id":"weekly","label":"Weekly","shortLabel":"7d","budgetName":"weekly","primary":true,"listed":true}],
  "weekly":{"known":true,"shown":true,"percent":0,"lastReading":40.5,"lastReadingAt":"2026-12-23T09:00:00Z","start":"2026-12-20T00:00:00Z","resetsAt":"","local":30,"elsewhere":null,"reserve":10,"reserveFollows":null,"reserveState":"ok","calibration":{"calibrated":true,"steps":4,"stepsFromElsewhere":1,"error":0.25}},
  "projects":[{"path":"flow","name":"Flow","renamed":false,"reserveUser":true,"merged":["old"],"state":"near","lastActive":"","allTime":{"input":1,"output":2,"cacheWrite5m":3,"cacheWrite1h":4,"cacheRead":5,"total":15},
    "byModel":{"m":{"input":1,"output":0,"cacheWrite5m":0,"cacheWrite1h":0,"cacheRead":0,"total":1}},
    "weeklyByModel":{"m":{"input":1,"output":0,"cacheWrite5m":0,"cacheWrite1h":0,"cacheRead":0,"total":1}},
    "weekly":{"percent":12.5,"budget":20,"budgetSource":"explicit","budgetFollows":null,"budgetKind":"own","reserve":null,"reserveRoom":0,"state":"near","tokens":{"input":1,"output":2,"cacheWrite5m":3,"cacheWrite1h":4,"cacheRead":5,"total":15}}}],
  "machines":[{"name":"node-8","lastPush":"2026-12-23T09:59:00Z"}],
  "pool":{"id":"p-a","provider":"p","account":"a","headroom":null,"windows":[]}
}`

// TestAccountReport reads Allot's report the way AccountReport documents it:
// the known keys as one message, and the value under each window ID on its own.
// No other key may be left over.
func TestAccountReport(t *testing.T) {
	var report allotv1.AccountReport
	if err := wire.Unmarshal([]byte(accountReport), &report); err != nil {
		t.Fatal(err)
	}
	var keys map[string]json.RawMessage
	if err := json.Unmarshal([]byte(accountReport), &keys); err != nil {
		t.Fatal(err)
	}
	var projects []map[string]json.RawMessage
	if err := json.Unmarshal(keys["projects"], &projects); err != nil {
		t.Fatal(err)
	}
	report.WindowReports = map[string]*allotv1.WindowReport{}
	report.Projects[0].WindowUsage = map[string]*allotv1.ProjectWindowUsage{}
	for _, w := range report.Windows {
		var state allotv1.WindowReport
		if err := protojson.Unmarshal(keys[w.Id], &state); err != nil {
			t.Fatalf("window %s: %v", w.Id, err)
		}
		report.WindowReports[w.Id] = &state
		var usage allotv1.ProjectWindowUsage
		if err := protojson.Unmarshal(projects[0][w.Id], &usage); err != nil {
			t.Fatalf("project window %s: %v", w.Id, err)
		}
		report.Projects[0].WindowUsage[w.Id] = &usage
		delete(keys, w.Id)
		delete(projects[0], w.Id)
		delete(projects[0], w.Id+"ByModel")
	}
	var err error
	if keys["projects"], err = json.Marshal(projects); err != nil {
		t.Fatal(err)
	}
	rest, err := json.Marshal(keys)
	if err != nil {
		t.Fatal(err)
	}
	if err := protojson.Unmarshal(rest, &allotv1.AccountReport{}); err != nil {
		t.Errorf("a key without a field: %v", err)
	}

	got, err := wire.Marshal(&report)
	if err != nil {
		t.Fatal(err)
	}
	var back allotv1.AccountReport
	if err := wire.Unmarshal(got, &back); err != nil {
		t.Fatal(err)
	}
	if !proto.Equal(&report, &back) {
		t.Errorf("round trip mismatch:\n got %v\nwant %v", &back, &report)
	}
	weekly := back.WindowReports["weekly"]
	if weekly.Percent == nil || weekly.Elsewhere != nil || weekly.GetLastReading() != 40.5 || weekly.Calibration.GetStepsFromElsewhere() != 1 {
		t.Errorf("window report: %v", weekly)
	}
	project := back.Projects[0]
	if usage := project.WindowUsage["weekly"]; usage.ReserveRoom == nil || usage.Reserve != nil || usage.Tokens.GetCacheWrite1H() != 4 {
		t.Errorf("project window usage: %v", usage)
	}
	if project.AllTime.GetCacheWrite5M() != 3 || project.ByModel["m"].GetInput() != 1 {
		t.Errorf("project tokens: %v", project)
	}
}
