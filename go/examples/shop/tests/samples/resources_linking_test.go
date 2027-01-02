package samples

import (
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	filtered "shop/docs/resources/labels-and-urls/filtered"
	linking "shop/docs/resources/labels-and-urls/linking/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheLinksLeadToTheirPanelsPages(t *testing.T) {
	orders := shop.Orders()
	warehouse := shop.ForProducts(halogen.NewPanel("warehouse", policies.ViewPanel)).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(orders, shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	admin := shop.Panel()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{admin, warehouse}
	}))
	user := client.Create(factories.User)
	order := client.Create(factories.Order)
	edit, err := linking.InTheWarehouse(client.Context(), orders, warehouse, &order)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasSuffix(edit, "/warehouse/orders/"+order.Number+"/edit") {
		t.Fatalf("the warehouse's link is %s", edit)
	}
	client.ActingAs(&user).Get(edit).AssertOK()

	customer := client.Create(factories.Customer)
	create, err := orders.CreateURLIn(client.Context(), warehouse, func(data *form.FormData[models.Order]) {
		data.Set(&data.Record().CustomerID, customer.ID)
	})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasSuffix(create, "/warehouse/orders/create?fill%5Bcustomer_id%5D="+strconv.FormatInt(customer.ID, 10)) {
		t.Fatalf("the create link is %s", create)
	}
	filled := halogentest.ReadFormPage(t, client.ActingAs(&user).Get(create).AssertOK()).Submitted()
	if filled["customer_id"] != float64(customer.ID) {
		t.Fatalf("the create form starts with the customer %v", filled["customer_id"])
	}
}

func TestACategoryLeadsToItsProducts(t *testing.T) {
	products := shop.Products()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		categories := shop.Categories().Table(func(c *models.Category) *table.Table {
			return filtered.CategoryTable(products)(c).Reorderable(&c.Position)
		})
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(shop.Notifications).
			Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), products, categories, shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	user := client.Create(factories.User)
	product := client.Create(factories.Product)
	page := client.ActingAs(&user).Get("/admin/categories").AssertOK()
	if link := "/admin/products?filter%5Bcategory%5D=" + strconv.FormatInt(product.CategoryID, 10); !strings.Contains(page.Body, link) {
		t.Errorf("no category links to %s", link)
	}
}
