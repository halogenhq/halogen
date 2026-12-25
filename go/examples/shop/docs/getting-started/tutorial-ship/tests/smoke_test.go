package tests

import (
	"context"
	"testing"

	"go.laravel.com/factory"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/getting-started/tutorial/admin"
)

//#region getting-started/tutorial-ship/tests-2

func create[M any](f *factory.Factory[M]) func(context.Context) (*M, error) {
	return func(ctx context.Context) (*M, error) {
		record, err := f.Create(ctx)
		return &record, err
	}
}

func TestResourceSmoke(t *testing.T) {
	client := New(t)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertResourceSmoke(t, client, "admin", admin.Products(), &owner, create(factories.Product), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Categories(), &owner, create(factories.Category), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Customers(), &owner, create(factories.Customer), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Orders(), &owner, create(factories.Order), &staff)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.OrderItems(), &owner, create(factories.OrderItem))
}

//#endregion getting-started/tutorial-ship/tests-2
