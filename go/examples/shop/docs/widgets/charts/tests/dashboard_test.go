// Package tests holds the test of the Go edition's page "Chart widgets"
// (docs/go/widgets/charts.md).
package tests

//#region widgets/charts/13
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin/widgets"
	"shop/database/factories"
	"shop/tests"
)

func TestTheRevenueCoversSixteenWeeks(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)

	chart := halogentest.ChartData[widgets.RevenuePerWeek](t, client.ActingAs(&admin).Get("/admin"))

	if len(chart.Labels) != 16 {
		t.Errorf("the revenue covers %d weeks", len(chart.Labels))
	}
}

//#endregion widgets/charts/13
