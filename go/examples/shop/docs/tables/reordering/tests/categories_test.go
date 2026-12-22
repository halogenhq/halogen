// Package tests holds the test of the page "Reordering"
// (docs/tables/reordering.md).
package tests

//#region tables/reordering/test
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminMovesTheSecondCategoryUp(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	categories, err := model.Query[models.Category]().OrderBy("position").Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	categories[0], categories[1] = categories[1], categories[0]
	keys := make([]any, len(categories))
	for i, category := range categories {
		keys[i] = category.ID
	}
	browser := client.ActingAs(&admin).Client.WithoutRedirects()

	halogentest.Reorder(browser.From("/admin/categories"), "/admin/categories", keys...).AssertFound()

	browser.Get("/admin/categories").AssertOK().AssertProp("records.data.0.name", categories[0].Name)
}

//#endregion tables/reordering/test
