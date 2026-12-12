// Package tests holds the test of the Go edition's page "KeyValueEntry"
// (docs/go/infolists/key-value-entry.md).
package tests

//#region infolists/key-value-entry/5
import (
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAProductShowsItsSpecifications(t *testing.T) {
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
		Specifications: &db.JSON[map[string]string]{V: map[string]string{"Weight": "250 g"}},
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.ReadInfolist(t, client.ActingAs(&admin).Get("/admin/products/aria-studio")).
		AssertInfolistEntryState("specifications", map[string]string{"Weight": "250 g"})
}

//#endregion infolists/key-value-entry/5
