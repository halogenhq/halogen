package posts

import (
	"context"
	"net/http"
	"strconv"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// posts is The Forge's posts list.
var posts = halogentest.ResourceAt("/admin/forge/posts")

// staffAt returns a browser of user, from the posts list, which a write
// goes back to, that follows no redirect.
func staffAt(client *laraveltest.Client, user *models.User) *webtest.Client {
	return client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, user)
	}).Client.WithoutRedirects().From("/admin/forge/posts")
}

// newStaff returns a new staff member of role at The Forge.
func newStaff(t *testing.T, client *laraveltest.Client, role models.Role, email string) *models.User {
	t.Helper()
	ctx := client.Context()
	user := models.User{HasEmailAuthentication: true, Name: "Lan Pham", Email: email, Password: "unused", Role: role, Locale: "en", EmailVerifiedAt: new(time.Now())}
	if err := model.Create(ctx, &user); err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &forge, "users", user.ID); err != nil {
		t.Fatal(err)
	}

	return &user
}

// tutorials returns the key of The Forge's Tutorials section.
func tutorials(t *testing.T, client *laraveltest.Client) int64 {
	t.Helper()
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	section, err := model.Query[models.Category]().WhereEq("publication_id", forge.ID).WhereEq("name", "Tutorials").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return section.ID
}

func TestAnEditorsSharedViewAppliesForAnotherEditorWhoCopiesItButCannotChangeIt(t *testing.T) {
	client := tests.New(t)
	editor := newStaff(t, client, models.RoleEditor, "lan@example.test")
	colleague := newStaff(t, client, models.RoleEditor, "khoa@example.test")
	query := "group=stage&filter[category]=" + strconv.FormatInt(tutorials(t, client), 10)

	posts.SaveView(t, staffAt(client, editor), halogentest.View{Name: "The desk's tutorials", Query: query, Shared: true}).
		AssertRedirectContains("/admin/forge/posts")
	list := staffAt(client, colleague).Get("/admin/forge/posts").AssertOK()
	shared := halogentest.SavedView(t, list, "The desk's tutorials")
	if shared.IsOwn || !shared.Shared {
		t.Fatalf("expected the colleague to see the editor's view shared, not theirs: %+v", shared)
	}
	if want := "group=stage&filter%5Bcategory%5D=" + strconv.FormatInt(tutorials(t, client), 10); shared.State.Query != want {
		t.Fatalf("expected the view to keep %s, but it keeps %s", want, shared.State.Query)
	}
	if !halogentest.SavedViews(t, list).CanShare {
		t.Fatal("expected an editor to share their views")
	}

	// The colleague's copy is theirs, with the shared view's state.
	posts.SaveView(t, staffAt(client, colleague), halogentest.View{Name: "My tutorials", Query: query}).
		AssertRedirectContains("/admin/forge/posts")
	copied := halogentest.SavedView(t, staffAt(client, colleague).Get("/admin/forge/posts").AssertOK(), "My tutorials")
	if !copied.IsOwn || copied.Shared || copied.State != shared.State {
		t.Fatalf("expected the colleague's own copy of the shared view, but got %+v", copied)
	}

	posts.UpdateView(t, staffAt(client, colleague), shared.ID, map[string]any{"name": "Mine now"}).AssertNotFound()
	posts.DeleteView(t, staffAt(client, colleague), shared.ID).AssertNotFound()
	halogentest.SavedView(t, staffAt(client, editor).Get("/admin/forge/posts").AssertOK(), "The desk's tutorials")

	// The Anvil's posts list offers neither view, which name a section of
	// The Forge.
	ctx := client.Context()
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &anvil, "users", colleague.ID); err != nil {
		t.Fatal(err)
	}
	theirs := staffAt(client, colleague).Get("/admin/anvil/posts").AssertOK()
	halogentest.AssertSavedViewMissing(t, theirs, "The desk's tutorials")
	halogentest.AssertSavedViewMissing(t, theirs, "My tutorials")
}

