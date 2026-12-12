// Package tests holds the test of the Go edition's page "Keep drafts and
// autosave" (docs/go/forms/drafts-and-autosave.md).
package tests

//#region forms/drafts-and-autosave/4
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAutosaveKeepsTheDescription(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)
	description := "<p>Closed-back, 40 hours a charge.</p>"

	halogentest.ResourceAt("/admin/products").
		Autosave(t, client.ActingAs(&admin).Client, product.Slug, map[string]any{
			"name":        product.Name,
			"slug":        product.Slug,
			"sku":         product.SKU,
			"price":       product.Price.String(),
			"category_id": product.CategoryID,
			"description": description,
		}).
		AssertRedirect("/admin/products/" + product.Slug + "/edit")
	stored, err := model.Query[models.Product]().WhereEq("id", product.ID).First(client.Context())
	if err != nil || stored.Description == nil || *stored.Description != description {
		t.Errorf("the product's description is %v: %v", stored.Description, err)
	}
}

//#endregion forms/drafts-and-autosave/4
