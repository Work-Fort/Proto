package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// nexusVmDaemonSamples are bodies of the Nexus VM daemon's endpoints.
func nexusVmDaemonSamples() map[string]proto.Message {
	return map[string]proto.Message{
		"nexus/v1/replace_vm_env_request.json":   &nexusv1.ReplaceVmEnvRequest{Env: &structpb.Struct{}},
		"nexus/v1/set_vm_resources_request.json": &nexusv1.SetVmResourcesRequest{Cores: proto.Int32(0)},
		"nexus/v1/drive_snapshot.json": &nexusv1.DriveSnapshot{
			Id: "ds_1", DriveId: "drv_1", DriveName: "data", DriveDeleted: true, NodeId: "node-a",
			Owner: "sample-dev", Tags: []string{"dev"}, SizeBytes: 10 << 30, Name: "nightly-20261217-030000",
			Kind: "scheduled", ScheduleId: "dss_1", CreatedAt: "2026-12-17T03:00:00Z", CreatedBy: "daemon",
			ExpiresAt: "2026-12-24T03:00:00Z", ExclusiveBytes: 4096,
			DeletedAt: "2026-12-24T03:00:30Z", DeletedBy: "daemon", DeleteReason: "retention",
		},
		"nexus/v1/update_drive_snapshot_schedule_request.json": &nexusv1.UpdateDriveSnapshotScheduleRequest{
			Owner: proto.String("sample-dev"), Tags: []string{"dev"}, MaxAge: proto.String(""),
			SnapshotSpaceBytes: proto.Int64(0), Enabled: proto.Bool(false),
		},
		"nexus/v1/virtual_network.json": &nexusv1.VirtualNetwork{
			Id: "net_1", NodeId: "node-a", Name: "lab", Cidr: "10.89.1.0/24", Gateway: "10.89.1.1",
			BridgeName: "nxlab0", Isolation: "strict", VpnExpose: true,
			FirewallRules: []*nexusv1.FirewallRule{{
				Id: "fw_1", Direction: "egress", Action: "allow", Protocol: proto.String("tcp"), Port: 8000, PortEnd: 8010,
				Cidr: "192.0.2.0/24", Priority: 10, Description: "Sample range",
			}},
			CreatedAt: "2026-12-17T08:30:00.000Z",
		},
		"nexus/v1/image_task.json": &nexusv1.ImageTask{
			Id: "img_sync_1", Op: "sync", Ref: "registry.example/app:1", Peer: "node-b", Link: "direct", Status: "done",
			Result: &nexusv1.ImagePullResult{
				Ref: "registry.example/app:1", Id: "sha256:1234", Source: "peer:node-b", PulledAt: "2026-12-17T08:30:05Z",
			},
			StartedAt: "2026-12-17T08:30:00Z", FinishedAt: "2026-12-17T08:30:05Z",
		},
	}
}

