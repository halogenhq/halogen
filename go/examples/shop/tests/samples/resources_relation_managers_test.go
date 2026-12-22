package samples

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	managers "shop/docs/resources/relation-managers/admin"
	badge "shop/docs/resources/relation-managers/badge"
	notes "shop/docs/resources/relation-managers/notes/admin"
	phoneorders "shop/docs/resources/relation-managers/phone-orders"
	purchases "shop/docs/resources/relation-managers/purchases"
	shipping "shop/docs/resources/relation-managers/shipping"
	"shop/models"
	"shop/policies"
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
	serve(t, managers.Suppliers(managers.ProductsManager()), shop.Products(), shop.Categories(), shop.Tags())
	serve(t, managers.Suppliers(managers.DeliveriesManager()), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheShippingAndCountingManagersBoot(t *testing.T) {
	serve(t, customers(shipping.OrdersManager()), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	serve(t, customers(badge.OrdersManager()), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheNotesAndPurchasesManagersBoot(t *testing.T) {
	serve(t, notes.Suppliers(), notes.Notes())
	for _, items := range []halogen.RelationManagerItem{purchases.ItemsManager(), purchases.AddingItemsManager()} {
		serve(t, customers(items), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	}
}

func TestThePhoneOrdersManagerBoots(t *testing.T) {
	serve(t, phoneorders.Teammates(), shop.Customers(), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

func customers(manager halogen.RelationManagerItem) *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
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
