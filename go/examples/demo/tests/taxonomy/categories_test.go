// Package taxonomy tests the sections and tags of The Forge in Go where the
// Go edition alone shows them.
package taxonomy

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestANameIsUniqueAmongTheTopLevelSections(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()

	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "News", "slug": "more-news"}).
		AssertUnprocessable().
		AssertInvalidMessage("name", "A top-level category already has this name.")

	// Releases is a subsection of News, whose name a top-level section may take.
	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "Releases", "slug": "all-releases"}).AssertFound()
	created, err := model.Query[models.Category]().WhereEq("slug", "all-releases").WhereNull("parent_id").Exists(client.Context())
	if err != nil || !created {
		t.Errorf("the top-level Releases is created %v, %v", created, err)
	}
}
