package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	editable "shop/docs/tables/editable-cells/admin"
	columns "shop/docs/tables/editable-cells/select-column/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func withStatusColumn(_ testing.TB, options *laravel.Options) {
	installTables(options, columns.OrdersTable)
}

func installTables(options *laravel.Options, orders func(*models.Order) *table.Table) {
	products := admin.Products().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name).Searchable(), columns.Category(p))
	})
	panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Form(columns.OrderForm).Table(orders), admin.Customers(), admin.OrderItems(), products, admin.Categories(), admin.Tags())
	options.Packages = []laravel.Package{panel}
}

func TestStatusRestrictions(t *testing.T) {
	for name, column := range map[string]func(*models.Order) *table.SelectColumn{
		"choice": columns.BeforeDispatch,
		"cell":   editable.OrderStatus,
	} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				installTables(options, func(o *models.Order) *table.Table {
					return table.New(table.NewTextColumn(&o.Number).Searchable(), column(o))
				})
			}))
			staff := client.Create(factories.User.State(factories.Staff))
			order := client.Create(factories.Order, func(o *models.Order) {
				if name == "cell" {
					o.Status = models.OrderStatusShipped
					o.ShippedAt = new(client.Now())
				}
			})
			browser := client.ActingAs(&staff).Client.From("/admin/orders")
			record := "/admin/orders/" + order.Number
			if name == "cell" {
				page := browser.Get("/admin/orders?search=" + order.Number).AssertOK()
				halogentest.ReadList(t, page).AssertCellDisabled(order.Number, "status")
				halogentest.UpdateColumn(browser, record, "status", models.OrderStatusPending, nil).AssertForbidden()
			} else {
				halogentest.UpdateColumn(browser, record, "status", models.OrderStatusShipped, nil).AssertUnprocessable().AssertInvalid("status")
			}
		})
	}
}
