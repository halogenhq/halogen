// Package tests holds the test of the Go edition's page "Stats widgets"
// (docs/go/widgets/stats.md).
package tests

//#region widgets/stats/16
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin/widgets"
	"shop/database/factories"
	"shop/tests"
)

func TestTheOverviewOpensOnTheRevenue(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)

	overview := halogentest.StatsOverviewData[widgets.ShopOverview](t, client.ActingAs(&admin).Get("/admin"))

	if overview.Stats[0].Label != "Revenue" {
		t.Errorf("the overview opens on %s", overview.Stats[0].Label)
	}
}

//#endregion widgets/stats/16
