package samples

import (
	"context"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	search "shop/docs/tables/search/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheSearchesBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"orders":        admin.Orders().Table(search.OrdersTable),
		"notes":         admin.Orders().Table(search.NotesTable),
		"worded":        admin.Orders().Table(search.WordedTable),
		"email":         admin.Orders().Table(search.FindByEmail),
		"country":       admin.Orders().Table(search.FindByCountry),
		"quick":         admin.Orders().Table(search.QuickTable),
		"on blur":       admin.Orders().Table(search.PatientTable),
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
			client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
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

// A listing is a product whose search engine reads its SKU, which the list shows to an admin alone.
type listing struct {
	ID       int64  `json:"id"`
	Name     string `json:"name" search:"text"`
	SKU      string `json:"sku" db:"sku" search:"text"`
	Featured bool   `json:"featured"`
}

func (listing) TableName() string { return "products" }

func listingResource() *halogen.Resource[listing, models.User] {
	each := func(*listing) auth.Ability[models.User] { return policies.ViewAnyProducts() }
	return panels.NewResource[listing]().
		Policy(halogen.Policy[listing, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Export:  policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  each,
			Delete:  each,
		}).
		WithoutCreatePage().
		Form(func(l *listing) *form.Form { return form.New(form.NewTextInput(&l.Name).Required()) }).
		Table(func(l *listing) *table.Table {
			return table.New(
				table.NewTextColumn(&l.Name).Searchable(),
				table.NewTextColumn(&l.SKU).Searchable().VisibleFor(policies.ViewProductCost),
			).SearchMode(schema.SearchModeEngine)
		}).
		Export(func(*listing) *export.Exporter { return export.New() }).
		ToolbarActions(action.NewExportAction(), action.NewDeleteBulkAction())
}

func listings(t *testing.T, resource *halogen.Resource[listing, models.User], searchable ...any) *laraveltest.Client {
	t.Helper()
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(resource)}
		options.Searchable = searchable
	}))
}

func TestAnEngineSearchTellsNothingOfAColumnThatTheUserMayNotSee(t *testing.T) {
	client := listings(t, listingResource(), listing{})
	product := client.Create(factories.Product, func(p *models.Product) { p.Name, p.SKU = "Walnut desk", "ZQ-7781" })
	admin, staff := client.Create(factories.User), client.Create(factories.User.State(factories.Staff))
	key := strconv.FormatInt(product.ID, 10)

	for name, c := range map[string]struct {
		user   *models.User
		search string
		finds  bool
	}{
		"an admin by the SKU":    {&admin, "ZQ-7781", true},
		"the staff by the SKU":   {&staff, "ZQ-7781", false},
		"the staff by the name":  {&staff, "walnut", true},
		"the staff by both":      {&staff, "walnut+ZQ-7781", false},
		"the staff by a part":    {&staff, "7781", false},
		"an admin by its prefix": {&admin, "ZQ-77", true},
	} {
		t.Run(name, func(t *testing.T) {
			browser := client.ActingAs(c.user)
			list := halogentest.ReadList(t, browser.Get("/admin/listings?search="+c.search).AssertOK())
			rows := halogentest.ExportRows(t, browser.Client, "/admin/listings", halogentest.ExportChoice{Query: "search=" + c.search})
			if c.finds {
				list.AssertCanSeeTableRecords(key)
			} else {
				list.AssertCanNotSeeTableRecords(key)
			}
			if found := len(rows) == 2; found != c.finds {
				t.Errorf("the export holds %q", rows)
			}
		})
	}

	// A run on every record that the search matches reaches none of what the list hides.
	all := map[string]any{"all": true, "input": map[string]any{}}
	run := "/admin/listings/bulk-actions/delete?search=ZQ-7781"
	client.ActingAs(&staff).From("/admin/listings").PostJSON(run, all)
	client.AssertDatabaseHas("products", db.Values{"id": product.ID})
	client.ActingAs(&admin).From("/admin/listings").PostJSON(run, all)
	client.AssertDatabaseMissing("products", db.Values{"id": product.ID})
}

func TestAnEngineSearchNeedsAListedModel(t *testing.T) {
	client := listings(t, listingResource())
	user := client.Create(factories.User)
	browser := client.ActingAs(&user)
	browser.Get("/admin/listings").AssertOK()

	const want = "search: samples.listing isn't searchable: list samples.listing{} in laravel.Options.Searchable"
	browser.Get("/admin/listings?search=aria").AssertInternalServerError().
		AssertReportedWhere(func(err error) bool { return strings.Contains(err.Error(), want) })
}

func TestTheEngineNarrowsTheUsersListExportAndSelection(t *testing.T) {
	resource := listingResource().QueryFunc(func(_ context.Context, query *model.Builder[listing], user *models.User) *model.Builder[listing] {
		return query.WhereEq("featured", user.Role == models.RoleAdmin)
	})
	client := listings(t, resource, listing{})
	admin := client.Create(factories.User)
	product := func(name string, featured bool) models.Product {
		return client.Create(factories.Product, func(p *models.Product) { p.Name, p.Featured = name, featured })
	}
	own := product("Walnut desk", true)
	other := product("Walnut bench", false)
	missed := product("Oak desk", true)

	browser := client.ActingAs(&admin)
	const query = "search=walnut"
	list := halogentest.ReadList(t, browser.Get("/admin/listings?"+query).AssertOK().AssertProp("resource.table.searchMode", "engine"))
	list.AssertCountTableRecords(1).AssertCanSeeTableRecords(own.ID).AssertCanNotSeeTableRecords(other.ID, missed.ID)
	rows := halogentest.ExportRows(t, browser.Client, "/admin/listings", halogentest.ExportChoice{Query: query})
	if len(rows) != 2 || !slices.Contains(rows[1], own.Name) {
		t.Errorf("want only the featured walnut desk in the export, got %q", rows)
	}

	browser.From("/admin/listings").PostJSON("/admin/listings/bulk-actions/delete?"+query, map[string]any{"all": true, "input": map[string]any{}})
	client.AssertDatabaseMissing("products", db.Values{"id": own.ID})
	client.AssertDatabaseHas("products", db.Values{"id": other.ID})
	client.AssertDatabaseHas("products", db.Values{"id": missed.ID})
}
