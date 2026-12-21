package tests

//#region test-and-deploy/test-resources/exports-and-imports-3
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestASignUpSheetIsImported(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	sheet := "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n"

	browser := client.ActingAs(&staff).From("/admin/customers").Client
	halogentest.Import(browser, "/admin/customers", "sign-ups.csv", []byte(sheet), map[string]string{"name": "Full name"}).
		AssertRedirect("/admin/customers")
	mai, err := model.Query[models.Customer]().WhereEq("email", "mai@example.com").First(client.Context())
	if err != nil {
		t.Fatalf("Mai isn't imported: %v", err)
	}
	if mai.Country != "Vietnam" {
		t.Errorf("Mai lives in %q, want Vietnam", mai.Country)
	}
}

//#endregion test-and-deploy/test-resources/exports-and-imports-3
