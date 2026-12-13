// Package tables tests the list examples on their own resources.
package tables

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
	checkbox "shop/docs/tables/checkbox-column/admin"
	local "shop/docs/tables/client-side/admin"
	filters "shop/docs/tables/filter-layout/admin"
	groups "shop/docs/tables/grouping/admin"
	rules "shop/docs/tables/query-builder/admin"
	reordering "shop/docs/tables/reordering/admin"
	views "shop/docs/tables/saved-views/admin"
	summaries "shop/docs/tables/summaries/admin"
	text "shop/docs/tables/text-column/admin"
	toggle "shop/docs/tables/toggle-column/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestListDeclarations(t *testing.T) {
	for name, r := range map[string]halogen.AnyResource{
		"text-column/SortCodes":      admin.Products().Table(text.SortCodes),
		"text-column/MatchCodes":     admin.Products().Table(text.MatchCodes),
		"text-column/ShortNote":      admin.Orders().Table(text.ShortNote),
		"text-column/FirstWords":     admin.Orders().Table(text.FirstWords),
		"text-column/ShippingCost":   admin.Orders().Table(text.ShippingCost),
		"text-column/ShippedTo":      admin.Orders().Table(text.ShippedTo),
		"text-column/DeliveryNote":   admin.Orders().Table(text.DeliveryNote),
		"text-column/LowStock":       admin.Products().Table(text.LowStock),
		"text-column/StageIcon":      admin.Orders().Table(text.StageIcon),
		"text-column/Ship":           admin.Orders().Table(text.Ship),
		"text-column/SelectableCode": admin.Products().Table(text.SelectableCode),
		"grouping/category":          admin.Products().Table(groups.ProductsTable),
		"client-side":                reordering.Categories().Table(local.CategoriesTable),
		"summaries/quantity":         admin.OrderItems().Table(summaries.ItemsTable),
		"summaries/shipped":          admin.Orders().Table(summaries.OrdersTable),
		"summaries/units":            admin.OrderItems().Table(func(i *models.OrderItem) *table.Table { return table.New(summaries.Units(i)) }),
		"query-builder/stock": admin.Products().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).Filters(rules.StockRules(p), table.NewQueryBuilder().Name("home").Constraints(rules.Featured(p)))
		}),
		"query-builder/email": admin.Customers().Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Email)).Filters(table.NewQueryBuilder().Constraints(rules.Email(c)))
		}),
		"filter-layout/popover":     admin.Products().Table(filters.ProductsTable),
		"filter-layout/sections":    admin.Products().Table(filters.Inventory),
		"filter-layout/aside":       admin.Orders().Table(filters.OrdersTable),
		"filter-layout/deferred":    admin.Orders().Table(filters.Deferred),
		"filter-layout/columns":     admin.Orders().Table(filters.Responsive),
		"filter-layout/modal":       admin.Orders().Table(filters.Modal),
		"toggle-column/confirmed":   toggle.Products().Table(func(p *models.Product) *table.Table { return table.New(toggle.Confirmed(p)) }),
		"toggle-column/archived":    toggle.Products().Table(func(p *models.Product) *table.Table { return table.New(toggle.Current(p)) }),
		"checkbox-column/confirmed": checkbox.Products().Table(func(p *models.Product) *table.Table { return table.New(checkbox.Confirmed(p)) }),
		"checkbox-column/draft":     checkbox.Products().Table(func(p *models.Product) *table.Table { return table.New(checkbox.Published(p)) }),
	} {
		t.Run(name, func(t *testing.T) {
			if err := r.Boot(); err != nil {
				t.Fatal(err)
			}
		})
	}
}

func TestTheCustomersListCanOptOutOfSavedViews(t *testing.T) {
	halogentest.AssertPanelBoots(t, views.Panel().DatabaseNotifications(admin.Notifications).Resources(admin.Customers().NavigationGroup("").Table(views.CustomersTable)))
}

func TestTheProductCheckboxWritesTheFeaturedFlag(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(checkbox.Products())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) { p.Name = "Cedar reading lamp" })
	const list = "/admin/products"
	record := list + "/" + product.Slug
	browser := client.ActingAs(&owner).Client.From(list).WithoutRedirects()
	halogentest.UpdateColumn(browser, record, "featured", true, nil).AssertFound()
	halogentest.UpdateColumn(client.ActingAs(&staff).Client, record, "featured", false, nil).AssertForbidden()
	browser.Get(list+"?search=Cedar").AssertOK().AssertProp("records.data.0.featured", true)
}
