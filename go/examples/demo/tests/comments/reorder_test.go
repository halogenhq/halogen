package comments

import (
	"testing"

	"go.laravel.com/broadcasttest"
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
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	events := eventtest.New(client)

	halogentest.Reorder(editor.From("/admin/forge/categories"), "/admin/forge/categories", "releases", "news", "industry", "tutorials", "databases", "web", "opinion").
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

func TestANewOrderTellsTheOpenListsOfEverySectionThatMovedInOneEvent(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Reorder(editor, "/admin/forge/categories", "releases", "news", "industry", "tutorials", "databases", "web", "opinion").
		AssertFound()

	told := broadcasts.Named("RecordsChanged")
	if len(told) != 1 {
		t.Fatalf("the reorder sent %d events, not one", len(told))
	}
	if keys, _ := told[0].Payload()["keys"].([]any); len(keys) != 2 {
		t.Errorf("the event names %v, not the two sections that moved", keys)
	}
}

func TestAReorderNamesEverySectionOnce(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Reorder(editor, "/admin/forge/categories").
		AssertUnprocessable().
		AssertInvalid("keys")
	halogentest.Reorder(editor, "/admin/forge/categories", "news", "news", "releases", "industry", "tutorials", "databases", "web").
		AssertUnprocessable()
}

func TestOnlyEditorsSeeTheMenuOrderControl(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleEditor).Get("/admin/forge/categories").AssertOK().AssertProp("resource.table.reorderable", true)
	tests.As(t, client, models.RoleAuthor).Get("/admin/forge/categories").AssertOK().AssertPropMissing("resource.table.reorderable")
}
