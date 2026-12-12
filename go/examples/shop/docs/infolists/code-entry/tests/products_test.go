// Package tests holds the test of the Go edition's page "CodeEntry"
// (docs/go/infolists/code-entry.md).
package tests

//#region infolists/code-entry/2
import (
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAProductShowsItsStructuredData(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category, err := model.Query[models.Category]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product := models.Product{
		CategoryID:     category.ID,
		Name:           "Aria Studio",
		Slug:           "aria-studio",
		SKU:            "ARIA-STUDIO",
		Price:          numeric.MustParse("199.00"),
		StructuredData: new("{}"),
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		Get("/admin/products/aria-studio").
		ReloadOnly("lazyEntries.search-engines").
		AssertProp("lazyEntries.search-engines.values.structured_data", "{}")
}

//#endregion infolists/code-entry/2
