package samples

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	columns "shop/docs/tables/column-basics/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheColumnBasicsTablesBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"toggleable":         admin.Customers().Table(columns.SignupTable),
		"toggleable hidden":  admin.Customers().Table(columns.PhoneTable),
		"policy":             admin.Customers().Table(columns.SpentTable),
		"withheld":           admin.Customers().Table(columns.WithheldPhoneTable),
		"container width":    admin.Customers().Table(columns.CountryTable),
		"vertical alignment": admin.Orders().Table(columns.TopTable),
		"width":              admin.Orders().Table(columns.NumberTable),
		"grow":               admin.Orders().Table(columns.NotesTable),
		"nulls":              admin.Orders().Table(columns.WaitingFirst),
		"card":               admin.Orders().Table(columns.CardTable),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

func TestACellLinksWhereItsColumnSays(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(admin.Notifications).
			Resources(
				admin.Orders().Table(func(o *models.Order) *table.Table {
					return columns.CustomerTable(o).DefaultSort(&o.ID, table.SortDirectionDesc)
				}),
				admin.Customers().Table(func(c *models.Customer) *table.Table {
					return columns.WriteToTable(c).DefaultSort(&c.ID, table.SortDirectionDesc)
				}),
				admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags(),
			)
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	client.Create(factories.Order, func(o *models.Order) { o.CustomerID = customer.ID })
	browser := client.ActingAs(&staff)

	browser.Get("/admin/orders").AssertOK().
		AssertProp("records.data.0.$cells.customer__name.url", "http://example.com/admin/customers/"+strconv.FormatInt(customer.ID, 10)+"/edit")
	browser.Get("/admin/customers").AssertOK().
		AssertProp("records.data.0.$cells.email.url", "mailto:"+customer.Email)
}

func TestACellLinksToNoneOfSeveralRecords(t *testing.T) {
	options := bootstrap.Options()
	orders := admin.Orders().NavigationGroup("").Table(func(o *models.Order) *table.Table {
		return table.New(table.NewRelationshipTextColumn(&o.Items, "quantity").URLToRelated())
	})
	options.Packages = []laravel.Package{admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(orders)}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the items__quantity column can't link to its related record: the items relationship relates several records. Link a column of a relationship to one record, or drop URLToRelated"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}
