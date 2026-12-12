// Package tests holds the test of the Go edition's page "QueryFilter"
// (docs/go/tables/query-filter.md).
package tests

//#region tables/query-filter/6
import (
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

func TestLowStockListsTheProductsToReorder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	category, err := model.Query[models.Category]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	short := models.Product{CategoryID: category.ID, Name: "Trail lamp", Slug: "trail-lamp", SKU: "LAMP-3", Price: numeric.MustParse("19.00"), Stock: 3}
	stocked := models.Product{CategoryID: category.ID, Name: "Trail lantern", Slug: "trail-lantern", SKU: "LANT-40", Price: numeric.MustParse("29.00"), Stock: 40}
	for _, product := range []*models.Product{&short, &stocked} {
		if err := model.Create(ctx, product); err != nil {
			t.Fatal(err)
		}
	}

	response := client.ActingAs(&admin).Get("/admin/products?filter[low_stock]=1&search=Trail")

	halogentest.AssertCanSeeTableRecords(t, response, short.Slug)
	halogentest.AssertCanNotSeeTableRecords(t, response, stocked.Slug)
}

//#endregion tables/query-filter/6
