package assistant_test

import (
	"encoding/json/v2"
	"net/http"
	"path"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func shownScreen(t *testing.T, answer *halogentest.AssistantAnswer) schema.ScreenView {
	t.Helper()
	for _, part := range answer.Message.Parts {
		if part.Tool != nil && part.Tool.ToolName == "show-screen" && part.Tool.Output != nil && part.Tool.Output.Screen != nil {
			return part.Tool.Output.Screen.Screen
		}
	}
	t.Fatal("the answer shows no screen")

	return schema.ScreenView{}
}

func TestAScreenShowsTheNewsroomsFiguresAsTheEditorSeesThemAndTellsTheModelTheSame(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	screen := map[string]any{"title": "Review desk", "parts": []any{
		map[string]any{"type": "stats", "stats": []any{
			map[string]any{"label": "Reading time", "resource": "posts", "aggregate": "sum", "column": "reading_time"},
			map[string]any{"label": "Published", "resource": "posts", "filters": map[string]any{"published": "1"}, "aggregate": "count"},
		}},
		map[string]any{"type": "chart", "chart": "pie", "resource": "posts", "aggregate": "count", "by": "published"},
		map[string]any{"type": "table", "resource": "posts", "columns": []string{"title", "stage"}, "per_page": 10},
		map[string]any{"type": "text", "text": "Reviewed **daily**."},
	}}
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", screen),
		halogentest.TextReply("Here is the review desk."),
	)

	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me the review desk").
		AssertToolCalled("show-screen").
		AssertText("Here is the review desk.")
	view := shownScreen(t, answer)
	if len(view.Parts) != 4 || view.Parts[3].Type != schema.ScreenPartKindText || view.Parts[3].DataURL != nil {
		t.Fatalf("the screen shows %+v", view.Parts)
	}
	data := func(i int) schema.ScreenPartData {
		t.Helper()
		var part schema.ScreenPartData
		res := tests.AsUser(client, editor).Get(*view.Parts[i].DataURL).AssertOK()
		if err := json.Unmarshal([]byte(res.Body), &part); err != nil {
			t.Fatal(err)
		}
		return part
	}

	posts := model.Query[models.Post]().WhereEq("publication_id", forge.ID)
	reading, err := posts.Sum[int64](ctx, "reading_time")
	if err != nil {
		t.Fatal(err)
	}
	published, err := posts.WhereEq("published", true).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	every, err := posts.Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	stats := data(0).Stats.Stats.Stats
	if len(stats) != 2 || string(stats[0].Value) != strconv.FormatInt(reading, 10) || string(stats[1].Value) != strconv.Itoa(published) {
		t.Errorf("the stats are %+v, not %d minutes and %d posts", stats, reading, published)
	}
	// The editor reads the panel in Vietnamese.
	chart := data(1).Chart.Chart
	if !slices.Equal(chart.Labels, []string{"Có", "Không"}) || !slices.Equal(chart.Datasets[0].Data, []float64{float64(published), float64(every - published)}) {
		t.Errorf("the chart is %v of %v, not %d and %d", chart.Labels, chart.Datasets[0].Data, published, every-published)
	}
	table := data(2).Table.Table
	var names []string
	for _, column := range table.Resource.Table.Columns {
		var name string
		_ = json.Unmarshal(column.Props["name"], &name)
		names = append(names, name)
	}
	if !slices.Equal(names, []string{"title", "stage"}) || view.Parts[2].ListURL == nil {
		t.Errorf("the table shows %v, its list at %v", names, view.Parts[2].ListURL)
	}

	// The step carries the tool's answer as text, so its JSON's quotes come escaped: a path and a figures' key are the
	// answer's alone.
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "figures") && halogentest.StepContains(step, "parts[2]")
	})
}

