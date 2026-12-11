// Package tests holds the test of the Go edition's page "KeyValue"
// (docs/go/forms/key-value.md).
package tests

//#region forms/key-value/4
import (
	"maps"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestSpecificationsAreSaved(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	specifications := map[string]string{"Battery": "30 hours", "Weight": "250 g"}

	client.ActingAs(&admin).
		PatchJSON("/admin/products/"+product.Slug, map[string]any{
			"name":           product.Name,
			"slug":           product.Slug,
			"sku":            product.SKU,
			"price":          product.Price.String(),
			"category_id":    product.CategoryID,
			"specifications": specifications,
		}).
		AssertRedirectContains("/edit")
	saved, err := model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Specifications == nil || !maps.Equal(saved.Specifications.V, specifications) {
		t.Errorf("the product's specifications are %v", saved.Specifications)
	}
}

//#endregion forms/key-value/4
