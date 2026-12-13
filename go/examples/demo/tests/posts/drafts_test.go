package posts

import (
	"fmt"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// fillDrafts gives the first staff member of role as many unpublished
// posts at The Forge as a writer keeps.
func fillDrafts(t *testing.T, client *laraveltest.Client, role models.Role) {
	t.Helper()
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	drafts, err := model.Query[models.Post]().WhereEq("user_id", user.ID).WhereEq("published", false).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	for i := drafts; i < admin.MaxDrafts; i++ {
		post := models.Post{PublicationID: forge.ID, UserID: user.ID, Title: fmt.Sprintf("Pitch %d of %s", i, role)}
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}
}

func TestAWriterStartsNoPostPastTheirDraftsWhereAnEditorDoes(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	fillDrafts(t, client, models.RoleAuthor)
	refused := actAs(client.Client.NewBrowser(), "author").From("/admin/forge/posts/create").
		PostJSON("/admin/forge/posts", map[string]any{"title": "One too many"})
	halogentest.AssertNotified(t, refused, schema.StatusDanger,
		fmt.Sprintf("You have %d drafts. Publish or delete one before starting another.", admin.MaxDrafts))
	client.AssertDatabaseMissing("posts", db.Values{"title": "One too many"})

	// The cap holds writers alone: an editor's drafts are the magazine's own.
	fillDrafts(t, client, models.RoleEditor)
	actAs(client.Client.NewBrowser(), "editor").WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "One more"}).AssertFound()
	client.AssertDatabaseHas("posts", db.Values{"title": "One more"})
}
