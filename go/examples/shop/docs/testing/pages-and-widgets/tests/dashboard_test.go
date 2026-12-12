// Package tests holds the tests of the Go edition's page "Test pages,
// dashboards and widgets" (docs/go/testing/pages-and-widgets.md).
package tests

//#region testing/pages-and-widgets/1
import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin/widgets"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheDashboardCountsTheMonthsOrdersByStatus(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	before := halogentest.ChartData[widgets.OrdersByStatus](t, client.ActingAs(&staff).Get("/admin"))
	client.Create(factories.Order)
	client.Create(factories.Order)
	client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusCancelled })

	home := client.ActingAs(&staff).Get("/admin").
		AssertOK().
		AssertInertia("Halogen/Dashboard").
		AssertProp("dashboard.url", "/admin")
	halogentest.AssertWidgetVisible[widgets.ShopOverview](t, home)
	halogentest.AssertWidgetVisible[widgets.RevenuePerWeek](t, home)

	overview := halogentest.StatsOverviewData[widgets.ShopOverview](t, home)
	if overview.Stats[0].Label != "Revenue" {
		t.Errorf("the overview opens on %s", overview.Stats[0].Label)
	}

	statuses := halogentest.ChartData[widgets.OrdersByStatus](t, home)
	if statuses.Labels[0] != "Pending" {
		t.Errorf("the statuses start with %s", statuses.Labels[0])
	}
	added := make([]float64, len(statuses.Datasets[0].Data))
	for i, count := range statuses.Datasets[0].Data {
		added[i] = count - before.Datasets[0].Data[i]
	}
	if !slices.Equal(added, []float64{2, 0, 0, 0, 1}) {
		t.Errorf("the new orders count as %v by status", added)
	}
}

//#endregion testing/pages-and-widgets/1
