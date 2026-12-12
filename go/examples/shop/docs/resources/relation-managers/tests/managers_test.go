// Package tests boots the samples of the Go edition's page "Relation
// managers" (docs/go/resources/relation-managers.md) in Shop's panel.
package tests

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	managers "shop/docs/resources/relation-managers/admin"
	badge "shop/docs/resources/relation-managers/badge"
	shipping "shop/docs/resources/relation-managers/shipping"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestACustomersEditPageListsTheirOrders(t *testing.T) {
	client := serve(t, managers.Customers(), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	staff := client.Create(factories.User.State(factories.Staff))
	customer, err := model.Query[models.Customer]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).
		Get("/admin/customers/"+strconv.FormatInt(customer.ID, 10)+"/edit").
		AssertProp("relationManagers.0.name", "orders").
		AssertProp("relationManagers.0.icon", "shopping-cart")
}

func TestTheSuppliersManagerBoots(t *testing.T) {
	serve(t, managers.Suppliers(), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheShippingAndCountingManagersBoot(t *testing.T) {
	serve(t, customers(shipping.OrdersManager()), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	serve(t, customers(badge.OrdersManager()), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

// serve returns a client of Shop whose panel holds resources alone.
func serve(t *testing.T, resources ...halogen.AnyResource) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(resources...)
		options.Packages = []laravel.Package{react.New(), panel}
	}))
}

// customers returns a resource of the customers that lists manager.
func customers(manager halogen.RelationManagerItem) *halogen.Resource[models.Customer, models.User] {
	return halogen.NewResource[models.Customer, models.User]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		Form(func(c *models.Customer) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
		Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		RelationManagers(manager)
}
