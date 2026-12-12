// Package tests holds the test of the Go edition's page "ColorColumn"
// (docs/go/tables/color-column.md).
package tests

//#region tables/color-column/4
import (
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheListShowsTheColorsAProductComesIn(t *testing.T) {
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
		Colors:     &db.JSON[[]string]{V: []string{"#1f2937", "#f5f5f4"}},
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		Get("/admin/products?search=Aria+Studio").
		AssertProp("records.data.0.colors", []string{"#1f2937", "#f5f5f4"})
}

//#endregion tables/color-column/4
