package events

import (
	"context"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// Its posts are saved by a colleague between a save's read and its write.
func contested(slug string) *halogen.Resource[models.Post, models.User] {
	return panels.NewResource[models.Post]().Slug(slug).
		Policy(Policy[models.Post]{Owner: slug, ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		WithoutCreatePage().
		Version(func(p *models.Post) *int64 { return &p.LockVersion }).
		BeforeSave(func(ctx context.Context, post *models.Post) error {
			_, err := db.Table("posts").WhereEq("id", post.ID).Update(ctx, db.Values{"lock_version": 7})
			return err
		})
}

func TestASaveCountsItsVersionFromTheOneThatTheRowHolds(t *testing.T) {
	var handed any
	replaced := contested("replaced").SaveRecordFunc(func(ctx context.Context, post *models.Post, values db.Values) error {
		handed = values["lock_version"]
		delete(values, "lock_version")
		return model.Update(ctx, post, values)
	})
	client := feed(t, contested("posts"), replaced)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	for _, slug := range []string{"posts", "replaced"} {
		if _, err := db.Table("posts").WhereEq("id", 5).Update(client.Context(), db.Values{"lock_version": 3}); err != nil {
			t.Fatal(err)
		}
		halogentest.ResourceAt("/feed/"+slug).Update(t, editor, 5, map[string]any{"title": "Saved in " + slug}).AssertFound()
		if post := client.Find[models.Post](5); post.LockVersion != 8 || post.Title != "Saved in "+slug {
			t.Errorf("%s: the save left %q at version %d, not 8", slug, post.Title, post.LockVersion)
		}
	}
	if handed != int64(4) {
		t.Errorf("the host's save was handed the version %v of type %T, not 4", handed, handed)
	}
}
