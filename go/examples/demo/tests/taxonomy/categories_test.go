// Package taxonomy tests the sections and tags of The Forge in Go: the
// sections' names, which only the top-level ones keep to themselves, and
// their accents.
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

func TestTheAccentIsAHexColor(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()

	color := editor.Get("/admin/forge/categories").AssertOK().Prop[map[string]any]("resource.form.components.2")
	// The website theme's accents, which a section picks from.
	if color["component"] != "ColorPicker" || color["name"] != "color" || color["swatches"].([]any)[0] != "#1d4ed8" {
		t.Errorf("the accent's field is %v", color)
	}

	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "Guides", "slug": "guides", "color": "orange"}).
		AssertUnprocessable().
		AssertInvalid("color")
	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "Guides", "slug": "guides", "color": "#f59e0b"}).AssertFound()
	guides, err := model.Query[models.Category]().WhereEq("slug", "guides").First(client.Context())
	if err != nil || guides.Color == nil || *guides.Color != "#f59e0b" {
		t.Errorf("the Guides section's accent is %v, %v", guides.Color, err)
	}
}