func TestAScreenPastTheContractIsRefusedAtItsPathBeforeAnyRead(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	figures := []any{}
	for range 7 {
		figures = append(figures, map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"})
	}
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Too much", "parts": []any{map[string]any{"type": "stats", "stats": figures}}}),
		halogentest.TextReply("I'll ask for less."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me everything").
		AssertToolError("show-screen", "").
		AssertText("I'll ask for less.")

	provider.AssertSent(func(step assistant.StepRequest) bool { return halogentest.StepContains(step, "parts[0].stats") })
}

func TestAScreenThatAsksForWhatTheEditorCantReadIsRefusedWithEachFaultsPath(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	screen := map[string]any{"title": "Too much", "parts": []any{
		map[string]any{"type": "chart", "chart": "bar", "resource": "posts", "aggregate": "sum", "column": "title", "date": "published_at", "interval": "week"},
		map[string]any{"type": "chart", "chart": "pie", "resource": "posts", "aggregate": "count", "column": "reading_time", "by": "fee"},
		map[string]any{"type": "table", "resource": "posts", "filters": map[string]any{"nope": "1"}},
		map[string]any{"type": "chart", "chart": "line", "resource": "posts", "aggregate": "count", "date": "reading_time", "interval": "week"},
		map[string]any{"type": "record", "resource": "secrets", "key": "1"},
	}}
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", screen),
		halogentest.TextReply("That screen can't be shown."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me everything").
		AssertToolError("show-screen", "").
		AssertText("That screen can't be shown.")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		for _, path := range []string{"parts[0].column", "parts[1].column", "parts[1].by", "parts[2].filters.nope", "parts[3].date", "parts[4].resource"} {
			if !halogentest.StepContains(step, path) {
				return false
			}
		}
		// fee is kept out of AI: the refusal names it as any unknown column.
		return halogentest.StepContains(step, "These records have no column `fee` that you may read.")
	})
}

// The browser asks for a screen's parts as its output arrives, while the model still writes, from any server: the
// running answer's row holds the screen's call before the model's next step ends.
func TestAScreensPartsLoadWhileItsAnswerGoesOn(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Desk", "parts": []any{
			map[string]any{"type": "table", "resource": "posts", "columns": []string{"title"}, "per_page": 5},
		}}),
		halogentest.TextReply("Here is the desk.").Held(),
	)
	t.Cleanup(provider.Release)
	answered := make(chan *halogentest.AssistantAnswer, 1)
	go func() {
		answered <- halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me the desk")
	}()
	conversation := runningConversation(t, client, editor, provider)
	for deadline := time.Now().Add(10 * time.Second); len(provider.Sent()) < 2; time.Sleep(50 * time.Millisecond) {
		if time.Now().After(deadline) {
			t.Fatal("the model never wrote after the screen")
		}
	}

	// A request waits for the run to end, so the row says what another server reads meanwhile.
	messages, err := admin.Conversations.Messages(db.Concurrent(client.Context()), conversation, 10)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.ContainsFunc(messages, func(message assistant.StoredMessage) bool {
		return message.Status == "running" && strings.Contains(string(message.Steps), `"call-1-0"`)
	}) {
		t.Fatal("the running answer's row holds no screen's call while the model writes")
	}
	provider.Release()
	<-answered
	tests.AsUser(client, editor).Get("/admin/forge/assistant/conversations/" + conversation + "/calls/call-1-0/screen/0").AssertOK()
}

func TestAScreensTableComesInAPageSizeThatItsListOffers(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Desk", "parts": []any{
			map[string]any{"type": "table", "resource": "posts", "columns": []string{"title", "stage"}, "per_page": 7},
		}}),
		halogentest.TextReply("Here is the desk."),
	)

	view := shownScreen(t, halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me the desk").AssertToolCalled("show-screen"))
	if len(view.Parts) != 1 || view.Parts[0].DataURL == nil {
		t.Fatalf("the screen shows %+v", view.Parts)
	}
	var part schema.ScreenPartData
	if err := json.Unmarshal([]byte(tests.AsUser(client, editor).Get(*view.Parts[0].DataURL).AssertOK().Body), &part); err != nil {
		t.Fatal(err)
	}
	if part.Table == nil || part.Table.Table.Query.PerPage == nil ||
		!slices.Contains(part.Table.Table.Resource.Table.PaginationPageOptions, *part.Table.Table.Query.PerPage) {
		t.Errorf("a page of 7 comes as %+v", part.Table)
	}
}

