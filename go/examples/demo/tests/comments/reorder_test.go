package comments

import (
	"strings"
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

func TestAnEditorMovesASectionUpTheMenu(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	events := eventtest.New(client)

	halogentest.Move(editor.From("/admin/forge/categories"), "/admin/forge/categories", "opinion", nil, "news").AssertFound()

	sections, err := model.Query[models.Category]().WhereEq("publication_id", 1).WhereNull("parent_id").OrderBy("position").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	var order []string
	for _, section := range sections {
		order = append(order, section.Slug)
	}
	if got := strings.Join(order, ","); got != "opinion,news,tutorials" {
		t.Errorf("the menu reads %s", got)
	}
	// The sections under them keep their positions.
	moved := events.Dispatched[halogen.RecordUpdated]()
	if len(moved) != 3 {
		t.Fatalf("the move dispatched %d updates, not 3", len(moved))
	}
	for _, update := range moved {
		if update.Resource != "categories" || len(update.Changes) != 1 || update.Changes[0].Field != "position" {
			t.Errorf("the move dispatched %+v", update)
		}
	}
}

func TestAMoveTellsTheOpenListsOfEverySectionItPlacedInOneEvent(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Move(editor, "/admin/forge/categories", "opinion", nil, "news").AssertFound()

	told := broadcasts.Named("RecordsChanged")
	if len(told) != 1 {
		t.Fatalf("the move sent %d events, not one", len(told))
	}
	if keys, _ := told[0].Payload()["keys"].([]any); len(keys) != 3 {
		t.Errorf("the event names %v, not the three sections it placed", keys)
	}
}

func TestAReorderNamesEverySectionOnce(t *testing.T) {
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).Table(func(c *models.Category) *table.Table {
		return table.New(table.NewTextColumn(&c.Name)).WithoutPagination().DefaultSort(&c.Position, table.SortDirectionAsc).Reorderable(&c.Position)
	}))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.Reorder(editor, "/fixture/categories").
		AssertUnprocessable().
		AssertInvalid("keys")
	halogentest.Reorder(editor, "/fixture/categories", "news", "news", "releases", "industry", "tutorials", "databases", "web").
		AssertUnprocessable()
}

func TestOnlyTheCommunityTeamSeesTheMenuOrderControl(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleModerator).Get("/admin/forge/categories").AssertOK().AssertProp("resource.table.reorderable", true)
	tests.As(t, client, models.RoleAuthor).Get("/admin/forge/categories").AssertOK().AssertPropMissing("resource.table.reorderable")
}
