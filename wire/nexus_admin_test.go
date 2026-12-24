package wire_test

import (
	"testing"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"

	nexusv1 "github.com/Work-Fort/Proto/gen/go/workfort/nexus/v1"
	"github.com/Work-Fort/Proto/wire"
)

// nexusAdminSamples are bodies of Nexus's admin, config, cluster, node, disk and
// health endpoints.
func nexusAdminSamples() map[string]proto.Message {
	list := func(v ...any) *structpb.ListValue {
		l, err := structpb.NewList(v)
		if err != nil {
			panic(err)
		}
		return l
	}
	at := timestamppb.New(firedAt)
	return map[string]proto.Message{
		"nexus/v1/list_nexus_api_keys_response.json": &nexusv1.ListNexusApiKeysResponse{Keys: []*nexusv1.NexusApiKey{
			{Id: "key-00ff", Identity: "alice", Prefix: "nxk_", CreatedAt: at, ExpiresAt: at, RevokedAt: at},
		}},
		"nexus/v1/set_nexus_policy_request.json": &nexusv1.SetNexusPolicyRequest{
			RawPolicy: "{\"grants\": []}", Comment: "Start over", ExpectedRevision: proto.Int64(0), DryRun: true,
		},
		"nexus/v1/create_webhook_subscription_request.json": &nexusv1.CreateWebhookSubscriptionRequest{
			Url: "https://example.com/hook", LabelFilter: []string{"team", "app=demo"}, Events: []string{"job.finished"}, Owner: "alice",
		},
		"nexus/v1/nexus_health.json": &nexusv1.NexusHealth{
			Version: "v1.2.3", Status: "degraded", Checks: map[string]*nexusv1.NexusHealthCheck{"storage": {Status: "degraded", Message: "low on space"}},
		},
		"nexus/v1/disk_status.json": &nexusv1.DiskStatus{
			Enabled: true, ReadAt: at, ScanMinutes: 15, Scan: &nexusv1.DiskScan{At: at, Seconds: 2.5},
			Volumes: []*nexusv1.DiskVolume{{Name: "data", Path: "/data", SizeBytes: 4096, UsedBytes: 1024, FreeBytes: 3072, MinFreeBytes: 512, MinFreeGib: 0.5, Status: "ok"}},
			ModelRoots: []*nexusv1.ModelRoot{{
				Name: "models", Volume: "data", Path: "/data/models", TotalBytes: 1024, Partials: &nexusv1.PartialDownloads{},
				Models: []*nexusv1.ModelDirectory{{Name: "demo", Bytes: 1024, Newest: at, Variants: []*nexusv1.ModelVariantDirectory{{Name: "q4", Bytes: 1024, Newest: at}}}},
			}},
			Tiering: &nexusv1.ModelTiering{
				FastRoot: "models", ColdRoot: "archive", SettleMin: 15, Preview: true,
				Units: []*nexusv1.ModelTierUnit{{Rel: "demo/q4", Bytes: 1024, LastUse: at, LastUseFrom: "job", RetireOrder: 1, OnCold: proto.Bool(false)}},
			},
		},
		"nexus/v1/evacuate_node_request.json": &nexusv1.EvacuateNodeRequest{PreferredTarget: "node-b", IncludeJobs: proto.Bool(false), Reason: "maintenance"},
		"nexus/v1/node_status.json": &nexusv1.NodeStatus{
			Name:      "node-a",
			Schedule:  &nexusv1.MachineSchedule{Name: "node-a", Cordoned: true, Taints: []*nexusv1.MachineTaint{{Key: "gpu", Effect: "NoSchedule"}}},
			Consensus: &nexusv1.ConsensusStatus{Enabled: true, Term: 3, Leader: true, LeaderId: "node-a", CommitIndex: 42},
			Link:      &nexusv1.NodeLinkStatus{Enabled: true, Mode: "fallback", PrimaryInterface: "eth0", ForcedFallback: true, LastTransitionAt: at},
			RecentEvictions: []*nexusv1.MigratedWorkload{
				{Id: "vm-1", Name: "demo", FromNode: "node-a", ToNode: "node-b", WasRunning: true, NewId: "vm-2"},
			},
			Gossip: &nexusv1.GossipState{
				Entries:  map[string]*nexusv1.GossipEntry{"node.node-a.cordoned": {Key: "node.node-a.cordoned", Value: structpb.NewBoolValue(true), Timestamp: 1798084800000, NodeId: "node-a"}},
				Counters: map[string]*structpb.Struct{"jobs": {Fields: map[string]*structpb.Value{"node-a": structpb.NewNumberValue(2)}}},
			},
		},
		"nexus/v1/node_publish_settings.json": &nexusv1.NodePublishSettings{
			Addresses: []string{"192.0.2.10"}, PortMin: 20000, PortMax: 20100, AllowedSources: []string{"192.0.2.0/24"},
		},
		"nexus/v1/preview_schedule_request.json": &nexusv1.PreviewScheduleRequest{
			Request: &nexusv1.PlacementRequest{JobId: "job-1", MemoryGib: 16, SubmittedAt: at, Tolerations: []*nexusv1.JobToleration{{Key: "gpu", Operator: "Exists"}}},
			Nodes:   []*nexusv1.NodeCapacity{{Name: "node-a", CapacityGib: 64, UsedOrdinaryGib: 8, Schedule: &nexusv1.MachineSchedule{Name: "node-a"}}},
		},
		"nexus/v1/import_nexus_config_request.json": &nexusv1.ImportNexusConfigRequest{
			Tools: map[string]*nexusv1.ToolConfig{"bench": {
				Argv: []string{"/usr/bin/bench"}, Restrict: map[string]*structpb.ListValue{"--mode": list("fast", "full")},
				NeedsServer: proto.Bool(false), PauseWait: structpb.NewStringValue("30s"), StallMinutes: proto.Float64(0),
			}},
			Engines: map[string]*nexusv1.EngineConfig{"demo_server": {
				ImageName: "localhost/demo", HealthPath: proto.String(""), AllowedFlags: []string{"--ctx"}, Params: "env",
				AllowedEnv: map[string]*nexusv1.EngineValueRule{"MODE": {Enum: list("a", true)}, "SLOTS": {Range: []int64{1, 8}}},
			}},
			ClusterLinks: list(),
			GpuClocks:    &nexusv1.GpuClocksConfig{Driver: "none", SettleSeconds: proto.Int32(0)},
			Peers:        &nexusv1.PeersConfig{AllowWrite: proto.Bool(false), AcceptWorkersFrom: list(), List: list(map[string]any{"name": "node-b", "url": "https://node-b.example.com"})},
			Listen:       []string{"127.0.0.1:8080"},
			Builds: &nexusv1.BuildsConfig{Slots: 2, Profiles: map[string]*nexusv1.BuildProfileConfig{"go": {
				Repos: map[string]string{"demo": "https://example.com/acme/demo.git"}, Params: map[string]*nexusv1.JobBuildParam{"target": {Values: []string{"all"}, Default: proto.String("all")}},
				Steps: []*nexusv1.BuildStepConfig{{Name: "test", Argv: []string{"go", "test", "./..."}}}, Artifacts: []string{"dist/*"}, Retries: proto.Int32(0),
			}}},
			Memory: &nexusv1.MemoryConfig{CapacityGib: 64, ReservedGib: 4.5, Pools: &nexusv1.MemoryPoolsConfig{Builds: 32}},
			CloudPools: map[string]*nexusv1.CloudPoolConfig{"burst": {
				Account: "demo", Provider: "aws-batch", MaxConcurrent: 4, MaxJobMinutes: 60, Limits: &nexusv1.CloudPoolLimits{Vcpus: 4, MemoryGib: 16, DiskGib: 50},
				ImagePrefixes: []string{"registry.example.com/"}, StagerImage: "registry.example.com/stager@sha256:00ff",
				Staging: &nexusv1.CloudPoolStagingConfig{Kind: "s3", Bucket: "demo-staging"}, AwsBatch: &nexusv1.CloudPoolAwsBatchConfig{JobQueue: "demo", Platform: "fargate"},
			}},
			Overwrite: true,
		},
	}
}