func TestAChartByARelationNamesItsGroupsByTheSectionsThatTheViewerMaySee(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	screen := map[string]any{"title": "By section", "parts": []any{
		map[string]any{"type": "chart", "chart": "bar", "resource": "posts", "aggregate": "count", "by": "category"},
	}}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", screen),
		halogentest.TextReply("Here are the sections."),
	)
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Posts by section?").
		AssertToolCalled("show-screen")
	view := shownScreen(t, answer)
	var part schema.ScreenPartData
	res := tests.AsUser(client, editor).Get(*view.Parts[0].DataURL).AssertOK()
	if err := json.Unmarshal([]byte(res.Body), &part); err != nil {
		t.Fatal(err)
	}
	chart := part.Chart.Chart
	for i, label := range chart.Labels {
		section, err := model.Query[models.Category]().WhereEq("publication_id", forge.ID).WhereEq("name", label).First(ctx)
		if err != nil {
			continue // "Other": the posts without a section.
		}
		posts, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereEq("category_id", section.ID).Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		if chart.Datasets[0].Data[i] != float64(posts) {
			t.Errorf("%s counts %v posts, not %d", label, chart.Datasets[0].Data[i], posts)
		}
	}
	if len(chart.Labels) == 0 {
		t.Fatal("the chart has no section")
	}

	// A contributor reads no section, so their names stay out of the screen.
	contributor := tests.Staff(t, ctx, models.RoleContributor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", screen),
		halogentest.TextReply("That screen can't be shown."),
	)
	halogentest.NewAssistant(t, client, forgeAssistant, contributor).Send("Posts by section?").
		AssertToolError("show-screen", "")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "parts[0].by")
	})
}

func shownCall(t *testing.T, answer *halogentest.AssistantAnswer) string {
	t.Helper()
	for _, part := range answer.Message.Parts {
		if part.Tool != nil && part.Tool.ToolName == "show-screen" {
			return part.Tool.ToolCallID
		}
	}
	t.Fatal("the answer shows no screen")

	return ""
}

func TestAScreensPartsAreTheirConversationsOwnersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, colleague := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Posts", "parts": []any{
			map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"}}},
		}}),
		halogentest.TextReply("Done"),
	)
	view := shownScreen(t, halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Count the posts").AssertText("Done"))

	tests.AsUser(client, colleague).Get(*view.Parts[0].DataURL).AssertStatus(http.StatusNotFound)
	tests.AsUser(client, colleague).Get(*view.URL).AssertStatus(http.StatusNotFound)
	tests.AsUser(client, editor).Get(*view.Parts[0].DataURL).AssertOK()
	if !strings.HasSuffix(*view.Parts[0].DataURL, "/screen/0") {
		t.Errorf("the part's data is at %s", *view.Parts[0].DataURL)
	}
}

func TestAContributorCountsHisOwnPostsInAnEditorsSharedScreen(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, contributor := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleContributor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Posts", "parts": []any{
			map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"}}},
		}}),
		halogentest.TextReply("Done"),
	)
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Count the posts").AssertText("Done")
	call := ""
	for _, part := range answer.Message.Parts {
		if part.Tool != nil && part.Tool.ToolName == "show-screen" {
			call = part.Tool.ToolCallID
		}
	}
	source := map[string]any{"conversationId": answer.Message.Metadata.ConversationID, "toolCallId": call}

	tests.AsUser(client, contributor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source}).
		AssertStatus(http.StatusNotFound)
	saved := tests.AsUser(client, editor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source, "shared": true}).
		AssertStatus(http.StatusFound)
	screen := saved.Header.Get("Location")
	count := func(user *models.User) string {
		t.Helper()
		var part schema.ScreenPartData
		if err := json.Unmarshal([]byte(tests.AsUser(client, user).Get(screen+"/0").AssertOK().Body), &part); err != nil {
			t.Fatal(err)
		}
		return string(part.Stats.Stats.Stats[0].Value)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	every, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	own, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereEq("user_id", contributor.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if got := count(editor); got != strconv.Itoa(every) {
		t.Errorf("the editor counts %s posts, not %d", got, every)
	}
	if got := count(contributor); got != strconv.Itoa(own) {
		t.Errorf("the contributor counts %s posts, not his own %d", got, own)
	}

	tests.AsUser(client, contributor).PatchJSON(screen, map[string]any{"title": "Mine"}).AssertStatus(http.StatusForbidden)
	tests.AsUser(client, contributor).PatchJSON(screen, map[string]any{"shared": true}).AssertStatus(http.StatusForbidden)
	tests.AsUser(client, contributor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"copy": path.Base(screen)}).
		AssertStatus(http.StatusFound)
}

