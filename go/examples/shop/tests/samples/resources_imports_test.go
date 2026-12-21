package samples

import (
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	"shop/database/factories"
	options "shop/docs/resources/exports/imports/options"
	relation "shop/docs/resources/exports/imports/relation"
	update "shop/docs/resources/exports/imports/update"
	"shop/models"
)

func TestASuppliersPriceListUpdatesTheProductsAlone(t *testing.T) {
	client := serve(t, update.Products(), shop.Categories(), shop.Tags())
	admin := client.Create(factories.User)
	lamp := client.Create(factories.Product, func(p *models.Product) { p.SKU, p.Stock = "LAMP-3", 3 })
	count, err := model.Query[models.Product]().Count(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	sheet := "Price list;;\nSpring;;\nItem number;Price;Qty\nLAMP-3;1.299,50;\nLAMP-9;10,00;4\n"
	halogentest.Import(client.ActingAs(&admin).Client, "/admin/products", "prices.csv", []byte(sheet), nil)

	updated, err := model.Query[models.Product]().Find(client.Context(), lamp.ID)
	if err != nil {
		t.Fatal(err)
	}
	if updated.Price.Cmp(numeric.MustParse("1299.50")) != 0 || updated.Stock != 3 {
		t.Errorf("the lamp is %s with %d in stock, want 1299.50 with its 3", updated.Price, updated.Stock)
	}
	if after, err := model.Query[models.Product]().Count(client.Context()); err != nil || after != count {
		t.Errorf("the list left %d products, %v, want %d", after, err, count)
	}
}

func TestTheCustomersOfATradeFairTakeItsDiscount(t *testing.T) {
	client := serve(t, options.Customers())
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client
	sheet := []byte("Name,Email,Country\nMai Tran,mai.tran@example.com,Vietnam\n")

	halogentest.ImportWith(t, browser, "/admin/customers", "fair.csv", sheet, nil, options.CustomerImportOptions{Discount: 15})

	mai, err := model.Query[models.Customer]().WhereEq("email", "mai.tran@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if mai.Discount != 15 {
		t.Errorf("Mai takes %d%% off, want 15%%", mai.Discount)
	}
	halogentest.ImportWith(t, browser.WithHeader("Accept", "application/json"), "/admin/customers", "fair.csv", sheet, nil, options.CustomerImportOptions{Discount: 90}).
		AssertInvalid("options.discount")
}

func TestACustomersPageImportsTheirOrders(t *testing.T) {
	serve(t, customers(relation.OrdersManager()), shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}
