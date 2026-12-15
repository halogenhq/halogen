// Package tests holds the test of the Go edition's page "DateFilter"
// (docs/go/tables/date-filter.md).
package tests

//#region tables/date-filter/6
import (
	"testing"
	"time"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheListKeepsTheOrdersOfASpan(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	order := client.Create(factories.Order, func(o *models.Order) {
		o.PlacedAt = time.Date(2026, time.November, 20, 15, 0, 0, 0, time.UTC)
	})

	for span, count := range map[string]int{"2026-11-01..2026-11-30": 1, "2026-12-01..": 0} {
		response := client.ActingAs(&admin).Get("/admin/orders?filter[placed_at]=" + span + "&search=" + order.Number)

		halogentest.ReadList(t, response).AssertCountTableRecords(count)
	}
}

//#endregion tables/date-filter/6
