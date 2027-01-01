package samples

import (
	"net/url"
	"strconv"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	dependent "shop/docs/forms/expressions/dependent-options/admin"
	selects "shop/docs/forms/select/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheRegionsFollowTheCountry(t *testing.T) {
	client := serve(t, panels.NewResource[models.Customer]().Policy(allowed[models.Customer]()).WithoutCreatePage().Form(selects.AddressForm).
		Table(func(c *models.Customer) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	browser := client.ActingAs(&staff)
	options := "/admin/customers/fields/region/options?parent="

	if found := browser.GetJSON(options + "Canada").AssertOK().JSON[[]schema.SelectOption](); len(found) != 2 || found[0].Value != "ON" {
		t.Errorf("Canada's regions are %v", found)
	}
	if found := browser.GetJSON(options + "Japan").AssertOK().JSON[[]schema.SelectOption](); len(found) > 0 {
		t.Errorf("Japan's regions are %v", found)
	}

	address := "/admin/customers/" + strconv.FormatInt(customer.ID, 10)
	browser.WithHeader("If-Match", "*").PatchJSON(address, map[string]any{"country": "Canada", "region": "TX"}).AssertUnprocessable().AssertInvalid("region")
	browser.WithHeader("If-Match", "*").PatchJSON(address, map[string]any{"country": "Canada", "region": "ON"})
	client.AssertDatabaseHas("customers", db.Values{"id": customer.ID, "region": "ON"})
}

func TestTheSubcategoriesAreTheParentsOwn(t *testing.T) {
	client := tests.New(t)
	parent := client.Create(factories.Category)
	child := client.Create(factories.Category, func(c *models.Category) { c.ParentID = &parent.ID })
	client.Create(factories.Category)

	options, err := dependent.Subcategories(client.Context(), []string{strconv.FormatInt(parent.ID, 10)})
	if err != nil {
		t.Fatal(err)
	}
	if len(options) != 1 || options[0].Value != strconv.FormatInt(child.ID, 10) {
		t.Errorf("the parent's subcategories are %v", options)
	}
}

func TestTheShippingMethodsFollowTheCountryAndTheWrapping(t *testing.T) {
	client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Form(selects.ShippingMethodForm).Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		}), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	for want, parents := range map[int][]string{
		1: {"Canada", "true"},
		2: {"Canada", "false"},
		3: {"United States", "false"},
	} {
		query := url.Values{"parent[]": parents}.Encode()
		found := browser.GetJSON("/admin/orders/fields/shipping_method/options?" + query).AssertOK().JSON[[]schema.SelectOption]()
		if len(found) != want {
			t.Errorf("the methods for %v are %v", parents, found)
		}
	}
}
