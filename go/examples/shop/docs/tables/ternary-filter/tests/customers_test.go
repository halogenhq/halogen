// Package tests holds the test of the Go edition's page "TernaryFilter"
// (docs/go/tables/ternary-filter.md).
package tests

//#region tables/ternary-filter/6
import (
	"testing"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

func TestTheListFindsTheCustomersWhoNeverOrdered(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	buyer := models.Customer{Name: "Quinn Buyer", Email: "quinn.buyer@example.com", Country: "Canada"}
	browser := models.Customer{Name: "Quinn Browser", Email: "quinn.browser@example.com", Country: "Canada"}
	for _, customer := range []*models.Customer{&buyer, &browser} {
		if err := model.Create(ctx, customer); err != nil {
			t.Fatal(err)
		}
	}
	order := models.Order{
		Number:          "90001",
		Total:           numeric.MustParse("42.00"),
		ShippingCountry: "Canada",
		PlacedAt:        time.Now(),
	}
	if err := model.CreateRelated(ctx, &buyer, "orders", &order); err != nil {
		t.Fatal(err)
	}

	response := client.ActingAs(&staff).Get("/admin/customers?filter[has_orders]=false&search=Quinn")

	halogentest.AssertCanSeeTableRecords(t, response, browser.ID)
	halogentest.AssertCanNotSeeTableRecords(t, response, buyer.ID)
}

//#endregion tables/ternary-filter/6
