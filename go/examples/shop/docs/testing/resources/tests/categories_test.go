package tests

//#region testing/resources/4
import (
	"fmt"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestAnAdminRenamesACategoryInTheList(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	category := client.Create(factories.Category)
	browser := client.ActingAs(&admin).Client
	const list = "/admin/categories"
	browser.Get(fmt.Sprintf("%s?edit=%d", list, category.ID)).AssertOK().
		AssertInertia("Halogen/Resources/Index").
		AssertProp("recordModal.record.name", category.Name)

	saved := halogentest.ResourceAt(list).Update(t, browser.From(list), category.ID,
		map[string]any{"name": "Studio sound", "slug": "studio-sound"}).
		AssertRedirect(list).AssertInertia("Halogen/Resources/Index")
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Category saved")
	client.AssertDatabaseHas("categories", db.Values{"id": category.ID, "slug": "studio-sound"})
}

//#endregion testing/resources/4
