// Package tests checks the table widgets in docs/widgets/dashboards.md.
package tests

import (
	"context"
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/widgets"

	"shop/admin"
	"shop/database/factories"
	samples "shop/docs/widgets/dashboards/widgets"
	"shop/models"
	"shop/tests"
)

// latest shows the five orders placed last.
type latest struct{}

func (latest) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
	return samples.Latest(), nil
}

// large shows the orders of 500 dollars or more.
type large struct{}

func (large) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
	return samples.LargeOrders(), nil
}

// last shows five orders without a search.
type last struct{}

func (last) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Order], error) {
	return samples.Last(), nil
}

// serve returns a client of Shop whose panel has a packing dashboard, at
// /admin/packing, of the orders to pack, the latest orders, the large ones
// and the last ones.
func serve(t *testing.T) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		packing := halogen.For[models.User]().NewDashboard[struct{}]("packing").
			Title("Packing").
			Widgets(widgets.New(samples.OrdersToPack{}), widgets.New(latest{}), widgets.New(large{}), widgets.New(last{}))
		options.Packages = []laravel.Package{admin.Panel().Dashboards(packing)}
	}))
}

func TestTheOrdersToPackAreTheProcessingOnesOldestFirstWithTheirActions(t *testing.T) {
	client := serve(t)
	staff := client.Create(factories.User.State(factories.Staff))

	toPack := halogentest.TableWidgetData[samples.OrdersToPack](t, client.ActingAs(&staff).Get("/admin/packing"))

	if toPack.Records.Paginator == nil || len(toPack.Records.Paginator.Data) == 0 {
		t.Fatalf("the orders to pack are %+v", toPack.Records)
	}
	var placed []string
	for _, order := range toPack.Records.Paginator.Data {
		if string(order["status"]) != `"processing"` {
			t.Errorf("an order to pack is %s", order["status"])
		}
		placed = append(placed, string(order["placed_at"]))
	}
	if !slices.IsSorted(placed) {
		t.Errorf("the orders to pack were placed at %v, not oldest first", placed)
	}
	if tab := toPack.Query.Tab; tab == nil || *tab != "processing" || !toPack.Paginated {
		t.Errorf("the orders to pack are under the tab %v, paginated %t", tab, toPack.Paginated)
	}
	if len(toPack.RecordActions) == 0 {
		t.Error("the orders to pack have no record actions")
	}
}

func TestTheOrdersToPackPageInTheirOwnQuery(t *testing.T) {
	client := serve(t)
	staff := client.Create(factories.User.State(factories.Staff))
	for range 11 {
		client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusProcessing })
	}

	home := client.ActingAs(&staff).Get("/admin/packing?orders-to-pack%5Bper_page%5D=10&orders-to-pack%5Bpage%5D=2")

	toPack := halogentest.TableWidgetData[samples.OrdersToPack](t, home)
	if page := toPack.Records.Paginator; page == nil || page.CurrentPage != 2 || page.PerPage != 10 {
		t.Errorf("the orders to pack are on %+v, not on the second page of ten", toPack.Records.Paginator)
	}
	last := halogentest.TableWidgetData[latest](t, home)
	if last.Records.Simple == nil || last.Records.Simple.CurrentPage != 1 {
		t.Errorf("the latest orders follow the orders to pack's page: %+v", last.Records)
	}
}

func TestTheLatestOrdersAreFiveWithoutAPagerOrActions(t *testing.T) {
	client := serve(t)
	staff := client.Create(factories.User.State(factories.Staff))

	last := halogentest.TableWidgetData[latest](t, client.ActingAs(&staff).Get("/admin/packing?latest%5Bpage%5D=3"))

	if last.Records.Simple == nil || len(last.Records.Simple.Data) != 5 || last.Records.Simple.CurrentPage != 1 {
		t.Fatalf("the latest orders are %+v", last.Records)
	}
	if last.Paginated || len(last.RecordActions) != 0 {
		t.Errorf("the latest orders are paginated %t, with the actions %v", last.Paginated, last.RecordActions)
	}
	var placed []string
	for _, order := range last.Records.Simple.Data {
		placed = append(placed, string(order["placed_at"]))
	}
	if !slices.IsSortedFunc(placed, func(a, b string) int { return strings.Compare(b, a) }) {
		t.Errorf("the latest orders were placed at %v, not newest first", placed)
	}
}

func TestTheLargeOrdersAreOfFiveHundredDollarsOrMore(t *testing.T) {
	client := serve(t)
	staff := client.Create(factories.User.State(factories.Staff))
	small := client.Create(factories.Order, func(o *models.Order) { o.Total = numeric.MustParse("499.99") })

	orders := halogentest.TableWidgetData[large](t, client.ActingAs(&staff).Get("/admin/packing?large%5Bsearch%5D="+small.Number))

	if orders.Records.Paginator == nil || len(orders.Records.Paginator.Data) != 0 {
		t.Errorf("the large orders hold the order of 499.99 dollars: %+v", orders.Records)
	}
	orders = halogentest.TableWidgetData[large](t, client.ActingAs(&staff).Get("/admin/packing?large%5Bsort%5D=total"))
	for _, order := range orders.Records.Paginator.Data {
		var total numeric.Decimal
		if err := json.Unmarshal(order["total"], &total); err != nil {
			t.Fatal(err)
		}
		if total.Cmp(numeric.FromInt(500)) < 0 {
			t.Errorf("a large order totals %s", total)
		}
	}
}

func TestTheLastOrdersIgnoreASearch(t *testing.T) {
	client := serve(t)
	staff := client.Create(factories.User.State(factories.Staff))

	orders := halogentest.TableWidgetData[last](t, client.ActingAs(&staff).Get("/admin/packing?last%5Bsearch%5D=nothing"))

	if orders.Records.Simple == nil || len(orders.Records.Simple.Data) != 5 || orders.Query.Search != nil {
		t.Errorf("the last orders are searched: %+v, %+v", orders.Records, orders.Query)
	}
	if table := orders.Resource.Table; table.Searchable != nil || table.SearchLabels != nil {
		t.Errorf("the last orders offer a search over %v", table.SearchLabels)
	}
	for _, column := range orders.Resource.Table.Columns {
		if string(column.Props["searchable"]) != "false" || column.Props["searchableIndividually"] != nil {
			t.Errorf("a column of the last orders is searched: %v", column.Props)
		}
	}
}
