package tests

import (
	"context"
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/widgets"

	"shop/admin"
	"shop/database/factories"
	samples "shop/docs/widgets/stats/admin"
	"shop/models"
	"shop/tests"
)

// links is a dashboard's overview of the page's list links.
type links struct{}

func (links) Content(ctx context.Context, _ *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	stats, err := samples.ListLinks(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stats...), nil
}

func TestAStatLeadsToAResourcesListWithItsTabAndFilters(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.Panel().
			Dashboards(halogen.For[models.User]().NewDashboard[struct{}]("links").Title("Links").Widgets(widgets.New(links{}).Eager()))
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))

	overview := halogentest.StatsOverviewData[links](t, client.ActingAs(&staff).Get("/admin/links"))

	for i, want := range []string{
		"/admin/orders?tab=pending",
		"/admin/products?filter%5Bstatus%5D=archived",
		"/admin/products?filter%5Blow_stock%5D=true",
	} {
		if got := requestURI(t, overview.Stats[i].URL); got != want {
			t.Errorf("the %s stat leads to %s, not %s", overview.Stats[i].Label, got, want)
		}
	}
}

// requestURI returns the path and query of link, or "nothing".
func requestURI(t *testing.T, link *string) string {
	t.Helper()
	if link == nil {
		return "nothing"
	}
	parsed, err := url.Parse(*link)
	if err != nil {
		t.Fatal(err)
	}

	return parsed.RequestURI()
}
