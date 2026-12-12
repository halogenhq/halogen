// Package tests holds the tests of the Go edition's page "Test exports and
// imports" (docs/go/testing/exports-and-imports.md).
package tests

//#region testing/exports-and-imports/1
import (
	"slices"
	"testing"

	"go.laravel.com/factory"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePendingOrdersExportAlone(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	shipped := client.Create(factories.Order.State(func(_ *factory.Faker, order *models.Order) {
		order.Status = models.OrderStatusShipped
	}))
	browser := client.ActingAs(&staff).Client

	// The seed's orders wait on the tab too, so the search keeps this one.
	rows := halogentest.ExportRows(t, browser, "/admin/orders", halogentest.ExportChoice{
		Query: "tab=pending&search=" + pending.Number,
	})
	if len(rows) != 2 || !slices.Contains(rows[1], "#"+pending.Number) {
		t.Fatalf("the file holds %q, want the header and order #%s", rows, pending.Number)
	}

	rows = halogentest.ExportRows(t, browser, "/admin/orders", halogentest.ExportChoice{
		Columns: []string{"number"},
		Keys:    []string{shipped.Number},
	})
	if want := []string{"#" + shipped.Number}; len(rows) != 2 || !slices.Equal(rows[1], want) {
		t.Errorf("the file holds %q, want the header and %q", rows, want)
	}
}

//#endregion testing/exports-and-imports/1
