// Package tests holds the test of the Go edition's page "IconEntry"
// (docs/go/infolists/icon-entry.md).
package tests

//#region infolists/icon-entry/12
import (
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAProductShowsWhetherItIsFeatured(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category, err := model.Query[models.Category]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product := models.Product{
		CategoryID: category.ID,
		Name:       "Aria Studio",
		Slug:       "aria-studio",
		SKU:        "ARIA-STUDIO",
		Price:      numeric.MustParse("199.00"),
		Featured:   true,
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.ReadInfolist(t, client.ActingAs(&admin).Get("/admin/products/aria-studio")).
		AssertInfolistEntryState("featured", true)
}

//#endregion infolists/icon-entry/12
