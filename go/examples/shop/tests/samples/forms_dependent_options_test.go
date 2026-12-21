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
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheRegionsFollowTheCountry(t *testing.T) {
	client := serve(t, dependent.Customers())
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	options := "/admin/customers/fields/region/options?parent="

	if found := browser.GetJSON(options + "Canada").AssertOK().JSON[[]schema.SelectOption](); len(found) != 13 || found[0].Value != "AB" {
		t.Errorf("Canada's regions are %v", found)
	}
	if found := browser.GetJSON(options + "Japan").AssertOK().JSON[[]schema.SelectOption](); len(found) > 0 {
		t.Errorf("Japan's regions are %v", found)
	}

	customer := map[string]any{"name": "Noor Haddad", "email": "noor@example.com", "country": "Canada", "region": "TX"}
	browser.PostJSON("/admin/customers", customer).AssertUnprocessable().AssertInvalid("region")
	customer["region"] = "ON"
	browser.PostJSON("/admin/customers", customer)
	client.AssertDatabaseHas("customers", db.Values{"email": "noor@example.com", "region": "ON"})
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
		Resources(admin.Orders().Form(dependent.ShippingForm).Table(func(o *models.Order) *table.Table {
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
