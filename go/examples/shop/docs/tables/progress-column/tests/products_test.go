// Package tests checks the cost's bar of the Go edition's page
// "ProgressColumn" (docs/go/tables/progress-column.md).
package tests

//#region tables/progress-column/10
import (
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePriceFillsTheBarOfTheCost(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withCostColumn))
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
		Price:      numeric.MustParse("159.95"),
		Cost:       new(numeric.MustParse("119.95")),
	}
	if err := model.Create(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		Get("/admin/products?search=Aria+Studio").
		AssertProp("records.data.0.cost", "119.95").
		AssertProp("records.data.0.$maxValues.cost", "159.95")
}

//#endregion tables/progress-column/10
