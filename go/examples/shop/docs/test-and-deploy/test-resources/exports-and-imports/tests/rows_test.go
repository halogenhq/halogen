package tests

//#region test-and-deploy/test-resources/exports-and-imports-2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestASignUpSheetAddsItsCustomers(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mapping := map[string]string{"name": "Full name"}

	added, err := halogentest.ImportRow(t, client.Context(), "admin", "", "customers", &staff, [][2]string{
		{"Full name", "Mai Pham"},
		{"Email", "mai@example.com"},
		{"Country", "Vietnam"},
	}, mapping)
	if err != nil {
		t.Fatal(err)
	}
	if added != halogentest.ImportOutcomeImported() {
		t.Errorf("Mai's row is %s", added)
	}

	refused, err := halogentest.ImportRow(t, client.Context(), "admin", "", "customers", &staff, [][2]string{
		{"Full name", "Sam Rivera"},
		{"Email", "not an address"},
		{"Country", "Canada"},
	}, mapping)
	if err != nil {
		t.Fatal(err)
	}
	if want := halogentest.ImportOutcomeFailed("The email field must be a valid email address."); refused != want {
		t.Errorf("Sam's row is %s, want %s", refused, want)
	}
}

//#endregion test-and-deploy/test-resources/exports-and-imports-2
