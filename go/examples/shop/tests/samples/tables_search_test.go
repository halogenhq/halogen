package samples

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	search "shop/docs/tables/search/admin"
	"shop/models"
	"shop/policies"
)

func TestTheSearchesBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"orders":        admin.Orders().Table(search.OrdersTable),
		"notes":         admin.Orders().Table(search.NotesTable),
		"worded":        admin.Orders().Table(search.WordedTable),
		"email":         admin.Orders().Table(search.FindByEmail),
		"function":      admin.Orders().Table(search.NumberOrNotes),
		"codes":         admin.Products().Table(search.CodesTable),
		"full text":     admin.Products().Table(search.ProductsTable),
		"stored vector": admin.Products().Table(search.StoredProductsTable),
		"contacts":      admin.Customers().Table(search.ContactsTable),
		"emails":        admin.Customers().Table(search.EmailsTable),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

func TestTheOrdersSearchLooksWhereItsTableSays(t *testing.T) {
	for name, c := range map[string]struct {
		table  func(o *models.Order) *table.Table
		search string
		finds  bool
	}{
		"a related record's column": {search.FindByEmail, "linh.tran", true},
		"a phrase of the notes":     {search.NotesTable, "ring+the+blue+bell", true},
		"its words out of order":    {search.NotesTable, "bell+blue", false},
		"the whole number":          {search.NumberOrNotes, "40263", true},
		"a part of the number":      {search.NumberOrNotes, "4026", false},
		"a part of the notes":       {search.NumberOrNotes, "BLUE+bell", true},
	} {
		t.Run(name, func(t *testing.T) {
			client := client(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
				DatabaseNotifications(admin.Notifications).
				Resources(admin.Orders().Table(c.table), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
			staff := client.Create(factories.User.State(factories.Staff))
			customer := client.Create(factories.Customer, func(c *models.Customer) { c.Email = "linh.tran@example.com" })
			order := client.Create(factories.Order, func(o *models.Order) {
				o.Number, o.CustomerID, o.Notes = "40263", customer.ID, new("Please ring the blue bell.")
			})
			list := halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/orders?search="+c.search).AssertOK())
			if c.finds {
				list.AssertCanSeeTableRecords(order.Number)
			} else {
				list.AssertCanNotSeeTableRecords(order.Number)
			}
		})
	}
}

func TestAnEngineSearchNeedsAListedModel(t *testing.T) {
	client := client(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Products().Table(search.EngineTable), admin.Orders(), admin.Customers(), admin.OrderItems(), admin.Categories(), admin.Tags()))
	user := client.Create(factories.User)
	browser := client.ActingAs(&user)
	browser.Get("/admin/products").AssertOK()

	const want = "search: models.Product isn't searchable: list models.Product{} in laravel.Options.Searchable"
	browser.Get("/admin/products?search=aria").AssertInternalServerError().
		AssertReportedWhere(func(err error) bool { return strings.Contains(err.Error(), want) })
}
