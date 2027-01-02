package bind

import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Planner is the layout that shows a list's records in a row for each related record, over the hours of a day or the
// days of a week or a month.
type Planner struct {
	Span
	// Rows is the column whose value is a record's row.
	Rows LaneColumn
	View schema.PlannerView
	// Unavailable, when set, returns the time that the rows of keys, as text, aren't free between two moments, each a
	// time.Time or a date.Date as the planner's columns hold.
	Unavailable func(ctx context.Context, keys []string, from, until any) ([]UnavailableRow, error)
}

// UnavailableRow is a stretch of time that the row of Key isn't free.
type UnavailableRow struct {
	Key  string
	Time schema.UnavailableTime
}

var plannerViews = []schema.PlannerView{schema.PlannerViewDay, schema.PlannerViewWeek, schema.PlannerViewMonth}

// ViewOf returns the view that the planner shows for the one that a query string asks, which a planner of dates can't
// show by the hour.
func (p *Planner) ViewOf(asked schema.PlannerView) schema.PlannerView {
	if asked == "" || p.Days && asked == schema.PlannerViewDay {
		return p.View
	}

	return asked
}

// Shown sets what query's planner shows where the query string doesn't say, today in the panel's time zone.
func (p *Planner) Shown(ctx context.Context, query *schema.TableQuery) {
	query.Planner = p.ViewOf(query.Planner)
	if query.Date == "" {
		query.Date = dayOf(ctx, "").String()
	}
}

// PlannerDays returns the days that view may show around day, whichever day
// a week starts on, and the day after them.
func PlannerDays(view schema.PlannerView, day date.Date) (from, until date.Date) {
	switch view {
	case schema.PlannerViewWeek:
		return weekAround(day)
	case schema.PlannerViewMonth:
		return monthOf(day)
	default:
		return day, day.AddDays(1)
	}
}

// On keeps q's records to those of lanes and of the days that query's planner shows.
func (p *Planner) On(ctx context.Context, q rows.Rows, lanes []Lane, query schema.TableQuery) rows.Rows {
	from, until := PlannerDays(p.ViewOf(query.Planner), dayOf(ctx, query.Date))

	return p.within(ctx, p.Rows.On(ctx, q, lanes), from, until)
}

// Read returns the rows of lanes, with the time of the days of query's planner that each isn't free.
func (p *Planner) Read(ctx context.Context, lanes []Lane, query schema.TableQuery) ([]schema.PlannerRow, error) {
	read := make([]schema.PlannerRow, len(lanes))
	var keys []string
	for i, lane := range lanes {
		read[i] = schema.PlannerRow{Value: lane.Value, Label: lane.Label}
		if lane.Value != nil {
			keys = append(keys, *lane.Value)
		}
	}
	if p.Unavailable == nil || len(keys) == 0 {
		return read, nil
	}
	first, last := PlannerDays(p.ViewOf(query.Planner), dayOf(ctx, query.Date))
	var from, until any = first, last.AddDays(-1)
	if !p.Days {
		zone := i18n.Timezone(ctx)
		from, until = first.In(zone).UTC(), last.In(zone).UTC()
	}
	stretches, err := p.Unavailable(ctx, keys, from, until)
	if err != nil {
		return nil, err
	}
	for _, stretch := range stretches {
		for i := range read {
			if read[i].Value != nil && *read[i].Value == stretch.Key {
				read[i].Unavailable = append(read[i].Unavailable, stretch.Time)
			}
		}
	}

	return read, nil
}

// Without returns the planner for a user who doesn't see the columns that out reports, nil when they don't see when a
// record starts or its row.
func (p *Planner) Without(out func(name string) bool) *Planner {
	if p == nil || out(p.Rows.Column) {
		return nil
	}
	span, starts := p.without(out)
	if !starts {
		return nil
	}
	shown := *p
	shown.Span = span

	return &shown
}

// ShownPlanner is what Planner.Without is to the planner's schema.
func ShownPlanner(declared *schema.Planner, out func(name string) bool) *schema.Planner {
	if declared == nil || out(declared.Start) || out(declared.Row) {
		return nil
	}
	shown := *declared
	if shown.End != "" && out(shown.End) {
		shown.End, shown.WithoutMoves = "", new(true)
	}
	if shown.Title != "" && out(shown.Title) {
		shown.Title = ""
	}

	return &shown
}
