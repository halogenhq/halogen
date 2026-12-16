// Package tests holds the test of the Go edition's page "Keep drafts and
// autosave" (docs/go/forms/drafts-and-autosave.md).
package tests

//#region forms/drafts-and-autosave/4
import (
	"testing"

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
	stored := client.Find[models.Product](product.ID)
	if stored.Description == nil || *stored.Description != description {
		t.Errorf("the product's description is %v", stored.Description)
	}
}

//#endregion forms/drafts-and-autosave/4
