package comments

import (
	"slices"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestANameIsUniqueAmongTheTopLevelSections(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "News", "slug": "more-news"}).
		AssertUnprocessable().
		AssertInvalidMessage("name", "Chuyên mục khác đã dùng tên này")

	// Releases is a subsection of News, whose name a top-level section may take.
	editor.PostJSON("/admin/forge/categories", map[string]any{"name": "Releases", "slug": "all-releases"}).AssertFound()
	created, err := model.Query[models.Category]().WhereEq("slug", "all-releases").WhereNull("parent_id").Exists(client.Context())
	if err != nil || !created {
		t.Errorf("the top-level Releases is created %v, %v", created, err)
	}
}

func TestTheAccentIsAHexColor(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	color := editor.Get("/admin/forge/categories").AssertOK().Prop[map[string]any]("resource.form.components.3")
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

func category(t *testing.T, client *laraveltest.Client, slug string) models.Category {
	t.Helper()
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	found, err := model.Query[models.Category]().WhereEq("publication_id", forge.ID).WhereEq("slug", slug).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func TestTheParentIsAnotherSectionInTheTreeWithoutTheOneBeingEdited(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	news := category(t, client, "news")

	for _, parent := range []int64{news.ID, 424242} {
		editor.PatchJSON("/admin/forge/categories/news", map[string]any{"name": "News", "slug": "news", "parent_id": parent}).
			AssertUnprocessable().
			AssertInvalid("parent_id")
	}
	if news := category(t, client, "news"); news.ParentID != nil {
		t.Errorf("News moved under %d", *news.ParentID)
	}

	parent := editor.Get("/admin/forge/categories").AssertOK().Prop[map[string]any]("resource.form.components.2")
	if parent["component"] != "TreeSelect" || parent["name"] != "parent_id" || parent["relationship"].(map[string]any)["ignoreRecord"] != true {
		t.Errorf("the parent's field is %v", parent)
	}
	options := editor.GetJSON("/admin/forge/categories/fields/parent_id/options?record=news").AssertOK().JSON[[]map[string]any]()
	for _, option := range options {
		if option["label"] == "News" {
			t.Errorf("the tree offers News as its own parent: %v", options)
		}
	}
	if len(options) == 0 {
		t.Error("the tree offers no section")
	}
}

func TestASectionNeverNestsUnderASectionOfItsOwn(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	releases, opinion := category(t, client, "releases"), category(t, client, "opinion")
	editor.PatchJSON("/admin/forge/categories/industry", map[string]any{"name": "Industry", "slug": "industry", "parent_id": releases.ID}).AssertFound()
	industry := category(t, client, "industry")

	// The server refuses a crafted save that names a section under the one
	// it moves, however deep, which would close a loop out of the tree.
	for _, below := range []int64{releases.ID, industry.ID} {
		editor.PatchJSON("/admin/forge/categories/news", map[string]any{"name": "News", "slug": "news", "parent_id": below}).
			AssertUnprocessable().
			AssertInvalid("parent_id")
	}
	if news := category(t, client, "news"); news.ParentID != nil {
		t.Errorf("News moved under %d", *news.ParentID)
	}

	// A section moves under any other, and one under it moves out from
	// under it.
	editor.PatchJSON("/admin/forge/categories/news", map[string]any{"name": "News", "slug": "news", "parent_id": opinion.ID}).AssertFound()
	editor.PatchJSON("/admin/forge/categories/industry", map[string]any{"name": "Industry", "slug": "industry", "parent_id": nil}).AssertFound()
	if news := category(t, client, "news"); news.ParentID == nil || *news.ParentID != opinion.ID {
		t.Errorf("News sits under %v, not Opinion", news.ParentID)
	}
	if industry := category(t, client, "industry"); industry.ParentID != nil {
		t.Errorf("Industry sits under %d, not at the top", *industry.ParentID)
	}
}

func TestTheSectionsListSendsEverySectionForTheBrowserToSortAndSearch(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	sections, err := model.Query[models.Category]().WhereEq("publication_id", forge.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	list := editor.Get("/admin/forge/categories?per_page=10&search=Opinion&search_columns%5Bslug%5D=opinion").AssertOK().
		AssertProp("resource.table.clientSide", true).
		AssertProp("query.perPage", float64(1000))
	halogentest.ReadList(t, list).AssertCountTableRecords(sections)
}

func TestTheSectionsAccentIsASwatchThatADesignerCopies(t *testing.T) {
	client := tests.New(t)
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge/categories").AssertOK()

	columns := page.Prop[[]map[string]any]("resource.table.columns")
	at := slices.IndexFunc(columns, func(column map[string]any) bool { return column["name"] == "color" })
	if at < 0 {
		t.Fatal("the list has no accent column")
	}
	accent := columns[at]
	if accent["component"] != "ColorColumn" || accent["label"] != "Màu nhấn" || accent["copyable"] != true {
		t.Errorf("the accent's column is %v", accent)
	}
}

func TestARenamedSectionTakesASlugOfItsNewNameInTheBrowser(t *testing.T) {
	client := tests.New(t)
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge/categories").AssertOK()

	page.AssertProp("resource.form.components.1.hint", "Tạo từ tên").
		AssertProp("resource.form.components.1.hintActions.0.label", "Tạo từ tên").
		AssertProp("resource.form.components.1.hintActions.0.transform", map[string]any{"type": "set", "field": "slug", "from": "name", "using": "slug"})
}
