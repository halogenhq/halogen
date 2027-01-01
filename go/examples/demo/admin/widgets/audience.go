package widgets

import (
	"context"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
)

func subscribed(s *models.Subscriber) *time.Time { return &s.CreatedAt }

// NewSubscribers is the readers who subscribed each day of the filters'
// days, each a link to them in the list.
type NewSubscribers struct {
	Subscribers *halogen.Resource[models.Subscriber, models.User]
}

// Heading titles the chart, whose days the dashboard's filters show.
func (NewSubscribers) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return lang.Get(ctx, "New subscribers")
}

// Content counts the readers per day.
func (w NewSubscribers) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.Chart, error) {
	from, to := c.Filters().Days(ctx)
	trend, err := widgets.NewTrend(c.Scope(model.Query[models.Subscriber]()), subscribed).Per(schema.IntervalDay).Between(from, to).
		URLFunc(func(_ context.Context, day string) (*widgets.ListURL[models.Subscriber], error) {
			return widgets.NewListURL(w.Subscribers).Filter(subscribed, day), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewLineChart().Trend(lang.Get(ctx, "Subscribers"), trend), nil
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
func (p GrowthPeriod) Label() string {
	if p == GrowthPeriodYearly {
		return "By year"
	}

	return "Last 12 months"
}

// AudienceGrowth is above the subscribers list: the readers who subscribed
// each month of the last twelve, or each of the last ten years.
type AudienceGrowth struct{}

// Heading leaves the period to the chart filter beside it.
func (AudienceGrowth) Heading(ctx context.Context, _ *widgets.Context[models.User, struct{}]) string {
	return lang.Get(ctx, "Audience growth")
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

	return widgets.NewAreaChart().Trend(lang.Get(ctx, "Subscribers"), buckets).Filter(period, growthPeriods...), nil
}

// SubscribersByStatus is above the subscribers list: the readers at each
// place of the double opt-in, labelled as the list's statuses are.
type SubscribersByStatus struct {
	Subscribers *halogen.Resource[models.Subscriber, models.User]
	Statuses    []form.SelectOption
}

// Heading titles the pie above the subscribers list.
func (SubscribersByStatus) Heading(ctx context.Context, _ *widgets.Context[models.User, struct{}]) string {
	return lang.Get(ctx, "Subscribers by status")
}

// Content counts the readers of each status in one query, with 0 for a status
// that no reader has, so that it still shows in the legend.
func (w SubscribersByStatus) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	statuses := make([]schema.SelectOption, len(w.Statuses))
	for i, status := range w.Statuses {
		statuses[i] = schema.SelectOption{Value: status.Value, Label: status.Label.Message(ctx)}
	}
	status := func(s *models.Subscriber) *models.SubscriberStatus { return &s.Status }
	groups, err := widgets.NewValuesPartition(c.Scope(model.Query[models.Subscriber]()), status).
		Options(statuses...).
		URLFunc(func(_ context.Context, value string) (*widgets.ListURL[models.Subscriber], error) {
			return widgets.NewListURL(w.Subscribers).Filter(status, value), nil
		}).
		Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewPieChart().Partition(lang.Get(ctx, "Subscribers"), groups), nil
}

// SignUps is above the subscribers list: the readers who subscribed in the
// last 30 days against the 30 before them, or in the days, the month or the
// quarter so far that the community team reports to a sponsor.
type SignUps struct{}

// Content counts the readers who confirmed their subscription.
func (SignUps) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	readers := c.Scope(model.Query[models.Subscriber]()).WhereEq("status", models.SubscriberStatusSubscribed)
	stat, err := widgets.NewStatAggregate(readers).ComparePrevious(subscribed, 30).
		Ranges(c, schema.StatRangeDays(7), schema.StatRangeDays(30), schema.StatRangeDays(90), schema.StatRangeMonthToDate, schema.StatRangeQuarterToDate).
		Label("New subscribers").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(stat.Icon(schema.IconUsers)), nil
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
	stats := []*widgets.Stat{widgets.NewStat(lang.Get(ctx, "Readers reached"), *issue.Reached).Target(*issue.Readers)}
	if issue.TrackOpens != nil && *issue.TrackOpens {
		delivery, err := model.Query[models.Delivery]().WhereEq("issue_id", issue.ID).First(ctx)
		if err != nil && !db.IsNotFound(err) {
			return nil, err
		}
		if err == nil {
			stats = append(stats, widgets.NewStat(lang.Get(ctx, "Opened"), delivery.Opened).Target(delivery.Delivered))
		}
	}

	return widgets.NewStatsOverview(stats...), nil
}
