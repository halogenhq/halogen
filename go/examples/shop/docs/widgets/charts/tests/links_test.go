package tests

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/admin"
	"shop/database/factories"
	samples "shop/docs/widgets/charts/admin"
	"shop/models"
	"shop/tests"
)

type filters = widgets.Context[models.User, struct{}]

type ordersPlaced struct{}

func (ordersPlaced) Content(ctx context.Context, c *filters) (*widgets.Chart, error) {
	return samples.OrdersPlaced(ctx, c)
}

type productsByStatus struct{}

func (productsByStatus) Content(ctx context.Context, c *filters) (*widgets.Chart, error) {
	return samples.ProductsByStatus(ctx, c)
}

type waitingOrders struct{}

func (waitingOrders) Content(context.Context, *filters) (*widgets.Chart, error) {
	return samples.WaitingOrders(), nil
}

func TestAChartsValuesLeadToTheirRecords(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.Panel().
			Dashboards(halogen.For[models.User]().NewDashboard[struct{}]("links").Title("Links").
				Widgets(widgets.New(ordersPlaced{}), widgets.New(productsByStatus{}), widgets.New(waitingOrders{})))
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	page := client.ActingAs(&staff).Get("/admin/links").AssertOK()

	placed := halogentest.ChartData[ordersPlaced](t, page)
	first := placed.Labels[0]
	leadsTo(t, placed, 14, "/admin/orders?filter%5Bplaced_at%5D="+first+".."+first)
	leadsTo(t, halogentest.ChartData[productsByStatus](t, page), len(models.ProductStatuses), "/admin/products?filter%5Bstatus%5D="+string(models.ProductStatuses[0]))
	waiting := halogentest.ChartData[waitingOrders](t, page)
	leadsTo(t, waiting, 2, "/admin/orders?tab=pending")
	if lost := waiting.Datasets[0].URLs[1]; lost != nil {
		t.Errorf("the lost orders, which have no list, lead to %s", *lost)
	}
}

func leadsTo(t *testing.T, chart schema.Chart, values int, want string) {
	t.Helper()
	urls := chart.Datasets[0].URLs
	if len(urls) != values || urls[0] == nil || !strings.HasSuffix(*urls[0], want) {
		t.Errorf("the first of %d values leads to %v, not %s", values, urls, want)
	}
}
