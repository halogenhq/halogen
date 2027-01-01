// Package widgets holds the admin panel's widgets: the newsroom's figures
// on its dashboards, and the charts and stats above and below the posts,
// the subscribers and a venue's pages.
package widgets

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
)

// Period is the days up to today that the home dashboard covers. The browser
// keeps its name, so that the same choice covers other days the next
// morning.
type Period string

// The periods of the home dashboard.
const (
	PeriodWeek    Period = "week"
	PeriodMonth   Period = "month"
	PeriodQuarter Period = "quarter"
)

// Periods are the periods in the order of the filter.
var Periods = []Period{PeriodWeek, PeriodMonth, PeriodQuarter}

// Label returns the period's label.
func (p Period) Label() string {
	switch p {
	case PeriodWeek:
		return "Last 7 days"
	case PeriodQuarter:
		return "Last 90 days"
	default:
		return "Last 30 days"
	}
}

func (p Period) days() int {
	switch p {
	case PeriodWeek:
		return 7
	case PeriodQuarter:
		return 90
	default:
		return 30
	}
}

// DashboardFilters is what the dashboards' widgets read: the days they
// cover, the last 30 unless set, which the home dashboard takes as a period
// and the audience's from one day to another, and the section of the posts
// they count, every section unless set.
type DashboardFilters struct {
	Period     *Period          `json:"period"`
	From       *date.Date       `json:"from"`
	To         *date.Date       `json:"to"`
	CategoryID *int64           `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// Days returns the first and the last day that the filters cover, today in
// the reader's time zone and the days of the period before it unless set.
func (f *DashboardFilters) Days(ctx context.Context) (date.Date, date.Date) {
	to := date.TodayIn(ctx, i18n.Timezone(ctx))
	if f.To != nil {
		to = *f.To
	}
	period := PeriodMonth
	if f.Period != nil {
		period = *f.Period
	}
	from := to.AddDays(1 - period.days())
	if f.From != nil {
		from = *f.From
		if to.Before(from) {
			from = to
		}
	}

	return from, to
}

// HasDays reports whether the filters name any days.
func (f *DashboardFilters) HasDays() bool { return f.Period != nil || f.From != nil || f.To != nil }

// AudienceOverview is the dashboard's row of the newsroom's figures: the
// readers who subscribed in the dashboard's period against as many days
// before, with each day in a sparkline, for the staff who may see readers,
// the comments waiting for a moderator, and the meetups still to come.
type AudienceOverview struct {
	// Queue returns the URL of the moderation queue's Pending tab.
	Queue func(ctx context.Context) (string, error)
}

// Content leaves the readers out for staff who may not manage subscribers.
func (w AudienceOverview) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.StatsOverview, error) {
	var stats []*widgets.Stat
	if auth.Authorize(ctx, policies.ManageSubscribers()) == nil {
		subscribed := func() *model.Builder[models.Subscriber] {
			return c.Scope(model.Query[models.Subscriber]()).WhereEq("status", models.SubscriberStatusSubscribed)
		}
		created := func(s *models.Subscriber) *time.Time { return &s.CreatedAt }
		from, to := c.Filters().Days(ctx)
		days, err := widgets.NewTrend(subscribed(), created).Per(schema.IntervalDay).Between(from, to).Count(ctx)
		if err != nil {
			return nil, err
		}
		stat, err := widgets.NewStatAggregate(subscribed()).CompareBetween(created, from, to).Label("New subscribers").Count(ctx)
		if err != nil {
			return nil, err
		}
		points := make([]float64, len(days))
		for i, day := range days {
			points[i] = day.Aggregate
		}
		stats = append(stats, stat.Icon(schema.IconUsers).Color(schema.ColorSuccess).Chart(points...))
	}
	pending, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Comment]()).WhereEq("status", models.CommentStatusPending)).Label("Pending comments").Count(ctx)
	if err != nil {
		return nil, err
	}
	queue, err := w.Queue(ctx)
	if err != nil {
		return nil, err
	}
	upcoming, err := widgets.NewStatAggregate(model.Query[models.Meetup]().WhereGe("starts_at", date.Now(ctx).UTC())).Label("Upcoming meetups").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(append(stats, pending.Icon(schema.IconMessageSquare).URL(queue), upcoming.Icon(schema.IconCalendarDays))...), nil
}

// WriterFees is what the newsroom pays its writers this month: the fees of
// the posts published since the month began, and the highest of them.
type WriterFees struct{}

// Heading says the month, which the dashboard's period doesn't change.
func (WriterFees) Heading(ctx context.Context, _ *widgets.Context[models.User, DashboardFilters]) string {
	return lang.Get(ctx, "Writer fees this month")
}

// Content sums the fees in VND since the first of the month in the
// reader's time zone.
func (WriterFees) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.StatsOverview, error) {
	zone := i18n.Timezone(ctx)
	today := date.TodayIn(ctx, zone)
	month := today.AddDays(1 - today.Day).In(zone).UTC()
	published := func() *model.Builder[models.Post] {
		return c.Scope(model.Query[models.Post]()).WhereEq("published", true).WhereGe("published_at", month)
	}
	fee := func(p *models.Post) **int64 { return &p.Fee }
	fees, err := widgets.NewStatAggregate(published()).Label("Fees").Sum(ctx, fee)
	if err != nil {
		return nil, err
	}
	highest, err := widgets.NewStatAggregate(published()).Label("Highest fee").Max(ctx, fee)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(fees.Money("VND").Color(schema.ColorWarning), highest.Money("VND")), nil
}

// PostsByCategory is the published posts of the filters' days per section,
// or per subsection of the section that the filters choose.
type PostsByCategory struct {
	Posts *halogen.Resource[models.Post, models.User]
}

// Heading follows the section filter: a chosen section splits into its
// subsections.
func (PostsByCategory) Heading(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) string {
	if c.Filters().CategoryID != nil {
		return lang.Get(ctx, "Published posts by subsection")
	}

	return lang.Get(ctx, "Published posts by section")
}

// Content counts the posts by section, or by the chosen section's
// subsections.
func (w PostsByCategory) Content(ctx context.Context, c *widgets.Context[models.User, DashboardFilters]) (*widgets.Chart, error) {
	filters := c.Filters()
	posts := c.Scope(model.Query[models.Post]()).WhereEq("published", true)
	if filters.HasDays() {
		from, to := filters.Days(ctx)
		zone := i18n.Timezone(ctx)
		posts = posts.WhereGe("published_at", from.In(zone).UTC()).WhereLt("published_at", to.AddDays(1).In(zone).UTC())
	}
	partition := widgets.NewPartition(posts, func(p *models.Post) **models.Category { return &p.Category })
	if filters.CategoryID != nil {
		partition = widgets.NewPartition(posts.WhereEq("category_id", *filters.CategoryID), func(p *models.Post) **models.Category { return &p.Subcategory })
	}
	partition = partition.Labels(func(c *models.Category) *string { return &c.Name })
	// The posts list has no filter on the publication's days, nor on the
	// subsection.
	if *filters == (DashboardFilters{}) {
		partition = partition.URLFunc(func(_ context.Context, section string) (*widgets.ListURL[models.Post], error) {
			return widgets.NewListURL(w.Posts).Filter(func(p *models.Post) *bool { return &p.Published }, "true").FilterNamed("category", section), nil
		})
	}
	groups, err := partition.Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewDoughnutChart().Partition(lang.Get(ctx, "Posts"), groups), nil
}

// PostsPerWeek is above the posts list, and on the home page of those who add
// it: the posts published in each of the last eight weeks, stacked by top-level section, of the writer alone while
// the list keeps to their own posts.
type PostsPerWeek struct{}

// Heading says what counts: a draft has no week.
func (PostsPerWeek) Heading(ctx context.Context, _ *widgets.Context[models.User, struct{}]) string {
	return lang.Get(ctx, "Published per week")
}

// Content draws one series per section, and follows the list's Mine filter.
func (PostsPerWeek) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	// An unpublished post keeps its publication time, but no longer counts
	// as published.
	posts := func() *model.Builder[models.Post] {
		published := c.Scope(model.Query[models.Post]()).WhereEq("published", true)
		if query, ok := c.TableQuery(); ok {
			if mine := query.Filters["mine"]; mine.Value == "1" || mine.Value == "true" {
				published = published.WhereEq("user_id", c.User().ID)
			}
		}
		return published
	}
	sections, err := c.Scope(model.Query[models.Category]()).WhereNull("parent_id").OrderBy("name").Get(ctx)
	if err != nil {
		return nil, err
	}
	weekly := func(posts *model.Builder[models.Post]) ([]widgets.TrendValue, error) {
		return widgets.NewTrend(posts, func(p *models.Post) **time.Time { return &p.PublishedAt }).Per(schema.IntervalWeek).Last(8).Count(ctx)
	}
	chart := widgets.NewBarChart().Stacked()
	for _, section := range sections {
		weeks, err := weekly(posts().WhereEq("category_id", section.ID))
		if err != nil {
			return nil, err
		}
		chart.Trend(section.Name, weeks)
	}
	// A post filed in no section yet shows apart, once there is one.
	unfiled, err := weekly(posts().WhereNull("category_id"))
	if err != nil {
		return nil, err
	}
	for _, week := range unfiled {
		if week.Aggregate > 0 {
			chart.Trend(lang.Get(ctx, "No section"), unfiled)
			break
		}
	}

	return chart, nil
}
