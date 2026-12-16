package samples

import (
	"testing"

	"go.laravel.com/db"

	"shop/database/factories"
	"shop/docs/forms/validation/admin"
)

func TestTheLiveSKUIsCheckedWithoutASave(t *testing.T) {
	client := serve(t, admin.Products().Form(admin.LiveSKUForm))
	owner := client.Create(factories.User)
	taken := client.Create(factories.Product)
	check := client.ActingAs(&owner).WithPrecognition().WithHeader("Precognition-Validate-Only", "sku")

	check.PostJSON("/admin/products", map[string]any{"sku": taken.SKU}).AssertUnprocessable().AssertInvalid("sku")
	check.PostJSON("/admin/products", map[string]any{"sku": "SKU-LIVE"}).AssertSuccessfulPrecognition()
	client.AssertDatabaseMissing("products", db.Values{"sku": "SKU-LIVE"})
}
