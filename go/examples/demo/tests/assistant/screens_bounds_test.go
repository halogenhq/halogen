package assistant_test

import (
	"net/http"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The model says how a chart over a date buckets its records and how far back, which no default guesses.
func TestAChartOverADateNamesItsIntervalAndHowManyBuckets(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	screen := map[string]any{"title": "By week", "parts": []any{
		map[string]any{"type": "chart", "chart": "bar", "resource": "posts", "aggregate": "count", "date": "published_at"},
	}}

	halogentest.ResolveScreen(t, ctx, "admin", "forge", editor, screen).
		AssertFault("parts[0].interval", "A chart over a date takes an `interval`: day, week, month or year.").
		AssertFault("parts[0].last", "A chart over a date takes `last`: how many buckets it covers, up to today's.")
}

// A span of a hundred million days would hold as many buckets, so a screen past its contract reads nothing.
func TestAScreenPastItsBoundsIsRefusedWithEachFaultsPath(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	screen := map[string]any{"title": "Too far", "description": strings.Repeat("d", 501), "parts": []any{
		map[string]any{"type": "chart", "chart": "line", "resource": "posts", "aggregate": "count", "date": "published_at", "interval": "day", "last": 367},
		map[string]any{"type": "stats", "heading": strings.Repeat("h", 121), "stats": []any{
			map[string]any{"label": "Published", "resource": "posts", "aggregate": "count", "date": "published_at", "days": 367},
			map[string]any{"label": "", "resource": "posts", "aggregate": "count", "search": strings.Repeat("s", 1001)},
		}},
		map[string]any{"type": "table", "resource": "posts", "columns": []string{}},
		map[string]any{"type": "text", "text": strings.Repeat("t", 5001)},
	}}

	halogentest.ResolveScreen(t, ctx, "admin", "forge", editor, screen).
		AssertFault("description", "At most 500 characters.").
		AssertFault("parts[0].last", "At most 366.").
		AssertFault("parts[1].heading", "At most 120 characters.").
		AssertFault("parts[1].stats[0].days", "At most 366.").
		AssertFault("parts[1].stats[1].label", "At least 1 character.").
		AssertFault("parts[1].stats[1].search", "At most 1000 characters.").
		AssertFault("parts[2].columns", "At least 1 item.").
		AssertFault("parts[3].text", "At most 5000 characters.")
}

func TestTheAssistantShowsNoScreenPastItsBounds(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Forever", "parts": []any{
			map[string]any{"type": "chart", "chart": "line", "resource": "posts", "aggregate": "count", "date": "published_at", "interval": "day", "last": 100_000_000},
		}}),
		halogentest.TextReply("That's too far back."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Every day since the beginning").
		AssertToolError("show-screen", "").
		AssertText("That's too far back.")
}

// Each of its thirteen parts is valid, so only the whole screen's bounds refuse it.
func TestAScreenThatTheAssistantRefusedIsNeitherSavedNorRead(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	parts := make([]any, 13)
	for i := range parts {
		parts[i] = map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"}}}
	}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Everything", "parts": parts}),
		halogentest.TextReply("That's too much."),
	)
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Everything at once").AssertToolError("show-screen", "")
	call := ""
	for _, part := range answer.Message.Parts {
		if part.Tool != nil && part.Tool.ToolName == "show-screen" {
			call = part.Tool.ToolCallID
		}
	}
	screen := forgeAssistant + "/assistant/conversations/" + answer.Message.Metadata.ConversationID + "/calls/" + call + "/screen"
	source := map[string]any{"conversationId": answer.Message.Metadata.ConversationID, "toolCallId": call}

	tests.AsUser(client, editor).Get(screen + "/0").AssertStatus(http.StatusNotFound)
	tests.AsUser(client, editor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source}).
		AssertStatus(http.StatusNotFound)
}
