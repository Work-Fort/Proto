package wire_test

import (
	"testing"
	"time"

	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/types/known/timestamppb"

	commonv1 "github.com/Work-Fort/Proto/gen/go/workfort/common/v1"
	"github.com/Work-Fort/Proto/wire"
)

// commandSamples are slash-command manifests (ServiceManifest.commands_path)
// and the answers of their endpoints.
func commandSamples() map[string]proto.Message {
	return map[string]proto.Message{
		// Nexus's commands, with kind, endpoint and route inside action.
		"common/v1/slash_command_manifest.json": &commonv1.SlashCommandManifest{
			Version: 1,
			Commands: []*commonv1.SlashCommand{
				{
					Name: "cluster", Description: "Show Nexus cluster, queue, and node status summary",
					Usage: "/cluster", Shareable: proto.Bool(true),
					Action: &commonv1.SlashCommandAction{Kind: "markdown", Endpoint: "/v1/commands/cluster"},
				},
				{
					Name: "machines", Description: "Open Nexus machines and hardware overview",
					Usage: "/machines", Shareable: proto.Bool(false),
					Action: &commonv1.SlashCommandAction{Kind: "navigate", Route: "/machines"},
				},
			},
		},
		"common/v1/slash_command_manifest_all_fields.json": &commonv1.SlashCommandManifest{
			Version: 1,
			Commands: []*commonv1.SlashCommand{
				{
					Name: "board", Aliases: []string{"b", "kanban"}, Description: "Open a board",
					Usage: "/board [project]", ArgPlaceholder: "project",
					Action:              &commonv1.SlashCommandAction{Kind: "navigate", Route: "/boards/{arg}", EmptyRoute: "/boards"},
					CompletionsEndpoint: proto.String("/v1/completions/boards"),
				},
				{
					Name: "note", Description: "Show a note", ArgPlaceholder: "id", RequiresArg: true, Shareable: proto.Bool(false),
					Action: &commonv1.SlashCommandAction{Kind: "markdown", Endpoint: "/v1/notes/{arg}", Title: "Note"},
				},
				{
					Name: "hours", Description: "Show support hours",
					Action: &commonv1.SlashCommandAction{Kind: "markdown", Body: "Every day, **08:00 to 18:00**", Title: "Support hours"},
				},
			},
		},
		"common/v1/slash_command_answer.json": &commonv1.SlashCommandAnswer{
			Title: "Nexus Cluster Status",
			Body: proto.String("**Node:** `local`\n\n- **Governance:** schedulable\n- **Consensus:** standalone\n" +
				"\n### Queue\n\n- **Running:** 0\n- **Queued:** 0\n- **Paused:** 0\n- **State:** active\n"),
			Shareable: proto.Bool(true),
		},
		"common/v1/slash_command_answer_summary.json": &commonv1.SlashCommandAnswer{
			Title: "Usage", Body: proto.String("**Weekly:** 42.5% (17 of 40 used)\n\n**Daily:** 0%\n"), Shareable: proto.Bool(false),
			Summary: &commonv1.SlashCommandSummary{
				Groups: []*commonv1.SlashCommandGroup{{
					Title: "Team plan", Subtitle: "Shared", Stale: true,
					Meters: []*commonv1.SlashCommandMeter{
						{
							Label: "Weekly", Percent: proto.Float64(42.5), TargetPercent: proto.Float64(60),
							Detail: "17 of 40 used", Tone: "success",
							ResetsAt: timestamppb.New(time.Date(2027, 1, 4, 0, 0, 0, 0, time.UTC)),
						},
						{Label: "Daily", Percent: proto.Float64(0)},
					},
				}},
				ObservedAt: timestamppb.New(time.Date(2026, 12, 29, 2, 0, 0, 0, time.UTC)),
				Route:      "/usage",
			},
		},
		"common/v1/slash_command_answer_summary_state.json": &commonv1.SlashCommandAnswer{
			Title: "Usage", Body: proto.String("**Weekly:** 74% (over pace)\n\n**Daily:** 10%\n"),
			Summary: &commonv1.SlashCommandSummary{
				Groups: []*commonv1.SlashCommandGroup{{
					Title: "Team plan",
					Meters: []*commonv1.SlashCommandMeter{
						{
							Label: "Weekly", Percent: proto.Float64(74), TargetPercent: proto.Float64(60), Tone: "warning",
							State: "Over pace", TargetHint: "14 points over pace",
						},
						{Label: "Daily", Percent: proto.Float64(10)},
					},
				}},
			},
		},
		"common/v1/slash_command_completions.json": &commonv1.SlashCommandCompletionsResponse{
			Items: []*commonv1.SlashCommandCompletion{
				{Id: "docs#1", Label: "Fix a link", Subtitle: "docs", Badge: "Open", Tone: "success", Route: "/docs/1"},
				{Id: "docs#12", Label: "Add a page"},
			},
		},
		"common/v1/slash_command_answer_empty.json": &commonv1.SlashCommandAnswer{
			Body: proto.String(""), Shareable: proto.Bool(false),
		},
	}
}

// TestSlashCommandManifestToday reads the manifests services write today.
func TestSlashCommandManifestToday(t *testing.T) {
	// Hive. shareable false must stay: readers take a missing one as true.
	decodeReencode(t,
		`{"$schema":"https://hive.example/schemas/CommandsManifest.json","version":1,"commands":[`+
			`{"name":"roster","description":"Show Hive agent roster summary","usage":"/roster [team or agent]","arg_placeholder":"team or agent","requires_arg":false,"shareable":true,"action":{"kind":"markdown","endpoint":"/v1/commands/roster?q={arg}"}},`+
			`{"name":"teams","description":"Open Hive Teams view","usage":"/teams","requires_arg":false,"shareable":false,"action":{"kind":"navigate","route":"/teams"}}]}`,
		&commonv1.SlashCommandManifest{},
		`{"version":1,"commands":[`+
			`{"name":"roster","description":"Show Hive agent roster summary","usage":"/roster [team or agent]","arg_placeholder":"team or agent","shareable":true,"action":{"kind":"markdown","endpoint":"/v1/commands/roster?q={arg}"}},`+
			`{"name":"teams","description":"Open Hive Teams view","usage":"/teams","shareable":false,"action":{"kind":"navigate","route":"/teams"}}]}`)

	// Nexus writes the action's keys on the command itself, where readers don't
	// look: the command has no action (docs/service-calls.md, "Mismatches found").
	var flat commonv1.SlashCommandManifest
	if err := wire.Unmarshal([]byte(`{"version":1,"commands":[{"name":"machines","kind":"navigate","route":"/machines","description":"Open Nexus machines and hardware overview","usage":"/machines","requires_arg":false,"shareable":false}]}`), &flat); err != nil {
		t.Fatal(err)
	}
	if c := flat.GetCommands()[0]; c.GetName() != "machines" || c.Shareable == nil || c.Action != nil {
		t.Errorf("flat command: %v", c)
	}
}
