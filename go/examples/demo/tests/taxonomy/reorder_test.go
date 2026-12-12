package taxonomy

import (
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestAnEditorMovesASectionUpTheMenu(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()
	events := eventtest.New(client)

	editor.From("/admin/forge/categories").
		PostJSON("/admin/forge/categories/reorderings", map[string]any{"keys": []string{"releases", "news", "industry", "tutorials", "databases", "web", "opinion"}}).
		AssertFound()

	sections, err := model.Query[models.Category]().WhereEq("publication_id", 1).OrderBy("position").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	var order []string
	for _, section := range sections {
		order = append(order, section.Slug)
	}
	if got := order[0] + "," + order[1] + "," + order[2]; got != "releases,news,industry" {
		t.Errorf("the menu starts with %s", got)
	}
	// Only the two sections that moved changed, each as a write of its
	// position.
	moved := events.Dispatched[halogen.RecordUpdated]()
	if len(moved) != 2 {
		t.Fatalf("the reorder dispatched %d updates, not 2", len(moved))
	}
	for _, update := range moved {
		if update.Resource != "categories" || len(update.Changes) != 1 || update.Changes[0].Field != "position" {
			t.Errorf("the reorder dispatched %+v", update)
		}
	}
}

func TestAReorderNamesEverySectionOnce(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()

	editor.PostJSON("/admin/forge/categories/reorderings", map[string]any{"keys": []string{}}).
		AssertUnprocessable().
		AssertInvalid("keys")
	editor.PostJSON("/admin/forge/categories/reorderings", map[string]any{"keys": []string{"news", "news", "releases", "industry", "tutorials", "databases", "web"}}).
		AssertUnprocessable()
}
