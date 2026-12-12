// Package tests holds the test of the Go edition's page "Field basics"
// (docs/go/forms/field-basics.md).
package tests

//#region forms/field-basics/32
import (
	"net/url"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestAProductNeedsASKU(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	category, err := model.Query[models.Category]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		WithHeader("Accept", "application/json").
		Post("/admin/products", url.Values{
			"name":        {"Aria headphones"},
			"slug":        {"aria-headphones"},
			"price":       {"129.00"},
			"category_id": {strconv.FormatInt(category.ID, 10)},
		}).
		AssertUnprocessable().
		AssertInvalid("sku")
}

//#endregion forms/field-basics/32
