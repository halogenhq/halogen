// Package tests holds the test of the Go edition's page "Toggle"
// (docs/go/forms/toggle.md).
package tests

//#region forms/toggle/8
import (
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestAdminsFeatureAProduct(t *testing.T) {
	client := tests.New(t)
	admin, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	product, err := model.Query[models.Product]().WhereEq("featured", false).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&admin).
		PatchJSON("/admin/products/"+product.Slug, map[string]any{
			"name":        product.Name,
			"slug":        product.Slug,
			"sku":         product.SKU,
			"price":       product.Price.String(),
			"category_id": product.CategoryID,
			"featured":    true,
		}).
		AssertRedirect("/admin/products/" + product.Slug + "/edit")
	product, err = model.Find[models.Product](client.Context(), product.ID)
	if err != nil {
		t.Fatal(err)
	}
	if !product.Featured {
		t.Error("the product isn't featured")
	}
}

//#endregion forms/toggle/8
