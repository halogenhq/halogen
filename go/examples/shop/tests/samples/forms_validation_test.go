package samples

import (
	"context"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/table"

	"shop/database/factories"
	"shop/docs/forms/validation/admin"
	"shop/models"
)

func TestTheLiveSKUIsCheckedWithoutASave(t *testing.T) {
	products := panels.NewResource[models.Product]().
		Policy(allowed[models.Product]()).
		Form(admin.LiveSKUForm).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.SKU)) }).
		// The form leaves out columns that a product needs.
		CreateRecordFunc(func(_ context.Context, product *models.Product) (*models.Product, error) { return product, nil })
	client := serve(t, products)
	owner := client.Create(factories.User)
	taken := client.Create(factories.Product)
	check := client.ActingAs(&owner).WithPrecognition().WithHeader("Precognition-Validate-Only", "sku")

	check.PostJSON("/admin/products", map[string]any{"sku": taken.SKU}).AssertUnprocessable().AssertInvalid("sku")
	check.PostJSON("/admin/products", map[string]any{"sku": "SKU-LIVE"}).AssertSuccessfulPrecognition()
	client.AssertDatabaseMissing("products", db.Values{"sku": "SKU-LIVE"})
}