func TestAnEditorWhoMayNoLongerShareWithdrawsHerSharedScreenAndChangesNothingThatTheTeamSees(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Desk", "parts": []any{map[string]any{"type": "text", "text": "The desk."}}}),
		halogentest.TextReply("Done"),
	)
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("The desk").AssertText("Done")
	source := map[string]any{"conversationId": answer.Message.Metadata.ConversationID, "toolCallId": shownCall(t, answer)}
	screen := tests.AsUser(client, editor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source, "shared": true}).
		AssertStatus(http.StatusFound).Header.Get("Location")
	if _, err := db.Table("users").WhereEq("id", editor.ID).Update(ctx, db.Values{"role": models.RoleAuthor}); err != nil {
		t.Fatal(err)
	}
	editor.Role = models.RoleAuthor

	for _, change := range []map[string]any{{"title": "Read this first"}, {"pinned": true}} {
		tests.AsUser(client, editor).PatchJSON(screen, change).AssertStatus(http.StatusForbidden)
	}
	tests.AsUser(client, editor).WithoutRedirects().PatchJSON(screen, map[string]any{"shared": false}).AssertStatus(http.StatusSeeOther)
	tests.AsUser(client, editor).WithoutRedirects().PatchJSON(screen, map[string]any{"title": "My desk", "pinned": true}).AssertStatus(http.StatusSeeOther)
}

func TestAScreenThatAnEditorSharesAndPinsShowsInTheNewsroomsSidebar(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, contributor := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleContributor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Desk", "parts": []any{map[string]any{"type": "text", "text": "The desk."}}}),
		halogentest.TextReply("Done"),
		halogentest.CallReply("show-screen", map[string]any{"title": "Notes", "parts": []any{map[string]any{"type": "text", "text": "Mine."}}}),
		halogentest.TextReply("Done"),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)
	save := func(answer *halogentest.AssistantAnswer, shared bool) {
		t.Helper()
		for _, part := range answer.Message.Parts {
			if part.Tool != nil && part.Tool.ToolName == "show-screen" {
				source := map[string]any{"conversationId": answer.Message.Metadata.ConversationID, "toolCallId": part.Tool.ToolCallID}
				tests.AsUser(client, editor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source, "shared": shared, "pinned": true}).
					AssertStatus(http.StatusFound)
			}
		}
	}
	save(staff.Send("The desk").AssertText("Done"), true)
	save(staff.Send("My notes").AssertText("Done"), false)

	pinned := func(user *models.User) []string {
		t.Helper()
		var titles []string
		for _, group := range tests.AsUser(client, user).Get(forgeAssistant).AssertOK().Prop[[]schema.NavigationGroup]("panel.navigation") {
			for _, item := range group.Items {
				// The label follows the user's language, which is Vietnamese for the editor.
				if strings.HasSuffix(item.URL, "/screens") {
					for _, child := range item.Children {
						titles = append(titles, child.Label)
					}
					return titles
				}
			}
		}
		t.Fatal("the sidebar has no Screens")

		return nil
	}
	// The seed's shared screen may be pinned beside them.
	if got := pinned(editor); !slices.Contains(got, "Desk") || !slices.Contains(got, "Notes") {
		t.Errorf("the editor's sidebar pins %v", got)
	}
	if got := pinned(contributor); !slices.Contains(got, "Desk") || slices.Contains(got, "Notes") {
		t.Errorf("the contributor's sidebar pins %v, not the shared Desk alone", got)
	}
}

func TestAScreenShowsAWidgetThatTheAssistantOffersAndRefusesAnyOther(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Weeks", "parts": []any{
			map[string]any{"type": "widget", "widget": "posts-per-week"},
		}}),
		halogentest.TextReply("Done"),
		halogentest.CallReply("show-screen", map[string]any{"title": "Others", "parts": []any{
			map[string]any{"type": "widget", "widget": "writer-fees"},
			map[string]any{"type": "widget", "widget": "posts-per-week", "filters": map[string]any{"mine": true}},
		}}),
		halogentest.TextReply("Not those."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)

	view := shownScreen(t, staff.Send("Posts per week").AssertText("Done"))
	if part := view.Parts[0]; part.Component == nil || *part.Component != "ChartWidget" || part.DataURL == nil {
		t.Fatalf("the widget shows as %+v", part)
	}
	var data schema.ScreenPartData
	if err := json.Unmarshal([]byte(tests.AsUser(client, editor).Get(*view.Parts[0].DataURL).AssertOK().Body), &data); err != nil {
		t.Fatal(err)
	}
	var chart schema.Chart
	if data.Widget == nil || json.Unmarshal(data.Widget.Data, &chart) != nil || len(chart.Labels) == 0 {
		t.Errorf("the widget's data is %+v", data)
	}

	staff.Send("Fees and mine").AssertToolError("show-screen", "").AssertText("Not those.")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "parts[0].widget") && halogentest.StepContains(step, "parts[1].filters")
	})
}

