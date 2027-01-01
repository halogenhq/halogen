package samples

import (
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/database/factories"
	tagsinput "shop/docs/forms/tags-input/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// withTagNames serves the products with their tags by name.
func withTagNames(_ testing.TB, options *laravel.Options) {
	products := halogen.For[models.User]().NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{ViewAny: policies.ViewAnyProducts, Create: policies.CreateProduct, Update: policies.UpdateProduct, Delete: policies.DeleteProduct}).
		WithoutCreatePage().
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(tagsinput.TagNamesForm).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products)
	options.Packages = []laravel.Package{panel}
}

func TestARelatedTagsInputCreatesTheTagThatTheStoreLacks(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withTagNames))
	owner := client.Create(factories.User)
	if err := model.Create(client.Context(), &models.Tag{Name: "On sale", Slug: "sale"}); err != nil {
		t.Fatal(err)
	}
	product := client.Create(factories.Product)
	url := "/admin/products/" + product.Slug
	held := func(want ...string) {
		t.Helper()
		names, err := tagsinput.TagNames{}.Load(client.Context(), []*models.Product{&product})
		if err != nil {
			t.Fatal(err)
		}
		if slices.Sort(names[0]); !slices.Equal(names[0], want) {
			t.Errorf("the product holds %v, not %v", names[0], want)
		}
	}

	client.ActingAs(&owner).GetJSON("/admin/products/fields/tag_names/options?search=SAL").AssertOK().
		AssertJSON([]map[string]any{{"value": "On sale", "label": "On sale"}})
	client.ActingAs(&owner).WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"tag_names": []string{"On sale", "Gift idea"}}).
		AssertRedirectContains("/admin/products")
	held("Gift idea", "On sale")
	client.ActingAs(&owner).WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"tag_names": []string{"Gift idea"}}).
		AssertRedirectContains("/admin/products")
	held("Gift idea")
}
