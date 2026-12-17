package staff_test

import (
	"encoding/json/v2"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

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
		res := client.ActingAs(editor).Get(*view.Parts[i].DataURL).AssertOK()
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
	chart := data(1).Chart.Chart
	if !slices.Equal(chart.Labels, []string{"Yes", "No"}) || !slices.Equal(chart.Datasets[0].Data, []float64{float64(published), float64(every - published)}) {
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

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, `"figures"`) && halogentest.StepContains(step, `"label":"Reading time"`) &&
			halogentest.StepContains(step, `"path":"parts[2]"`)
	})
}

func TestAScreenThatAsksForWhatTheEditorCantReadIsRefusedWithEachFaultsPath(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	figures := []any{}
	for range 7 {
		figures = append(figures, map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"})
	}
	screen := map[string]any{"title": "Too much", "parts": []any{
		map[string]any{"type": "stats", "stats": figures},
		map[string]any{"type": "chart", "chart": "bar", "resource": "posts", "aggregate": "sum", "column": "title", "date": "published_at", "interval": "week"},
		map[string]any{"type": "chart", "chart": "pie", "resource": "posts", "aggregate": "count", "column": "reading_time", "by": "fee"},
		map[string]any{"type": "table", "resource": "posts", "per_page": 7, "filters": map[string]any{"nope": "1"}},
		map[string]any{"type": "chart", "chart": "line", "resource": "posts", "aggregate": "count", "date": "reading_time", "interval": "week"},
		map[string]any{"type": "record", "resource": "secrets", "key": "1"},
	}}
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", screen),
		halogentest.TextReply("That screen can't be shown."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Show me everything").
		AssertToolError("show-screen").
		AssertText("That screen can't be shown.")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		for _, path := range []string{"parts[0].stats", "parts[1].column", "parts[2].column", "parts[2].by", "parts[3].filters.nope", "parts[3].per_page", "parts[4].date", "parts[5].resource"} {
			if !halogentest.StepContains(step, `"path":"`+path+`"`) {
				return false
			}
		}
		// fee is kept out of fn ai(): the refusal names it as any unknown column.
		return halogentest.StepContains(step, "These records have no column `fee` that you may read.")
	})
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
	res := client.ActingAs(editor).Get(*view.Parts[0].DataURL).AssertOK()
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
		AssertToolError("show-screen")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, `"path":"parts[0].by"`)
	})
}

func TestAScreensPartsAreTheirConversationsOwnersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, colleague := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("show-screen", map[string]any{"title": "Posts", "parts": []any{
			map[string]any{"type": "stats", "stats": []any{map[string]any{"label": "Posts", "resource": "posts", "aggregate": "count"}}},
		}}),
		halogentest.TextReply("Done."),
	)
	view := shownScreen(t, halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Count the posts").AssertText("Done."))

	client.ActingAs(colleague).Get(*view.Parts[0].DataURL).AssertStatus(http.StatusNotFound)
	client.ActingAs(colleague).Get(*view.URL).AssertStatus(http.StatusNotFound)
	client.ActingAs(editor).Get(*view.Parts[0].DataURL).AssertOK()
	if !strings.HasSuffix(*view.Parts[0].DataURL, "/screen/0") {
		t.Errorf("the part's data is at %s", *view.Parts[0].DataURL)
	}
}
