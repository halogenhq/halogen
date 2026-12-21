package tests

//#region test-and-deploy/test-resources/3
import (
	"fmt"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnAdminAddsRenamesAndDeletesACustomer(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	browser := client.ActingAs(&admin).Client
	const list = "/admin/customers"
	customers := halogentest.ResourceAt(list)
	const email = "mai@example.com"
	customers.Store(t, browser, map[string]any{
		"name": "Mai Pham", "email": email, "country": "Vietnam",
	}).AssertRedirectContains("/edit")
	mai, err := model.Query[models.Customer]().WhereEq("email", email).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	record := fmt.Sprintf("%s/%d", list, mai.ID)
	input := halogentest.ReadFormPage(t, browser.Get(record+"/edit")).Submitted()
	input["name"] = "Mai Pham Thi"
	customers.Update(t, browser, mai.ID, input).AssertRedirect(record + "/edit")
	client.AssertDatabaseHas("customers", db.Values{"id": mai.ID, "name": "Mai Pham Thi"})

	halogentest.CallAction(browser, record, "delete", nil).AssertRedirect(list)
	client.AssertModelMissing(&mai)
}

//#endregion test-and-deploy/test-resources/3