func TestAPrivateViewIsItsOwnersAlone(t *testing.T) {
	client := tests.New(t)
	editor := newStaff(t, client, models.RoleEditor, "lan@example.test")
	colleague := newStaff(t, client, models.RoleEditor, "khoa@example.test")

	posts.SaveView(t, staffAt(client, editor), halogentest.View{Name: "My drafts", Query: "filter[stage][]=draft"}).
		AssertRedirectContains("/admin/forge/posts")
	mine := halogentest.SavedView(t, staffAt(client, editor).Get("/admin/forge/posts").AssertOK(), "My drafts")
	halogentest.AssertSavedViewMissing(t, staffAt(client, colleague).Get("/admin/forge/posts").AssertOK(), "My drafts")
	posts.UpdateView(t, staffAt(client, colleague), mine.ID, map[string]any{"shared": true}).AssertNotFound()
	posts.DeleteView(t, staffAt(client, colleague), mine.ID).AssertNotFound()

	// Its owner shares it and deletes it.
	posts.UpdateView(t, staffAt(client, editor), mine.ID, map[string]any{"shared": true}).
		AssertRedirectContains("/admin/forge/posts")
	if !halogentest.SavedView(t, staffAt(client, colleague).Get("/admin/forge/posts").AssertOK(), "My drafts").Shared {
		t.Fatal("expected the colleague to see the view once its owner shares it")
	}
	posts.DeleteView(t, staffAt(client, editor), mine.ID).AssertRedirectContains("/admin/forge/posts")
	halogentest.AssertSavedViewMissing(t, staffAt(client, editor).Get("/admin/forge/posts").AssertOK(), "My drafts")
}

func TestOnlyThePolicysRolesShareTheirViews(t *testing.T) {
	client := tests.New(t)
	author := newStaff(t, client, models.RoleAuthor, "lan@example.test")

	if halogentest.SavedViews(t, staffAt(client, author).Get("/admin/forge/posts").AssertOK()).CanShare {
		t.Fatal("expected an author not to share their views")
	}
	posts.SaveView(t, staffAt(client, author), halogentest.View{Name: "Mine", Shared: true}).AssertStatus(http.StatusForbidden)
	posts.SaveView(t, staffAt(client, author), halogentest.View{Name: "Mine"}).AssertRedirectContains("/admin/forge/posts")
	mine := halogentest.SavedView(t, staffAt(client, author).Get("/admin/forge/posts").AssertOK(), "Mine")
	posts.UpdateView(t, staffAt(client, author), mine.ID, map[string]any{"shared": true}).AssertStatus(http.StatusForbidden)
}

func TestAViewSavedWithAFilterTheTableDroppedAppliesWithoutIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := newStaff(t, client, models.RoleEditor, "lan@example.test")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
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

	kept := halogentest.SavedView(t, staffAt(client, editor).Get("/admin/forge/posts").AssertOK(), "Featured drafts").State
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
	editor := newStaff(t, client, models.RoleEditor, "lan@example.test")

	posts.SaveView(t, staffAt(client, editor), halogentest.View{Name: "Pitches", Query: "filter[stage][]=pitch&page=3", IsDefault: true}).
		AssertRedirectContains("/admin/forge/posts")
	staffAt(client, editor).Get("/admin/forge/posts").
		AssertRedirectContains("/admin/forge/posts?filter%5Bstage%5D%5B%5D=pitch")
	staffAt(client, editor).Get("/admin/forge/posts?page=2").AssertOK()

	// A second default takes the first one's place.
	posts.SaveView(t, staffAt(client, editor), halogentest.View{Name: "Drafts", Query: "filter[stage][]=draft", IsDefault: true}).
		AssertRedirectContains("/admin/forge/posts")
	views := halogentest.SavedViews(t, staffAt(client, editor).Get("/admin/forge/posts?page=1").AssertOK()).Views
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
