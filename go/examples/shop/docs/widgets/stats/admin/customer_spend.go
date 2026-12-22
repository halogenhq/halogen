// Package admin holds the samples of the page "Stats" (docs/widgets/stats.md)
// that read the panel's resources.
package admin

//#region widgets/stats/3
import (
	"context"
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// CustomerSpend is what the customer whose page shows it has spent.
type CustomerSpend struct{}

func (CustomerSpend) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	customerID, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	orders := c.Scope(model.Query[models.Order]()).WhereEq("customer_id", customerID)
	count, err := orders.Count(ctx)
	if err != nil {
		return nil, err
	}
	if count == 0 {
		create, err := Orders().CreateURL(ctx)
		if err != nil {
			return nil, err
		}
		return widgets.NewStatsOverview().EmptyState(
			widgets.NewEmptyState("No orders yet").
				Description("What the customer spends shows here.").
				Icon(schema.IconShoppingCart).
				Action("New order", create),
		), nil
	}

	placed, err := widgets.NewStatAggregate(orders).Label("Orders").Count(ctx)
	if err != nil {
		return nil, err
	}
	spent, err := widgets.NewStatAggregate(orders).Label("Spent").Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(placed, spent.Money("USD")), nil
}

//#endregion widgets/stats/3
