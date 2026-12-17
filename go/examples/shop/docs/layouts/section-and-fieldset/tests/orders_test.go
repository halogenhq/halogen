// Package tests holds the test of the Go edition's page "Section, Fieldset
// and Group" (docs/go/layouts/section-and-fieldset.md).
package tests

//#region layouts/section-and-fieldset/16
import (
	"testing"

	"go.laravel.com/db"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheStatusSavesAlone(t *testing.T) {
	client := tests.New(t, withStatusSection)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	edit := "/admin/orders/" + order.Number + "/edit"
	client.ActingAs(&staff).
		From(edit).
		PatchJSON("/admin/orders/"+order.Number+"?_section=1", map[string]any{"status": models.OrderStatusProcessing}).
		AssertRedirect(edit)
	client.AssertDatabaseHas("orders", db.Values{"id": order.ID, "status": models.OrderStatusProcessing})
}

//#endregion layouts/section-and-fieldset/16