// Every body as Nexus's hand-written structs write or read it today; the long ones
// are those structs with every field set. Unknown keys fail, so a misspelled field
// cannot pass.
func TestNexusAdminBodies(t *testing.T) {
	for _, c := range []struct {
		name, today string
		msg         proto.Message
		want        string // Empty: as today.
	}{
		{"api key", `{"id":"x","identity":"x","prefix":"x","created_at":"2026-12-24T04:00:00Z","expires_at":"2026-12-24T04:00:00Z","revoked_at":"2026-12-24T04:00:00Z"}`, &nexusv1.NexusApiKey{}, ""},
		{"api key create answer", `{"id":"x","identity":"x","token":"x","prefix":"x","created_at":"2026-12-24T04:00:00Z","expires_at":"2026-12-24T04:00:00Z"}`, &nexusv1.CreateNexusApiKeyResponse{}, ""},
		{"policy revision", `{"revision":7,"raw_policy":"x","sha256":"x","updated_by":"x","comment":"x","created_at":"2026-12-24T04:00:00Z"}`, &nexusv1.NexusPolicyRevision{}, `{"revision":"7","raw_policy":"x","sha256":"x","updated_by":"x","comment":"x","created_at":"2026-12-24T04:00:00Z"}`},
		{"policy set answer", `{"dry_run":true,"revision":7,"raw_policy":"x","sha256":"x","updated_by":"x","comment":"x","created_at":"2026-12-24T04:00:00Z"}`, &nexusv1.SetNexusPolicyResponse{}, `{"dry_run":true,"revision":"7","raw_policy":"x","sha256":"x","updated_by":"x","comment":"x","created_at":"2026-12-24T04:00:00Z"}`},
		{"reload", `{"engines":7,"tools":7,"accept_workers_from":7,"restart_required_changes":["x"]}`, &nexusv1.ReloadNexusConfigResponse{}, ""},
		{"webhook create", `{"url":"x","secret":"x","label_filter":["x"],"events":["x"],"owner":"x"}`, &nexusv1.CreateWebhookSubscriptionRequest{}, ""},
		{"caller", `{"authenticated":true,"subject":"x","email":"x","can_console":true,"is_admin":true,"can_snapshot_admin":true}`, &nexusv1.NexusCaller{}, ""},
		{"test notification", `{"delivered":true,"cause":"x","topic":"x","waiting":7}`, &nexusv1.TestNotificationResponse{}, ""},
		{"health", `{"version":"x","status":"x","checks":{"k":{"status":"x","message":"x"}}}`, &nexusv1.NexusHealth{}, ""},
		{"disk", `{"enabled":true,"volumes":[{"name":"x","path":"x","size_bytes":7,"used_bytes":7,"free_bytes":7,"min_free_bytes":7,"min_free_gib":1.5,"status":"x","error":"x"}],"model_roots":[{"name":"x","volume":"x","not_mounted":true,"path":"x","total_bytes":7,"models":[{"name":"x","bytes":7,"newest":"2026-12-24T04:00:00Z","variants":[{"name":"x","bytes":7,"newest":"2026-12-24T04:00:00Z"}]}],"partials":{"count":7,"bytes":7,"cache_bytes":7,"largest":[{"path":"x","bytes":7,"mtime":"2026-12-24T04:00:00Z"}]},"error":"x"}],"read_at":"2026-12-24T04:00:00Z","scan":{"at":"2026-12-24T04:00:00Z","seconds":1.5,"scanning":true,"error":"x"},"scan_minutes":7,"tiering":{"fast_root":"x","cold_root":"x","cold_peer":"x","intakes":[{"id":"x","peer":"x","unit":"x","state":"x","already":true,"copied_bytes":7,"done_bytes":7,"total_bytes":7,"code":"x","detail":"x","since":"2026-12-24T04:00:00Z"}],"settle_min":7,"mount_command":true,"serves":["x"],"sources":["x"],"holds":[{"id":"x","unit":"x","root":"x","peer":"x","since":"2026-12-24T04:00:00Z","ttl_s":7}],"warnings":["x"],"preview":true,"units":[{"rel":"x","bytes":7,"last_use":"2026-12-24T04:00:00Z","last_use_from":"x","pin":"x","retire_order":7,"on_cold":true}],"preview_error":"x","recent_moves":[{"unit":"x","direction":"x","bytes":7,"seconds":1.5,"at":"2026-12-24T04:00:00Z","why":"x","skipped":"x","peer":"x","copied_bytes":7}]}}`, &nexusv1.DiskStatus{}, `{"enabled":true,"volumes":[{"name":"x","path":"x","size_bytes":"7","used_bytes":"7","free_bytes":"7","min_free_bytes":"7","min_free_gib":1.5,"status":"x","error":"x"}],"model_roots":[{"name":"x","volume":"x","not_mounted":true,"path":"x","total_bytes":"7","models":[{"name":"x","bytes":"7","newest":"2026-12-24T04:00:00Z","variants":[{"name":"x","bytes":"7","newest":"2026-12-24T04:00:00Z"}]}],"partials":{"count":7,"bytes":"7","cache_bytes":"7","largest":[{"path":"x","bytes":"7","mtime":"2026-12-24T04:00:00Z"}]},"error":"x"}],"read_at":"2026-12-24T04:00:00Z","scan":{"at":"2026-12-24T04:00:00Z","seconds":1.5,"scanning":true,"error":"x"},"scan_minutes":7,"tiering":{"fast_root":"x","cold_root":"x","cold_peer":"x","intakes":[{"id":"x","peer":"x","unit":"x","state":"x","already":true,"copied_bytes":"7","done_bytes":"7","total_bytes":"7","code":"x","detail":"x","since":"2026-12-24T04:00:00Z"}],"settle_min":7,"mount_command":true,"serves":["x"],"sources":["x"],"holds":[{"id":"x","unit":"x","root":"x","peer":"x","since":"2026-12-24T04:00:00Z","ttl_s":7}],"warnings":["x"],"preview":true,"units":[{"rel":"x","bytes":"7","last_use":"2026-12-24T04:00:00Z","last_use_from":"x","pin":"x","retire_order":7,"on_cold":true}],"preview_error":"x","recent_moves":[{"unit":"x","direction":"x","bytes":"7","seconds":1.5,"at":"2026-12-24T04:00:00Z","why":"x","skipped":"x","peer":"x","copied_bytes":"7"}]}}`},
		{"nfs mounts", `{"mounts":[{"name":"x","mount_point":"x","mounted":true,"active_transport":"x","source":"x","options":"x","error":"x"}]}`, &nexusv1.ListNfsMountsResponse{}, ""},
		{"node status", `{"name":"x","schedule":{"name":"x","cordoned":true,"draining":true,"ephemeral":true,"taints":[{"key":"x","value":"x","effect":"x"}]},"lend":{"mode":"x","nexus_memory_gib":7,"nexus_cores":7,"borrowed_preemptible_gib":7,"evicted_job_ids":["x"]},"consensus":{"enabled":true,"term":7,"leader":true,"leader_id":"x","commit_index":7,"holding_vip":true,"vip_cidr":"x"},"link":{"enabled":true,"mode":"x","override_mode":"x","primary_interface":"x","primary_up":true,"forced_fallback":true,"last_transition_at":"2026-12-24T04:00:00Z","last_error":"x"},"recent_evictions":[{"id":"x","name":"x","from_node":"x","to_node":"x","was_running":true,"new_id":"x","error":"x","cleanup_error":"x"}],"rdma_ports":[{"ibdev":"x","port":7,"state":"x","phys_state":"x","link_layer":"x","active_width":"x","active_speed":"x","node_guid":"x","pci_addr":"x","uverbs_path":"x","subnet":"x","mac":"x"}],"active_gangs":["x"],"cluster_links":[{"machines":["x","x"],"links":[{"name":"x","addresses":["x","x"],"subnet":"x","macs":["x","x"],"rdma_pci_addrs":["x","x"],"rdma_node_guids":["x","x"],"health":"x","rails":7,"rdma_gbps":1.5,"ip_gbps":1.5,"measured_at":"x","configured_health":"x","health_source":"x","health_detail":"x"}],"total":{"gbps":1.5,"kind":"x","links":7,"healthy_links":7,"measured":7,"degraded":true}}],"rdma_observations":{"k":{"node":"x","observed_at":"2026-12-24T04:00:00Z","ports":[{"ibdev":"x","pci_addr":"x","node_guid":"x","state":"x","measured_gbps":1.5}],"error":"x"}},"build_groups":[{"group_id":"x","state":"x","total":7,"done":7,"failed":7,"cancelled":7,"running":7,"pending":7}],"gossip":{"entries":{"k":{"key":"x","value":{"a":1},"timestamp":7,"node_id":"x"}},"counters":{"k":{"k":7}}}}`, &nexusv1.NodeStatus{}, `{"name":"x","schedule":{"name":"x","cordoned":true,"draining":true,"ephemeral":true,"taints":[{"key":"x","value":"x","effect":"x"}]},"lend":{"mode":"x","nexus_memory_gib":7,"nexus_cores":7,"borrowed_preemptible_gib":7,"evicted_job_ids":["x"]},"consensus":{"enabled":true,"term":"7","leader":true,"leader_id":"x","commit_index":"7","holding_vip":true,"vip_cidr":"x"},"link":{"enabled":true,"mode":"x","override_mode":"x","primary_interface":"x","primary_up":true,"forced_fallback":true,"last_transition_at":"2026-12-24T04:00:00Z","last_error":"x"},"recent_evictions":[{"id":"x","name":"x","from_node":"x","to_node":"x","was_running":true,"new_id":"x","error":"x","cleanup_error":"x"}],"rdma_ports":[{"ibdev":"x","port":7,"state":"x","phys_state":"x","link_layer":"x","active_width":"x","active_speed":"x","node_guid":"x","pci_addr":"x","uverbs_path":"x","subnet":"x","mac":"x"}],"active_gangs":["x"],"cluster_links":[{"machines":["x","x"],"links":[{"name":"x","addresses":["x","x"],"subnet":"x","macs":["x","x"],"rdma_pci_addrs":["x","x"],"rdma_node_guids":["x","x"],"health":"x","rails":7,"rdma_gbps":1.5,"ip_gbps":1.5,"measured_at":"x","configured_health":"x","health_source":"x","health_detail":"x"}],"total":{"gbps":1.5,"kind":"x","links":7,"healthy_links":7,"measured":7,"degraded":true}}],"rdma_observations":{"k":{"node":"x","observed_at":"2026-12-24T04:00:00Z","ports":[{"ibdev":"x","pci_addr":"x","node_guid":"x","state":"x","measured_gbps":1.5}],"error":"x"}},"build_groups":[{"group_id":"x","state":"x","total":7,"done":7,"failed":7,"cancelled":7,"running":7,"pending":7}],"gossip":{"entries":{"k":{"key":"x","value":{"a":1},"timestamp":"7","node_id":"x"}},"counters":{"k":{"k":7}}}}`},
		{"node lend", `{"mode":"x","nexus_memory_gib":7,"nexus_cores":7,"borrowed_preemptible_gib":7,"evicted_job_ids":["x"]}`, &nexusv1.NodeLendStatus{}, ""},
		{"node link", `{"enabled":true,"mode":"x","override_mode":"x","primary_interface":"x","primary_up":true,"forced_fallback":true,"last_transition_at":"2026-12-24T04:00:00Z","last_error":"x"}`, &nexusv1.NodeLinkStatus{}, ""},
		{"node telemetry", `{"node":"x","timestamp":"2026-12-24T04:00:00Z","uptime_seconds":1.5,"load_avg":[1.5,1.5,1.5],"memory":{"total_gib":1.5,"available_gib":1.5,"used_gib":1.5,"swap_total_gib":1.5,"swap_free_gib":1.5},"filesystems":[{"name":"x","path":"x","fstype":"x","total_gib":1.5,"free_gib":1.5,"avail_gib":1.5,"used_pct":1.5}]}`, &nexusv1.NodeTelemetry{}, ""},
		{"node taints", `{"taints":[{"key":"x","value":"x","effect":"x"}]}`, &nexusv1.SetNodeTaintsRequest{}, ""},
		{"drain", `{"target_node":"x","preferred_target":"x","execute":true,"candidates":[{"job_id":"x","preemptible":true,"tolerations":[{"key":"x","operator":"x","value":"x","effect":"x"}]}]}`, &nexusv1.DrainNodeRequest{}, ""},
		{"drain answer", `{"node":"x","cordoned":true,"evict_immediate":["x"],"wait_graceful":["x"],"migrated_vms":[{"id":"x","name":"x","from_node":"x","to_node":"x","was_running":true,"new_id":"x","error":"x","cleanup_error":"x"}]}`, &nexusv1.DrainNodeResponse{}, ""},
		{"evacuate", `{"target_node":"x","preferred_target":"x","prefer_permanent":true,"include_jobs":true,"reason":"x"}`, &nexusv1.EvacuateNodeRequest{}, ""},
		{"evacuate answer", `{"node":"x","cordoned":true,"migrated_vms":[{"id":"x","name":"x","from_node":"x","to_node":"x","was_running":true,"new_id":"x","error":"x","cleanup_error":"x"}],"evicted_jobs":["x"],"wait_graceful":["x"]}`, &nexusv1.EvacuateNodeResponse{}, ""},
		{"publish settings", `{"addresses":["x"],"port_min":7,"port_max":7,"allowed_sources":["x"]}`, &nexusv1.NodePublishSettings{}, ""},
		{"publish status", `{"settings":{"addresses":["x"],"port_min":7,"port_max":7,"allowed_sources":["x"]},"ports":[{"vm_id":"x","endpoint":"x","host_port":7,"address":"x"}],"error":"x","vm_errors":{"k":"x"}}`, &nexusv1.NodePublishStatus{}, ""},
		{"reconcile", `{"dry_run":true,"done":[{"vm_id":"x","name":"x","action":"x","reason":"x"}],"unexplained":[{"vm_id":"x","name":"x","action":"x","reason":"x"}]}`, &nexusv1.ReconcileNodeResponse{}, ""},
		{"rdma ports", `{"ports":[{"ibdev":"x","port":7,"state":"x","phys_state":"x","link_layer":"x","active_width":"x","active_speed":"x","node_guid":"x","pci_addr":"x","uverbs_path":"x","subnet":"x","mac":"x"}]}`, &nexusv1.ListRdmaPortsResponse{}, ""},
		{"consensus", `{"enabled":true,"term":7,"leader":true,"leader_id":"x","commit_index":7,"holding_vip":true,"vip_cidr":"x"}`, &nexusv1.ConsensusStatus{}, `{"enabled":true,"term":"7","leader":true,"leader_id":"x","commit_index":"7","holding_vip":true,"vip_cidr":"x"}`},
		{"cluster links", `{"links":[{"machines":["x","x"],"links":[{"name":"x","addresses":["x","x"],"subnet":"x","macs":["x","x"],"rdma_pci_addrs":["x","x"],"rdma_node_guids":["x","x"],"health":"x","rails":7,"rdma_gbps":1.5,"ip_gbps":1.5,"measured_at":"x","configured_health":"x","health_source":"x","health_detail":"x"}],"total":{"gbps":1.5,"kind":"x","links":7,"healthy_links":7,"measured":7,"degraded":true}}],"observations":{"k":{"node":"x","observed_at":"2026-12-24T04:00:00Z","ports":[{"ibdev":"x","pci_addr":"x","node_guid":"x","state":"x","measured_gbps":1.5}],"error":"x"}}}`, &nexusv1.ListClusterLinksResponse{}, ""},
		{"cluster state", `{"nodes":[{"id":"x","raft_id":7,"addr":"x","fallback_addrs":["x"],"zone":"x","role":"x","ephemeral":true,"labels":{"k":"x"},"taints":["x"],"cordoned":true,"draining":true,"updated_at":7,"removed":true}],"jobs":[{"job_id":"x","status":"x","assigned_node":"x","payload":{"a":1},"updated_at":7}],"vms":[{"id":"x","node_id":"x","name":"x","state":"x","image":"x","runtime":"x","ip":"x","network_id":"x","meta":{"a":1},"updated_at":7,"owner_node":"x","epoch":7,"move_id":"x"}],"vm_names":[{"name":"x","vm_id":"x"}],"moves":[{"id":"x","vm_id":"x","from":"x","to":"x","epoch":7,"phase":"x","started_at":7,"decided":"x","updated_at":7}],"drives":[{"id":"x","node_id":"x","name":"x","size_bytes":7,"mount_path":"x","vm_id":"x","updated_at":7}],"networks":[{"id":"x","node_id":"x","name":"x","cidr":"x","gateway":"x","bridge_name":"x","isolation":"x","vpn_expose":true,"firewall_rules":[{"a":1}],"updated_at":7}],"config":[{"section":"x","body":{"a":1},"updated_at":7}],"kv":[{"key":"x","value":{"a":1},"updated_at":7}]}`, &nexusv1.ClusterStateSnapshot{}, `{"nodes":[{"id":"x","raft_id":"7","addr":"x","fallback_addrs":["x"],"zone":"x","role":"x","ephemeral":true,"labels":{"k":"x"},"taints":["x"],"cordoned":true,"draining":true,"updated_at":"7","removed":true}],"jobs":[{"job_id":"x","status":"x","assigned_node":"x","payload":{"a":1},"updated_at":"7"}],"vms":[{"id":"x","node_id":"x","name":"x","state":"x","image":"x","runtime":"x","ip":"x","network_id":"x","meta":{"a":1},"updated_at":"7","owner_node":"x","epoch":"7","move_id":"x"}],"vm_names":[{"name":"x","vm_id":"x"}],"moves":[{"id":"x","vm_id":"x","from":"x","to":"x","epoch":"7","phase":"x","started_at":"7","decided":"x","updated_at":"7"}],"drives":[{"id":"x","node_id":"x","name":"x","size_bytes":"7","mount_path":"x","vm_id":"x","updated_at":"7"}],"networks":[{"id":"x","node_id":"x","name":"x","cidr":"x","gateway":"x","bridge_name":"x","isolation":"x","vpn_expose":true,"firewall_rules":[{"a":1}],"updated_at":"7"}],"config":[{"section":"x","body":{"a":1},"updated_at":"7"}],"kv":[{"key":"x","value":{"a":1},"updated_at":"7"}]}`},
		{"schedule preview", `{"request":{"job_id":"x","memory_gib":7,"node_count":7,"exclusive":true,"preemptible":true,"tolerations":[{"key":"x","operator":"x","value":"x","effect":"x"}],"host_network":true,"cloud":true,"submitted_at":"2026-12-24T04:00:00Z","priority":7},"nodes":[{"name":"x","capacity_gib":7,"reserved_system_gib":7,"used_ordinary_gib":7,"used_preemptible_gib":7,"lent_gib":7,"reserved_for_job":"x","exclusive_job":"x","running_jobs":[{"job_id":"x","memory_gib":7,"preemptible":true,"uses_borrowed":true}],"schedule":{"name":"x","cordoned":true,"draining":true,"ephemeral":true,"taints":[{"key":"x","value":"x","effect":"x"}]}}]}`, &nexusv1.PreviewScheduleRequest{}, ""},
		{"schedule preview answer", `{"action":"x","nodes":["x"],"evict_preemptible_ids":["x"],"reason":"x"}`, &nexusv1.PreviewScheduleResponse{}, ""},
		{"config tool", `{"argv":["x"],"cwd":"x","env":{"k":"x"},"subcommands":["x"],"inject":{"k":"x"},"forbid":["x"],"restrict":{"k":["x"]},"restrict_optional":true,"flags":["x"],"allow":["x"],"needs_server":true,"pause":"x","pause_wait":30000000000,"builds_images":true,"resumable":true,"reentrant":true,"stall_minutes":1.5,"yield_exits":[7],"requires":["x"]}`, &nexusv1.ToolConfig{}, ""},
		{"config engine", `{"name":"x","params":"x","command":["x"],"unit":"x","image_name":"x","models_root_host":"x","container_models":"x","container_port":7,"network":"x","publish":["x"],"devices":["x"],"extra_run_args":["x"],"health_check":"x","health_path":"x","health_timeout_min":1.5,"stop_timeout_s":7,"container_prefix":"x","allowed_flags":["x"],"model_flags":["x"],"allowed_rpc_peers":["x"],"flag_ranges":{"k":[7]},"allowed_env":{"k":{"pattern":"x","range":[7],"positive_number":true,"enum":["x"]}},"forbidden_env":["x"],"env_path_vars":["x"],"config_file":{"container_path":"x","format":"x"},"config_base":{"k":"x"},"allowed_config":{"k":{"pattern":"x","range":[7],"positive_number":true,"enum":["x"]}},"config_path_keys":["x"],"models_mount":"x","extra_mounts":[{"from":"x","to":"x"}],"role":"x","health_port":7,"worker":{"peer":"x","peer_selector":"x","engine":"x","port":7,"flag":"x","attached_when":{"head_log_not_matches":"x","worker_log_matches":"x","within_s":7}}}`, &nexusv1.EngineConfig{}, `{"name":"x","params":"x","command":["x"],"unit":"x","image_name":"x","models_root_host":"x","container_models":"x","container_port":7,"network":"x","publish":["x"],"devices":["x"],"extra_run_args":["x"],"health_check":"x","health_path":"x","health_timeout_min":1.5,"stop_timeout_s":7,"container_prefix":"x","allowed_flags":["x"],"model_flags":["x"],"allowed_rpc_peers":["x"],"flag_ranges":{"k":[7]},"allowed_env":{"k":{"pattern":"x","range":["7"],"positive_number":true,"enum":["x"]}},"forbidden_env":["x"],"env_path_vars":["x"],"config_file":{"container_path":"x","format":"x"},"config_base":{"k":"x"},"allowed_config":{"k":{"pattern":"x","range":["7"],"positive_number":true,"enum":["x"]}},"config_path_keys":["x"],"models_mount":"x","extra_mounts":[{"from":"x","to":"x"}],"role":"x","health_port":7,"worker":{"peer":"x","peer_selector":"x","engine":"x","port":7,"flag":"x","attached_when":{"head_log_not_matches":"x","worker_log_matches":"x","within_s":7}}}`},
		{"config baseline", `{"unit_sha256":"x","manage":true,"total_slots":7,"n_ctx":7,"models_root_host":"x","container_models":"x"}`, &nexusv1.BaselineConfig{}, ""},
		{"config gpu clocks", `{"driver":"x","settle_seconds":7,"verify_seconds":7,"external":{"helper":"x","device":"x","sudo":"x","fixed_domains":["x"]}}`, &nexusv1.GpuClocksConfig{}, ""},
		{"config cluster", `{"role":"x","members":["x"],"poll_s":7,"place_builds":true,"aged_min":7,"drain_max_min":7,"preempt_builds":true,"links":[{"machines":["x"],"links":[{"name":"x","addresses":["x"],"subnet":"x","macs":["x"],"rdma_pci_addrs":["x"],"rdma_node_guids":["x"],"health":"x","rails":7,"rdma_gbps":1.5,"ip_gbps":1.5,"measured_at":"x"}]}],"consensus":{"enabled":true,"node_id":"x","role":"x","state_dir":"x","tick_ms":7,"peers":[{"id":"x","role":"x","address":"x","fallback_addresses":["x"],"raft_id":7}],"vip":{"enabled":true,"cidr":"x","interface":"x"},"join":true},"taints":[{"key":"x","value":"x","effect":"x"}],"ephemeral":true,"evict_containers":true,"link_failover":{"enabled":true,"primary_interface":"x","poll_ms":7,"probe_timeout_ms":7,"evacuate_on_undock":true,"uncordon_on_redock":true}}`, &nexusv1.ClusterConfig{}, `{"role":"x","members":["x"],"poll_s":7,"place_builds":true,"aged_min":7,"drain_max_min":7,"preempt_builds":true,"links":[{"machines":["x"],"links":[{"name":"x","addresses":["x"],"subnet":"x","macs":["x"],"rdma_pci_addrs":["x"],"rdma_node_guids":["x"],"health":"x","rails":7,"rdma_gbps":1.5,"ip_gbps":1.5,"measured_at":"x"}]}],"consensus":{"enabled":true,"node_id":"x","role":"x","state_dir":"x","tick_ms":7,"peers":[{"id":"x","role":"x","address":"x","fallback_addresses":["x"],"raft_id":"7"}],"vip":{"enabled":true,"cidr":"x","interface":"x"},"join":true},"taints":[{"key":"x","value":"x","effect":"x"}],"ephemeral":true,"evict_containers":true,"link_failover":{"enabled":true,"primary_interface":"x","poll_ms":7,"probe_timeout_ms":7,"evacuate_on_undock":true,"uncordon_on_redock":true}}`},
		{"config peers", `{"allow_write":true,"accept_workers_from":["x"],"lease":{"ttl_s":7,"heartbeat_s":7,"grant_wait_min":1.5,"retry_window_min":1.5,"link_timeout_s":7},"list":[{"name":"x","url":"x","fallback_urls":["x"],"link":"x","role":"x","worker_port":7,"labels":{"k":"x"}}]}`, &nexusv1.PeersConfig{}, `{"allow_write":true,"accept_workers_from":["x"],"lease":{"ttl_s":7,"heartbeat_s":7,"grant_wait_min":1.5,"retry_window_min":1.5,"link_timeout_s":7},"list":[{"fallback_urls":["x"],"labels":{"k":"x"},"link":"x","name":"x","role":"x","url":"x","worker_port":7}]}`},
		{"config peer", `{"name":"x","url":"x","fallback_urls":["x"],"link":"x","role":"x","worker_port":7,"labels":{"k":"x"}}`, &nexusv1.PeerConfig{}, ""},
		{"config builds", `{"workspace_root":"x","slots":7,"keep_workspaces":true,"retention_days":7,"max_artifacts_gib":1.5,"serve_artifacts":true,"quiet_lanes":["x"],"combine_bundle_url":"x","combine_bundle_tls":{"cert_file":"x","key_file":"x","ca_file":"x"},"profiles":{"k":{"repos":{"k":"x"},"repo_patterns":["x"],"refs":["x"],"params":{"k":{"pattern":"x","values":["x"],"default":"x"}},"steps":[{"name":"x","argv":["x"]}],"image":"x","runtime":"x","volumes":["x"],"isolation":"x","allow":["x"],"devices":["x"],"capabilities":["x"],"network":"x","env":{"k":"x"},"wrapper":["x"],"artifacts":["x"],"max_artifact_mib":7,"max_job_artifacts_mib":7,"memory_gib":7,"timeout_min":7,"retries":7,"preemptible":true,"cpu_weight":"x","io_weight":7,"cpus":7,"disk_gib":7,"gpus":7,"arch":"x","secrets":{"k":"x"}}}}`, &nexusv1.BuildsConfig{}, ""},
		{"config memory", `{"capacity_gib":1.5,"reserved_gib":1.5,"baseline_gib":1.5,"pools":{"models":1.5,"builds":1.5}}`, &nexusv1.MemoryConfig{}, ""},
		{"config cloud pool", `{"account":"x","provider":"x","max_concurrent":7,"max_job_minutes":7,"max_queue_minutes":7,"limits":{"vcpus":7,"memory_gib":7,"gpus":7,"disk_gib":7},"device_classes":["x"],"architectures":["x"],"image_prefixes":["x"],"secret_ref_prefixes":["x"],"stager_image":"x","staging":{"kind":"x","bucket":"x","prefix":"x","url_ttl_min":7},"poll_seconds":7,"adopt_wait_seconds":7,"price":{"currency":"x","vcpu_hour":1.5,"gib_hour":1.5,"gpu_hour":1.5},"daily_budget":1.5,"aws_batch":{"job_queue":"x","platform":"x","execution_role_arn":"x","job_role_arn":"x","log_group":"x","assign_public_ip":true,"tags":{"k":"x"}}}`, &nexusv1.CloudPoolConfig{}, ""},

		{"api keys", `{"keys":[{"id":"k","identity":"a","prefix":"p"}]}`, &nexusv1.ListNexusApiKeysResponse{}, ""},
		{"api key create", `{"identity":"a","ttl":"720h"}`, &nexusv1.CreateNexusApiKeyRequest{}, ""},
		{"api key register", `{"identity":"a","sha256":"00","hash":"01","token_hash":"02","ttl":"1h"}`, &nexusv1.RegisterNexusApiKeyRequest{}, ""},
		{"api key revoke", `{"revoked":"k"}`, &nexusv1.RevokeNexusApiKeyResponse{}, ""},
		{"policy set", `{"raw_policy":"{}","comment":"c","expected_revision":0,"dry_run":true}`, &nexusv1.SetNexusPolicyRequest{}, `{"raw_policy":"{}","comment":"c","expected_revision":"0","dry_run":true}`},
		{"policy rollback", `{"revision":3,"comment":"c","expected_revision":4,"dry_run":true}`, &nexusv1.RollbackNexusPolicyRequest{}, `{"revision":"3","comment":"c","expected_revision":"4","dry_run":true}`},
		{"policy revisions", `{"revisions":[{"revision":3}]}`, &nexusv1.ListNexusPolicyRevisionsResponse{}, `{"revisions":[{"revision":"3"}]}`},
		{"webhook create answer", `{"created_at":"2026-12-24T04:00:00Z","disabled":true,"disabled_reason":"r","events":["job.finished"],"id":"w","label_filter":[{"key":"k","value":"v","has_value":true}],"owner":"a","secret":"s","url":"u"}`, &nexusv1.CreateWebhookSubscriptionResponse{},
			`{"id":"w","url":"u","label_filter":[{"key":"k","value":"v","has_value":true}],"events":["job.finished"],"created_at":"2026-12-24T04:00:00Z","disabled":true,"disabled_reason":"r","owner":"a","secret":"s"}`},
		{"webhooks", `{"webhooks":[{"id":"w"}]}`, &nexusv1.ListWebhookSubscriptionsResponse{}, ""},
		{"webhook delete", `{"deleted":"w"}`, &nexusv1.DeleteWebhookSubscriptionResponse{}, ""},
		{"webhook deliveries", `{"deliveries":[{"webhook_id":"m","status_code":204}]}`, &nexusv1.ListWebhookDeliveriesResponse{}, ""},
		{"daemon stop", `{"stopping":true,"with_job":true}`, &nexusv1.StopNexusDaemonResponse{}, ""},
		{"daemon restart", `{"restarting":true,"with_job":true}`, &nexusv1.RestartNexusDaemonResponse{}, ""},
		{"scheduler health", `{"status":"healthy"}`, &nexusv1.NexusHealth{}, ""},
		{"leader health", `{"leader":true,"leader_id":"n","status":"leader","term":3}`, &nexusv1.NexusLeaderHealth{}, `{"status":"leader","leader":true,"leader_id":"n","term":"3"}`},
		{"nfs mount", `{"name":"n"}`, &nexusv1.MountNfsRequest{}, ""},
		{"nfs unmount", `{"name":"n","lazy":true}`, &nexusv1.UnmountNfsRequest{}, ""},
		{"nfs unmount answer", `{"status":"unmounted"}`, &nexusv1.UnmountNfsResponse{}, ""},
		{"node cordon", `{"cordoned":true}`, &nexusv1.SetNodeCordonRequest{}, ""},
		{"node link mode", `{"mode":"auto"}`, &nexusv1.SetNodeLinkModeRequest{}, ""},
		{"config put", `{"name":"n","restart_required":true}`, &nexusv1.PutNamedConfigResponse{}, ""},
		{"config delete", `{"deleted":"n","restart_required":true}`, &nexusv1.DeleteNamedConfigResponse{}, ""},
		{"config section put", `{"section":"gpu_clocks","restart_required":true}`, &nexusv1.PutConfigSectionResponse{}, ""},
		{"config tools", `{"tools":{"t":{"argv":["a"]}}}`, &nexusv1.ListToolConfigsResponse{}, ""},
		{"config engines", `{"engines":{"e":{"image_name":"i"}}}`, &nexusv1.ListEngineConfigsResponse{}, ""},
		{"config", `{"tools":{},"engines":{},"cluster_links":[],"baseline":{},"gpu_clocks":{},"cluster":{},"peers":{},"listen":["a"],"builds":{},"memory":{},"cloud_pools":{"p":{}},"updated_at":"2026-12-24T04:00:00Z"}`, &nexusv1.NexusConfig{},
			`{"cluster_links":[],"baseline":{},"gpu_clocks":{},"cluster":{},"peers":{},"listen":["a"],"builds":{},"memory":{},"cloud_pools":{"p":{}},"updated_at":"2026-12-24T04:00:00Z"}`},
		{"config import answer", `{"config":{"listen":["a"]},"restart_required":true}`, &nexusv1.ImportNexusConfigResponse{}, ""},

		// Values that mean something else than a missing field.
		{"engine without a health path", `{"image_name":"i","health_path":""}`, &nexusv1.EngineConfig{}, ""},
		{"gpu clocks without waits", `{"driver":"none","settle_seconds":0,"verify_seconds":0}`, &nexusv1.GpuClocksConfig{}, ""},
		{"peers, cleared", `{"allow_write":false,"accept_workers_from":[],"list":[]}`, &nexusv1.PeersConfig{}, ""},
		{"tool pause as a duration", `{"argv":["a"],"needs_server":false,"pause_wait":"30s","stall_minutes":0}`, &nexusv1.ToolConfig{}, ""},
		{"unit not known on cold storage", `{"rel":"r","on_cold":null}`, &nexusv1.ModelTierUnit{}, `{"rel":"r"}`},
	} {
		t.Run(c.name, func(t *testing.T) {
			if err := protojson.Unmarshal([]byte(c.today), c.msg.ProtoReflect().New().Interface()); err != nil {
				t.Fatalf("a key without a field: %v", err)
			}
			if c.want == "" {
				c.want = c.today
			}
			decodeReencode(t, c.today, c.msg, c.want)
		})
	}
}

func TestNexusAdminSampleRoundTrip(t *testing.T) {
	for name, want := range nexusAdminSamples() {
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