func TestAScreensRulesHoldForEachViewerWithoutAConversation(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, viewer := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleViewer)
	parts := make([]any, 13)
	for i := range parts {
		parts[i] = map[string]any{"type": "text", "text": "A line."}
	}
	halogentest.ResolveScreen(t, ctx, "admin", "forge", editor, map[string]any{"title": "Long", "parts": parts}).
		AssertFault("parts", "At most 12 items.")

	fees := map[string]any{"title": "Fees", "parts": []any{
		map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Fees", "resource": "posts", "aggregate": "sum", "column": "fee"}}},
		map[string]any{"type": "chart", "chart": "bar", "resource": "posts", "aggregate": "count", "date": "published_at", "interval": "week", "last": 8},
	}}
	noFee := "These records have no column `fee` that you may read. The columns are `id`, `title`, `slug`, `stage`, `category_id`, `published`, `published_at`, `expires_on`, `featured`, `reading_time`, `submitted_at`, `comments_enabled`, `cover`, `created_at`."
	halogentest.ResolveScreen(t, ctx, "admin", "forge", editor, fees).
		AssertFault("parts[0].stats[0].column", noFee)
	// The list shows a viewer no column that only an editor sets.
	halogentest.ResolveScreen(t, ctx, "admin", "forge", viewer, fees).
		AssertFault("parts[0].stats[0].column", strings.Replace(noFee, "`featured`, ", "", 1))
	// An admin's posts show the fees, which fn ai() keeps from a screen all the same.
	halogentest.ResolveScreen(t, ctx, "admin", "forge", tests.Staff(t, ctx, models.RoleAdmin), fees).
		AssertFault("parts[0].stats[0].column", noFee)
	halogentest.ResolveScreen(t, ctx, "admin", "forge", editor, map[string]any{"title": "Weeks", "parts": fees["parts"].([]any)[1:]}).
		AssertResolved().
		AssertScreen(func(parts []schema.ScreenPartView) bool {
			return len(parts) == 1 && parts[0].Type == schema.ScreenPartKindChart && parts[0].DataURL != nil
		})
}

func TestTheScreensRoutesRefuseARequestFromAnotherSiteAndKeepToTheirTenant(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Posts", "parts": []any{
			map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"}}},
		}}),
		halogentest.TextReply("Done"),
	)
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Count the posts").AssertText("Done")
	conversation, call := answer.Message.Metadata.ConversationID, ""
	for _, part := range answer.Message.Parts {
		if part.Tool != nil && part.Tool.ToolName == "show-screen" {
			call = part.Tool.ToolCallID
		}
	}
	source := map[string]any{"conversationId": conversation, "toolCallId": call}
	foreign := tests.AsUser(client, editor).WithHeader("Sec-Fetch-Site", "cross-site")

	foreign.PostJSON(forgeAssistant+"/screens", map[string]any{"source": source}).AssertStatus(http.StatusForbidden)
	screen := tests.AsUser(client, editor).WithoutRedirects().PostJSON(forgeAssistant+"/screens", map[string]any{"source": source}).
		AssertStatus(http.StatusFound).Header.Get("Location")
	id := path.Base(screen)
	foreign.PatchJSON(forgeAssistant+"/screens/"+id, map[string]any{"title": "Renamed elsewhere"}).AssertStatus(http.StatusForbidden)
	foreign.DeleteJSON(forgeAssistant+"/screens/"+id, nil).AssertStatus(http.StatusForbidden)
	tests.AsUser(client, editor).Get(forgeAssistant + "/screens/" + id + "/0").AssertOK()

	anvil := "/admin/anvil"
	elsewhere := tests.AsUser(client, editor)
	elsewhere.Get(anvil + "/screens/" + id).AssertStatus(http.StatusNotFound)
	elsewhere.Get(anvil + "/screens/" + id + "/0").AssertStatus(http.StatusNotFound)
	elsewhere.PatchJSON(anvil+"/screens/"+id, map[string]any{"title": "Moved"}).AssertStatus(http.StatusNotFound)
	elsewhere.DeleteJSON(anvil+"/screens/"+id, nil).AssertStatus(http.StatusNotFound)
	elsewhere.WithoutRedirects().PostJSON(anvil+"/screens", map[string]any{"copy": id}).AssertStatus(http.StatusNotFound)
	elsewhere.WithoutRedirects().PostJSON(anvil+"/screens", map[string]any{"source": source}).AssertStatus(http.StatusNotFound)
	elsewhere.Get(anvil + "/assistant/conversations/" + conversation + "/calls/" + call + "/screen/0").AssertStatus(http.StatusNotFound)
	elsewhere.Get(anvil + "/screens").AssertOK().AssertDontSee(id)
}
