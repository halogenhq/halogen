// Package tests holds the tests of the Go edition's page "Smoke-test every
// resource" (docs/go/testing/smoke-tests.md).
package tests

//#region testing/smoke-tests/1
import (
	"context"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAdminsRunTheOrdersThatStaffNeverDelete(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	order := func(ctx context.Context) (*models.Order, error) {
		order, err := factories.Order.Create(ctx)
		return &order, err
	}
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Orders(), &manager, order, &staff)
}

func TestAdminsKeepTheProductsThatStaffRead(t *testing.T) {
	client := tests.New(t)
	manager := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := func(ctx context.Context) (*models.Product, error) {
		product, err := factories.Product.Create(ctx)
		return &product, err
	}
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &manager, product, &staff)
}

//#endregion testing/smoke-tests/1
