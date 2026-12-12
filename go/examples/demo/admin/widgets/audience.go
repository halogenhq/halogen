package widgets

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
)

// subscribed is when a reader subscribed, which the audience's trends
// bucket them by.
func subscribed(s *models.Subscriber) *time.Time { return &s.CreatedAt }

// NewSubscribers is the readers who subscribed each day of the filters'
// days.
type NewSubscribers struct{}

func (NewSubscribers) Heading(*widgets.Context[models.User, DashboardFilters]) string {
	return "New subscribers"
}

func (NewSubscribers) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.Chart, error) {
	days := widgets.Count(c.Scope(model.Query[models.Subscriber]())).Trend(subscribed).Per(schema.IntervalDay)
	if filters := c.Filters(); filters.From != nil || filters.To != nil {
		days = days.Between(filters.Days(ctx))
	}
	trend, err := days.Get(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewLineChart().Trend("Subscribers", trend), nil
}

// GrowthPeriod is the period that the audience's growth covers, which its
// chart's filter picks.
type GrowthPeriod string

// The periods of the audience's growth.
const (
	GrowthPeriodLastYear GrowthPeriod = "last_year"
	GrowthPeriodYearly   GrowthPeriod = "yearly"
)

// growthPeriods are the periods in the filter's order, the default first.
var growthPeriods = []GrowthPeriod{GrowthPeriodLastYear, GrowthPeriodYearly}

// Label returns the period's label.
func (p GrowthPeriod) Label() string {
	if p == GrowthPeriodYearly {
		return "By year"
	}

	return "Last 12 months"
}

// AudienceGrowth is above the subscribers list: the readers who subscribed
// each month of the last twelve, or each of the last ten years.
type AudienceGrowth struct{}

func (AudienceGrowth) Heading(*widgets.Context[models.User, struct{}]) string {
	return "Audience growth"
}

func (AudienceGrowth) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	period := c.ChartFilter(growthPeriods...)
	trend := widgets.Count(c.Scope(model.Query[models.Subscriber]())).Trend(subscribed)
	if period == GrowthPeriodYearly {
		trend = trend.Per(schema.IntervalYear).Last(10)
	} else {
		trend = trend.Per(schema.IntervalMonth).Last(12)
	}
	buckets, err := trend.Get(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewAreaChart().Trend("Subscribers", buckets).Filter(period, growthPeriods...), nil
}

// SubscribersByStatus is above the subscribers list: the readers at each
// place of the double opt-in, labelled as the list's statuses are.
type SubscribersByStatus struct {
	Statuses []schema.SelectOption
}

func (SubscribersByStatus) Heading(*widgets.Context[models.User, struct{}]) string {
	return "Subscribers by status"
}

func (w SubscribersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	labels := make([]string, len(w.Statuses))
	counts := make([]float64, len(w.Statuses))
	for i, status := range w.Statuses {
		count, err := c.Scope(model.Query[models.Subscriber]()).WhereEq("status", status.Value).Count(ctx)
		if err != nil {
			return nil, err
		}
		labels[i], counts[i] = status.Label, float64(count)
	}

	return widgets.NewPieChart().Labels(labels...).Dataset(widgets.NewDataset("Subscribers", counts...)), nil
}
