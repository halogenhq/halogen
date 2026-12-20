package widgets

import (
	"context"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/models"
)

func subscribed(s *models.Subscriber) *time.Time { return &s.CreatedAt }

// NewSubscribers is the readers who subscribed each day of the filters'
// days.
type NewSubscribers struct{}

// Heading titles the chart, whose days the dashboard's filters show.
func (NewSubscribers) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return newsroom.Words.Message(ctx, "widgets.new_subscribers")
}

// Content counts the readers per day, over the trend's own days unless the
// filters set some.
func (NewSubscribers) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.Chart, error) {
	days := widgets.NewTrend(c.Scope(model.Query[models.Subscriber]()), subscribed).Per(schema.IntervalDay)
	if filters := c.Filters(); filters.From != nil || filters.To != nil {
		days = days.Between(filters.Days(ctx))
	}
	trend, err := days.Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewLineChart().Trend(newsroom.Words.Message(ctx, "widgets.subscribers"), trend), nil
}

// GrowthPeriod is the period that the audience's growth covers, which its
// chart's filter picks.
type GrowthPeriod string

// The periods of the audience's growth.
const (
	GrowthPeriodLastYear GrowthPeriod = "last_year"
	GrowthPeriodYearly   GrowthPeriod = "yearly"
)

// The default first.
var growthPeriods = []GrowthPeriod{GrowthPeriodLastYear, GrowthPeriodYearly}

// Label returns the period's label.
func (p GrowthPeriod) Label() i18n.Label {
	if p == GrowthPeriodYearly {
		return newsroom.Words.Label("widgets.by_year")
	}

	return newsroom.Words.Label("widgets.last_12_months")
}

// AudienceGrowth is above the subscribers list: the readers who subscribed
// each month of the last twelve, or each of the last ten years.
type AudienceGrowth struct{}

// Heading leaves the period to the chart filter beside it.
func (AudienceGrowth) Heading(ctx context.Context, _ *widgets.Context[models.User, struct{}]) string {
	return newsroom.Words.Message(ctx, "widgets.audience_growth")
}

// Content counts the readers per month, or per year when the chart filter
// says so.
func (AudienceGrowth) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	period := c.ChartFilter(growthPeriods...)
	trend := widgets.NewTrend(c.Scope(model.Query[models.Subscriber]()), subscribed)
	if period == GrowthPeriodYearly {
		trend = trend.Per(schema.IntervalYear).Last(10)
	} else {
		trend = trend.Per(schema.IntervalMonth).Last(12)
	}
	buckets, err := trend.Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewAreaChart().Trend(newsroom.Words.Message(ctx, "widgets.subscribers"), buckets).Filter(period, growthPeriods...), nil
}

// SubscribersByStatus is above the subscribers list: the readers at each
// place of the double opt-in, labelled as the list's statuses are.
type SubscribersByStatus struct {
	Statuses []form.SelectOption
}

// Heading titles the pie above the subscribers list.
func (SubscribersByStatus) Heading(ctx context.Context, _ *widgets.Context[models.User, struct{}]) string {
	return newsroom.Words.Message(ctx, "widgets.subscribers_by_status")
}

// Content counts the readers of each status in one query, with 0 for a status
// that no reader has, so that it still shows in the legend.
func (w SubscribersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	statuses := make([]schema.SelectOption, len(w.Statuses))
	for i, status := range w.Statuses {
		statuses[i] = schema.SelectOption{Value: status.Value, Label: status.Label.Message(ctx)}
	}
	groups, err := widgets.NewValuesPartition(c.Scope(model.Query[models.Subscriber]()), func(s *models.Subscriber) *models.SubscriberStatus { return &s.Status }).
		Options(statuses...).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition(newsroom.Words.Message(ctx, "widgets.subscribers"), groups), nil
}

// IssueReach is how a sent issue does above its page: the readers whom its
// emails have reached, which fills while it goes out, and, once the
// newsletter's provider reports on an issue that tracks its opens, how many
// of them opened it.
type IssueReach struct{}

// Content is empty until the issue is sent.
func (IssueReach) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	key, err := strconv.ParseInt(c.RecordKey(), 10, 64)
	if err != nil {
		return widgets.NewStatsOverview(), nil
	}
	issue, err := model.Query[models.Issue]().Find(ctx, key)
	if db.IsNotFound(err) {
		return widgets.NewStatsOverview(), nil
	}
	if err != nil {
		return nil, err
	}
	if issue.Reached == nil || issue.Readers == nil {
		return widgets.NewStatsOverview(), nil
	}
	stats := []*widgets.Stat{widgets.NewStat(newsroom.Words.Message(ctx, "issues.reached"), *issue.Reached).Target(*issue.Readers)}
	if issue.TrackOpens != nil && *issue.TrackOpens {
		delivery, err := model.Query[models.Delivery]().WhereEq("issue_id", issue.ID).First(ctx)
		if err != nil && !db.IsNotFound(err) {
			return nil, err
		}
		if err == nil {
			stats = append(stats, widgets.NewStat(newsroom.Words.Message(ctx, "issues.opened"), delivery.Opened).Target(delivery.Delivered))
		}
	}

	return widgets.NewStatsOverview(stats...), nil
}
