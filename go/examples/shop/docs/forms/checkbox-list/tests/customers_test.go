// Package tests holds the test of the Go edition's page "CheckboxList"
// (docs/go/forms/checkbox-list.md).
package tests

//#region forms/checkbox-list/11
import (
	"slices"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestCustomersChooseTheirNewsletters(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).
		PostJSON("/admin/customers", map[string]any{
			"name":        "Ada Lovelace",
			"email":       "ada@example.com",
			"country":     "United Kingdom",
			"newsletters": []string{"offers"},
		}).
		AssertRedirectContains("/edit")
	customer, err := model.Query[models.Customer]().WhereEq("email", "ada@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if customer.Newsletters == nil || !slices.Equal(customer.Newsletters.V, []models.Newsletter{models.NewsletterOffers}) {
		t.Errorf("the customer's newsletters are %v", customer.Newsletters)
	}
}

//#endregion forms/checkbox-list/11
