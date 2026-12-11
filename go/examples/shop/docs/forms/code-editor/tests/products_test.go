// Package tests holds the test of the Go edition's page "CodeEditor"
// (docs/go/forms/code-editor.md).
package tests

//#region forms/code-editor/4
import (
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestStructuredDataIsJSON(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		PatchJSON("/admin/products/"+product.Slug, map[string]any{
			"name":            product.Name,
			"slug":            product.Slug,
			"sku":             product.SKU,
			"price":           product.Price.String(),
			"category_id":     product.CategoryID,
			"structured_data": "{ unclosed",
		}).
		AssertUnprocessable().
		AssertInvalid("structured_data")
}

//#endregion forms/code-editor/4
