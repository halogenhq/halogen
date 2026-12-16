// Package tests checks the overdue color of the Go edition's page
// "IconColumn" (docs/go/tables/icon-column.md).
package tests

//#region tables/icon-column/18
import (
	"testing"
	"time"

	"go.laravel.com/laraveltest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnOrderLeftOpenForDaysTurnsRed(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withOverdueStatus))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) {
		o.PlacedAt = client.Now().Add(-72 * time.Hour)
	})

	client.ActingAs(&staff).
		Get("/admin/orders?search="+order.Number).
		AssertProp("records.data.0.$cells.status.color", "danger")
}

//#endregion tables/icon-column/18
