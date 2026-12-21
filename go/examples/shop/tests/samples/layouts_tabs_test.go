package samples

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	tabs "shop/docs/forms/sections/tabs/admin"
	"shop/models"
	"shop/policies"
)

func TestTheVerticalTabsBoot(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Products().Form(tabs.VerticalTabsForm).Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name))
	}))
}

func TestOnlyAdminsSeeTheOrderTotals(t *testing.T) {
	client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Form(tabs.AdminTotalsForm), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.ReadFormPage(t, client.ActingAs(&owner).Get("/admin/orders/create").AssertOK()).
		AssertFormFieldExists("number").
		AssertFormFieldExists("total")
	halogentest.ReadFormPage(t, client.ActingAs(&staff).Get("/admin/orders/create").AssertOK()).
		AssertFormFieldExists("number").
		AssertFormFieldDoesNotExist("total")
}
