package widgets

//#region widgets/charts/12
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// Revenue is the revenue of each week of the last quarter, or of each month
// of the last year.
type Revenue struct{}

// Period is how far back the revenue goes.
type Period string

// The periods of the revenue.
const (
	PeriodQuarter Period = "quarter"
	PeriodYear    Period = "year"
)

// periods are the periods in the filter's order, the default first.
var periods = []Period{PeriodQuarter, PeriodYear}

// Label returns the period as the filter offers it.
func (p Period) Label() string {
	if p == PeriodYear {
		return "Last 12 months"
	}

	return "Last 13 weeks"
}

func (Revenue) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Revenue"
}

func (Revenue) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	period := c.ChartFilter(periods...)
	revenue := widgets.NewTrend(c.Scope(model.Query[models.Order]()), func(o *models.Order) *time.Time { return &o.PlacedAt })
	if period == PeriodYear {
		revenue = revenue.Per(schema.IntervalMonth).Last(12)
	} else {
		revenue = revenue.Per(schema.IntervalWeek).Last(13)
	}
	buckets, err := revenue.Sum(ctx, func(o *models.Order) *numeric.Decimal { return &o.Total })
	if err != nil {
		return nil, err
	}

	return widgets.NewLineChart().Trend("Revenue", buckets).Filter(period, periods...), nil
}

//#endregion widgets/charts/12