// TestNexusVmDaemonBodies reads bodies with the keys of Nexus's own structs. A
// key without a field fails.
func TestNexusVmDaemonBodies(t *testing.T) {
	const at = `"2026-12-24T04:00:00Z"`
	const snapshot = `{"id":"ds_1","drive_id":"drv_1","drive_name":"data","size_bytes":5,"name":"s","kind":"manual","created_at":` + at + `,"created_by":"a","exclusive_bytes":0}`
	const snapshotWire = `{"id":"ds_1","drive_id":"drv_1","drive_name":"data","size_bytes":"5","name":"s","kind":"manual","created_at":` + at + `,"created_by":"a"}`
	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string
	}{
		{"vm patch", `{"root_size":"20G","shell":"","stop_grace_sec":0,"runs_as":""}`, &nexusv1.UpdateVmRequest{},
			`{"root_size":"20G","shell":"","stop_grace_sec":0,"runs_as":""}`},
		{"vm patch, nothing", `{}`, &nexusv1.UpdateVmRequest{}, `{}`},
		{"env", `{"env":{"A":"1"}}`, &nexusv1.ReplaceVmEnvRequest{}, `{"env":{"A":"1"}}`},
		{"env, cleared", `{"env":{}}`, &nexusv1.ReplaceVmEnvRequest{}, `{"env":{}}`},
		{"tags, cleared", `{"tags":[]}`, &nexusv1.ReplaceVmTagsRequest{}, `{"tags":[]}`},
		{"shares", `{"shares":["src/app"]}`, &nexusv1.ReplaceVmSharesRequest{}, `{"shares":["src/app"]}`},
		{"shares, cleared", `{"shares":[]}`, &nexusv1.ReplaceVmSharesRequest{}, `{"shares":[]}`},
		{"health check", `{"http":{"port":80,"path":"/up"},"interval_sec":1,"timeout_sec":2,"start_period_sec":3,"failure_threshold":4,"timeout_threshold_sec":5,"max_restarts":6}`,
			&nexusv1.SetVmHealthCheckRequest{},
			`{"http":{"port":80,"path":"/up"},"interval_sec":1,"timeout_sec":2,"start_period_sec":3,"failure_threshold":4,"timeout_threshold_sec":5,"max_restarts":6}`},
		{"health check, command", `{"command":["true"],"failure_exit_codes":[1]}`, &nexusv1.SetVmHealthCheckRequest{}, `{"command":["true"],"failure_exit_codes":[1]}`},
		{"health check, removed", `{"disabled":true}`, &nexusv1.SetVmHealthCheckRequest{}, `{"disabled":true}`},
		{"resources", `{"cores":2,"memory_mib":2048,"memory_gib":2}`, &nexusv1.SetVmResourcesRequest{}, `{"cores":2,"memory_mib":2048,"memory_gib":2}`},
		{"restart policy", `{"restart_policy":"always","restart_strategy":"backoff","restart_max_tries":0}`,
			&nexusv1.SetVmRestartPolicyRequest{}, `{"restart_policy":"always","restart_strategy":"backoff","restart_max_tries":0}`},
		{"migrate", `{"target_node":"node-b","target_url":"https://node-b.example","start":false}`,
			&nexusv1.MigrateVmRequest{}, `{"target_node":"node-b","target_url":"https://node-b.example","start":false}`},
		{"migrated", `{"id":"vm_1","name":"n","from_node":"a","to_node":"b","was_running":true,"new_id":"vm_2","error":"e","cleanup_error":"c"}`,
			&nexusv1.MigratedWorkload{},
			`{"id":"vm_1","name":"n","from_node":"a","to_node":"b","was_running":true,"new_id":"vm_2","error":"e","cleanup_error":"c"}`},
		{"vm snapshot", `{"id":"s_1","vm_id":"vm_1","name":"n","created_at":` + at + `}`, &nexusv1.VmSnapshot{}, `{"id":"s_1","vm_id":"vm_1","name":"n","created_at":` + at + `}`},
		{"vm snapshot create", `{"name":"n"}`, &nexusv1.CreateVmSnapshotRequest{}, `{"name":"n"}`},
		{"vm snapshot clone", `{"name":"n"}`, &nexusv1.CloneVmSnapshotRequest{}, `{"name":"n"}`},
		{"drive owner", `{"owner":"a","tags":["dev"]}`, &nexusv1.SetDriveOwnerRequest{}, `{"owner":"a","tags":["dev"]}`},
		{"unpin", `{"pin_hot":false}`, &nexusv1.SetDrivePinHotRequest{}, `{"pin_hot":false}`},
		{"snapshot space, default", `{"bytes":0}`, &nexusv1.SetDriveSnapshotSpaceRequest{}, `{"bytes":"0"}`},
		{"drive snapshot create", `{"drive":"data","name":"n","expires_in":"72h"}`, &nexusv1.CreateDriveSnapshotRequest{}, `{"drive":"data","name":"n","expires_in":"72h"}`},
		{"drive snapshot expiry", `{"expires_at":"never"}`, &nexusv1.UpdateDriveSnapshotRequest{}, `{"expires_at":"never"}`},
		{"drive snapshot restore", `{"name":"n","mount_path":"/d","owner":"a","tags":["dev"]}`, &nexusv1.RestoreDriveSnapshotRequest{}, `{"name":"n","mount_path":"/d","owner":"a","tags":["dev"]}`},
		{"drive snapshot rollback", `{"drive":{"id":"drv_1","name":"data","size_bytes":5},"pre_rollback_snapshot":` + snapshot + `}`,
			&nexusv1.RollbackDriveSnapshotResponse{}, `{"drive":{"id":"drv_1","name":"data","size_bytes":"5"},"pre_rollback_snapshot":` + snapshotWire + `}`},
		{"schedule", `{"id":"dss_1","name":"n","drive_id":"drv_1","owner":"a","tags":["dev"],"all":true,"interval":"24h0m0s","offset":"3h0m0s","keep":7,"max_age":"720h0m0s","snapshot_space_bytes":5,"enabled":true,"created_by":"a","created_at":` + at + `,"updated_at":` + at + `,"last_run_at":` + at + `,"last_error":"e","next_run_at":` + at + `}`,
			&nexusv1.DriveSnapshotSchedule{},
			`{"id":"dss_1","name":"n","drive_id":"drv_1","owner":"a","tags":["dev"],"all":true,"interval":"24h0m0s","offset":"3h0m0s","keep":7,"max_age":"720h0m0s","snapshot_space_bytes":"5","enabled":true,"created_by":"a","created_at":` + at + `,"updated_at":` + at + `,"last_run_at":` + at + `,"last_error":"e","next_run_at":` + at + `}`},
		{"schedule create, paused", `{"name":"n","drive":"data","owner":"a","tags":["dev"],"all":true,"interval":"24h","offset":"3h","keep":7,"max_age":"720h","snapshot_space_bytes":5,"enabled":false}`,
			&nexusv1.CreateDriveSnapshotScheduleRequest{},
			`{"name":"n","drive":"data","owner":"a","tags":["dev"],"all":true,"interval":"24h","offset":"3h","keep":7,"max_age":"720h","snapshot_space_bytes":"5","enabled":false}`},
		{"schedule update, nothing", `{}`, &nexusv1.UpdateDriveSnapshotScheduleRequest{}, `{}`},
		{"network", `{"id":"net_1","node_id":"a","name":"n","cidr":"10.89.1.0/24","gateway":"10.89.1.1","bridge_name":"b","isolation":"vpc","vpn_expose":false,"firewall_rules":[],"created_at":` + at + `}`,
			&nexusv1.VirtualNetwork{},
			`{"id":"net_1","node_id":"a","name":"n","cidr":"10.89.1.0/24","gateway":"10.89.1.1","bridge_name":"b","isolation":"vpc","created_at":` + at + `}`},
		{"network create", `{"name":"n","cidr":"10.89.1.0/24","bridge_name":"b","isolation":"none","vpn_expose":true,"firewall_rules":[{"direction":"ingress","action":"deny","protocol":"","target_net_id":"net_2"}]}`,
			&nexusv1.CreateVirtualNetworkRequest{},
			`{"name":"n","cidr":"10.89.1.0/24","bridge_name":"b","isolation":"none","vpn_expose":true,"firewall_rules":[{"direction":"ingress","action":"deny","protocol":"","target_net_id":"net_2"}]}`},
		{"network policy", `{"isolation":"strict","vpn_expose":true,"firewall_rules":[{"direction":"ingress","action":"deny","protocol":"any"}]}`,
			&nexusv1.SetVirtualNetworkPolicyRequest{},
			`{"isolation":"strict","vpn_expose":true,"firewall_rules":[{"direction":"ingress","action":"deny","protocol":"any"}]}`},
		{"vpn status", `{"provider":"p","connected":true,"interface":"vpn0","node_ip":"192.0.2.1","advertised_routes":["10.89.1.0/24"],"detail":"d"}`,
			&nexusv1.VpnStatus{}, `{"provider":"p","connected":true,"interface":"vpn0","node_ip":"192.0.2.1","advertised_routes":["10.89.1.0/24"],"detail":"d"}`},
		{"device", `{"id":"dev_1","name":"n","host_path":"/dev/a","container_path":"/dev/b","permissions":"rw","gid":44,"vm_id":"vm_1","created_at":` + at + `}`,
			&nexusv1.HostDevice{}, `{"id":"dev_1","name":"n","host_path":"/dev/a","container_path":"/dev/b","permissions":"rw","gid":44,"vm_id":"vm_1","created_at":` + at + `}`},
		{"device create, defaults of a CDI device", `{"name":"n","host_path":"vendor.example/gpu=0","container_path":"","permissions":"","gid":44}`,
			&nexusv1.CreateHostDeviceRequest{}, `{"name":"n","host_path":"vendor.example/gpu=0","container_path":"","permissions":"","gid":44}`},
		{"device attach", `{"vm_id":"vm_1"}`, &nexusv1.AttachHostDeviceRequest{}, `{"vm_id":"vm_1"}`},
		{"image pull", `{"ref":"r","async":true}`, &nexusv1.PullImageRequest{}, `{"ref":"r","async":true}`},
		{"image sync", `{"ref":"r","peer":"b","link":"l","async":true}`, &nexusv1.SyncImageRequest{}, `{"ref":"r","peer":"b","link":"l","async":true}`},
		{"image tasks", `{"tasks":[{"id":"img_pull_1","op":"pull","ref":"r","status":"failed","error":"e","started_at":` + at + `,"finished_at":` + at + `}]}`,
			&nexusv1.ListImageTasksResponse{},
			`{"tasks":[{"id":"img_pull_1","op":"pull","ref":"r","status":"failed","error":"e","started_at":` + at + `,"finished_at":` + at + `}]}`},
		{"artifact push", `{"repo":"r","tag":"t","files":[{"name":"a","media_type":"text/plain","data_base64":"aGk="},{"name":"b","data":"hi"}]}`,
			&nexusv1.PushOciArtifactRequest{},
			`{"repo":"r","tag":"t","files":[{"name":"a","media_type":"text/plain","data_base64":"aGk="},{"name":"b","data":"hi"}]}`},
		{"artifact pushed", `{"digest":"sha256:1"}`, &nexusv1.PushOciArtifactResponse{}, `{"digest":"sha256:1"}`},
		{"artifact pull", `{"repo":"r","ref":"t"}`, &nexusv1.PullOciArtifactRequest{}, `{"repo":"r","ref":"t"}`},
		{"artifact pulled", `{"files":[{"name":"a","media_type":"text/plain","size":2,"data_base64":"aGk="}]}`,
			&nexusv1.PullOciArtifactResponse{}, `{"files":[{"name":"a","media_type":"text/plain","size":"2","data_base64":"aGk="}]}`},
		{"template", `{"id":"tpl_1","name":"n","distro":"debian","script":"s","created_at":` + at + `,"updated_at":` + at + `}`,
			&nexusv1.ProvisioningTemplate{}, `{"id":"tpl_1","name":"n","distro":"debian","script":"s","created_at":` + at + `,"updated_at":` + at + `}`},
		{"template create", `{"name":"n","distro":"debian","script":"s"}`, &nexusv1.CreateProvisioningTemplateRequest{}, `{"name":"n","distro":"debian","script":"s"}`},
		{"template update", `{"script":"s"}`, &nexusv1.UpdateProvisioningTemplateRequest{}, `{"script":"s"}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}

func TestNexusVmDaemonSampleRoundTrip(t *testing.T) {
	for name, want := range nexusVmDaemonSamples() {
		raw, err := wire.Marshal(want)
		if err != nil {
			t.Fatal(err)
		}
		got := want.ProtoReflect().New().Interface()
		if err := wire.Unmarshal(raw, got); err != nil || !proto.Equal(got, want) {
			t.Errorf("%s: err %v, got %v", name, err, got)
		}
	}
}
