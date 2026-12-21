// Package tests checks the examples in docs/widgets/stats.md.
package tests

import (
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

// The stats page states that orders of 10.00 and 10.25 average 10.13: a
// decimal's average is divided exactly and its tie rounded away from zero at
// the totals' scale, in a stat, in a trend's bucket and in a partition's group.
func TestAnAverageOfTotalsRoundsATieAwayFromZeroAtTheirScale(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	customer := client.Create(factories.Customer)
	var ids []int64
	for _, total := range []string{"10.00", "10.25"} {
		order := client.Create(factories.Order, func(o *models.Order) {
			o.CustomerID, o.Total, o.PlacedAt = customer.ID, numeric.MustParse(total), date.Now(ctx).UTC().Add(-time.Minute)
		})
		ids = append(ids, order.ID)
	}
	orders := func() *model.Builder[models.Order] { return model.Query[models.Order]().WhereIn("id", ids) }
	total := func(o *models.Order) *numeric.Decimal { return &o.Total }

	stat, err := widgets.NewStatAggregate(orders()).Avg(ctx, total)
	if err != nil {
		t.Fatal(err)
	}
	if got := string(widgets.NewStatsOverview(stat).Schema(ctx).Stats[0].Value); got != `"10.13"` {
		t.Errorf("the orders average %s, not \"10.13\"", got)
	}
	days, err := widgets.NewTrend(orders(), func(o *models.Order) *time.Time { return &o.PlacedAt }).Per(schema.IntervalDay).Last(1).Avg(ctx, total)
	if err != nil {
		t.Fatal(err)
	}
	if len(days) != 1 || days[0].Aggregate != 10.13 {
		t.Errorf("today's orders average %v, not 10.13", days)
	}
	groups, err := widgets.NewPartition(orders(), func(o *models.Order) **models.Customer { return &o.Customer }).
		Labels(func(c *models.Customer) *string { return &c.Name }).
		Avg(ctx, total)
	if err != nil {
		t.Fatal(err)
	}
	if len(groups) != 1 || groups[0].Aggregate != 10.13 {
		t.Errorf("the customer's orders average %v, not 10.13", groups)
	}
}
