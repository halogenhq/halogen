// Package tests holds the tests of the Go edition's page "Build your first
// resource" (docs/go/getting-started/quickstart.md), which run over Shop's
// products resource.
package tests

//#region getting-started/quickstart/7
import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

// TestProductsPassTheSmokeTest lists, creates, edits and deletes products as
// a user whom the policy allows everything.
func TestProductsPassTheSmokeTest(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	// Pass the users whom the policy denies after the create function, such
	// as a member of the staff, once it denies anyone.
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &user, func(ctx context.Context) (*models.Product, error) {
		product, err := factories.Product.Create(ctx)
		return &product, err
	})
}

// TestProductsKeepTheirSchema keeps what an admin sees of the products' form
// and table in testdata/snapshots/products.admin.json.
func TestProductsKeepTheirSchema(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	halogentest.AssertSchemaSnapshot(t, client, "admin", admin.Products(), &user, models.RoleAdmin)
}

//#endregion getting-started/quickstart/7
