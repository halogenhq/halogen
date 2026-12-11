// Package tests holds the test of the Go edition's page "TagsInput"
// (docs/go/forms/tags-input.md).
package tests

//#region forms/tags-input/12
import (
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestATagIsOneWord(t *testing.T) {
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
	update := map[string]any{
		"name":    customer.Name,
		"email":   customer.Email,
		"country": customer.Country,
	}

	update["tags"] = []string{"vip", "two words"}
	client.ActingAs(&staff).
		PatchJSON(record, update).
		AssertUnprocessable().
		AssertInvalid("tags.1")

	update["tags"] = []string{"vip", "wholesale"}
	client.ActingAs(&staff).
		PatchJSON(record, update).
		AssertRedirectContains("/edit")
	saved, err := model.Find[models.Customer](client.Context(), customer.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Tags == nil || !slices.Equal(saved.Tags.V, []string{"vip", "wholesale"}) {
		t.Errorf("the customer's tags are %v", saved.Tags)
	}
}

//#endregion forms/tags-input/12
