package samples

import (
	"context"
	"errors"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/database/factories"
	checkboxlist "shop/docs/forms/checkbox-list/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// withTagSlugs serves the products to the whole team with their tags by slug, whose save fails after it writes for a
// product named "Fragile".
func withTagSlugs(_ testing.TB, options *laravel.Options) {
	anyone := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	each := func(*models.Product) auth.Ability[models.User] { return anyone() }
	products := halogen.For[models.User]().NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{ViewAny: anyone, Create: anyone, Update: each, Delete: each}).
		WithoutCreatePage().
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(checkboxlist.TagSlugsForm).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }).
		AfterSave(func(_ context.Context, product *models.Product) error {
			if product.Name == "Fragile" {
				return errors.New("the packing desk is closed")
			}
			return nil
		})
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(products)
	options.Packages = []laravel.Package{panel}
}

func TestARelatedCheckboxListOffersTheRecordsOptionsAndKeepsTheSaveToThem(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withTagSlugs))
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	for _, tag := range []db.Values{{"name": "Gift", "slug": "gift"}, {"name": "On sale", "slug": "sale"}} {
		if err := db.Table("tags").Insert(client.Context(), tag); err != nil {
			t.Fatal(err)
		}
	}
	product := client.Create(factories.Product)
	held := func() []string {
		tags, err := db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](client.Context(), "tag_id")
		if err != nil {
			t.Fatal(err)
		}
		slugs, err := db.Table("tags").WhereIn("id", tags).Pluck[string](client.Context(), "slug")
		if err != nil {
			t.Fatal(err)
		}
		slices.Sort(slugs)
		return slugs
	}
	options := func(user *models.User) schema.CheckboxListOptions {
		return client.ActingAs(user).GetJSON("/admin/products/fields/tag_slugs/options?record=" + product.Slug).
			AssertOK().JSON[schema.CheckboxListOptions]()
	}
	save := func(name string, slugs ...string) *webtest.Response {
		return client.ActingAs(&staff).WithHeader("If-Match", "*").PatchJSON("/admin/products/"+product.Slug, map[string]any{"name": name, "tag_slugs": slugs})
	}

	if got := options(&staff); len(got.Options) != 2 || !slices.Equal(got.DisabledOptions, []string{"sale"}) {
		t.Errorf("the staff member is offered %+v", got)
	}
	if got := options(&owner); len(got.DisabledOptions) != 0 {
		t.Errorf("the owner may not label %v", got.DisabledOptions)
	}
	save("Headphones", "sale").AssertUnprocessable().AssertInvalidMessage("tag_slugs", "The selected tag slugs is invalid.")
	save("Headphones", "gift", "unknown").AssertUnprocessable().AssertInvalid("tag_slugs")
	save("Headphones", "gift").AssertRedirectContains("/admin/products")
	if got := held(); !slices.Equal(got, []string{"gift"}) {
		t.Errorf("the product holds %v", got)
	}
	save("Fragile")
	if got := held(); !slices.Equal(got, []string{"gift"}) {
		t.Errorf("a save that failed after its tags left %v", got)
	}
	client.AssertDatabaseHas("products", db.Values{"id": product.ID, "name": "Headphones"})
}
