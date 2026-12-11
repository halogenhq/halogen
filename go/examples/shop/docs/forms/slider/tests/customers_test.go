// Package tests holds the test of the Go edition's page "Slider"
// (docs/go/forms/slider.md).
package tests

//#region forms/slider/5
import (
	"net/url"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestDiscountsStopAtThirtyPercent(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	customer, err := model.Query[models.Customer]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	record := "/admin/customers/" + strconv.FormatInt(customer.ID, 10)
	halfOff := url.Values{
		"name":     {customer.Name},
		"email":    {customer.Email},
		"country":  {customer.Country},
		"discount": {"50"},
	}

	client.ActingAs(&staff).
		From(record+"/edit").
		Patch(record, halfOff).
		AssertRedirectBackWithErrors("discount")
	saved, err := model.Find[models.Customer](client.Context(), customer.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Discount != 0 {
		t.Errorf("the customer's discount is %d", saved.Discount)
	}
}

//#endregion forms/slider/5
