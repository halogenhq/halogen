package posts

import (
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

var posts = halogentest.ResourceAt("/admin/forge/posts")

func TestAViewSavedWithAFilterTheTableDroppedAppliesWithoutIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Hire(t, ctx, models.RoleEditor, "lan@example.test")
	editorAt := tests.AsUser(client, editor).WithoutRedirects().From("/admin/forge/posts")
	forge := tests.Forge(t, ctx)
	// A view from before the table dropped its featured filter, its sort by
	// views and its views column.
	view := models.SavedView{
		UserID:   editor.ID,
		Panel:    "/admin/" + strconv.FormatInt(forge.ID, 10),
		Resource: "posts",
		Name:     "Featured drafts",
		State: db.NewJSON(schema.TableState{
			Query: "filter[featured]=1&filter[stage][]=draft&sort=-views&page=4",
			Layout: &schema.TableLayout{
				ColumnVisibility: map[string]bool{"views": false, "expires_on": false, "title": false},
				ColumnOrder:      []string{"views", "title"},
				Pinned:           []string{},
				ColumnSizing:     map[string]int64{"views": 120, "title": 4000},
				Density:          schema.TableDensityComfortable,
			},
		}),
	}
	if err := model.Create(ctx, &view); err != nil {
		t.Fatal(err)
	}

	kept := halogentest.SavedView(t, editorAt.Get("/admin/forge/posts").AssertOK(), "Featured drafts").State
	if kept.Query != "filter%5Bstage%5D%5B%5D=draft" {
		t.Fatalf("expected the view to keep its stage filter alone, but it keeps %s", kept.Query)
	}
	layout := kept.Layout
	if layout == nil || len(layout.ColumnVisibility) != 1 || layout.ColumnVisibility["expires_on"] ||
		len(layout.ColumnOrder) != 1 || layout.ColumnOrder[0] != "title" || layout.ColumnSizing["title"] != 960 || len(layout.ColumnSizing) != 1 {
		t.Fatalf("expected the view's layout to keep the table's columns alone, but it is %+v", layout)
	}
}

func TestAnEditorsDefaultViewOpensTheListWithoutAQuery(t *testing.T) {
	client := tests.New(t)
	editor := tests.Hire(t, client.Context(), models.RoleEditor, "lan@example.test")
	editorAt := tests.AsUser(client, editor).WithoutRedirects().From("/admin/forge/posts")

	posts.SaveView(t, editorAt, halogentest.View{Name: "Pitches", Query: "filter[stage][]=pitch&page=3", IsDefault: true}).
		AssertRedirectContains("/admin/forge/posts")
	editorAt.Get("/admin/forge/posts").
		AssertRedirectContains("/admin/forge/posts?filter%5Bstage%5D%5B%5D=pitch")
	editorAt.Get("/admin/forge/posts?page=2").AssertOK()

	// A second default takes the first one's place.
	posts.SaveView(t, editorAt, halogentest.View{Name: "Drafts", Query: "filter[stage][]=draft", IsDefault: true}).
		AssertRedirectContains("/admin/forge/posts")
	views := halogentest.SavedViews(t, editorAt.Get("/admin/forge/posts?page=1").AssertOK()).Views
	defaults := 0
	for _, view := range views {
		if view.IsDefault {
			defaults++
		}
	}
	if defaults != 1 {
		t.Fatalf("expected one default view, but %d are", defaults)
	}
}
