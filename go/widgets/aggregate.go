package widgets

import (
	"cmp"
	"context"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Summable is a column type that a stat, a trend or a partition adds up,
// averages, or takes the smallest or largest value of: a number, a
// numeric.Decimal, or a pointer to one for a nullable column. A count counts
// the rows of any query.
type Summable interface {
	Number | numeric.Decimal | *int | *int32 | *int64 | *uint | *uint32 | *uint64 | *float32 | *float64 | *numeric.Decimal
}

// Moment is the type of a date column, which a trend buckets its rows by
// and a stat's comparison windows them by.
type Moment interface {
	time.Time | date.Date | *time.Time | *date.Date
}

// A column is a pointer to a field of the probe, so that adding up a column of text fails to compile.
type aggregate struct {
	rows.Aggregate
	label   string
	problem error
}

// The label is the one that the model's resource has in the navigation, "Blog Posts" for BlogPost.
func countOf[M any]() aggregate {
	return aggregate{Aggregate: rows.Aggregate{Function: rows.FunctionCount}, label: names.LabelsOf(reflect.TypeFor[M]().Name()).Navigation}
}

func over[M any, V Summable](function rows.Function, column func(m *M) *V) aggregate {
	kind, _ := rows.KindOf(reflect.TypeFor[V]())
	field, err := fieldOf(column)

	return aggregate{Aggregate: rows.Aggregate{Function: function, Column: field.Column, Kind: kind}, label: field.Label(), problem: err}
}

func columnOf[M, V any](field func(m *M) *V) (string, error) {
	resolved, err := fieldOf(field)

	return resolved.Column, err
}

func fieldOf[M, V any](field func(m *M) *V) (bind.Field, error) {
	probe, m := bind.NewProbe[M]()

	return bind.Declared(func() (bind.Field, error) { return probe.Resolve(field(m)) })
}

// StatAggregate is the aggregates of a query's rows that a stat shows,
// which NewStatAggregate starts: its label, its comparison and its ranges,
// then the aggregate as the terminal call, which runs it:
//
//	widgets.NewStatAggregate(held).Label("Seats reserved").Sum(ctx, func(m *models.Meetup) *int32 { return &m.ReservedSeats })
type StatAggregate[M any] struct {
	query   *model.Builder[M]
	label   i18n.Label
	compare *comparison
	ranges  []schema.StatRange
	picked  schema.StatRange
	problem error
}

// A comparison covers a period, or the days from from to to once both are
// set.
type comparison struct {
	date     string
	ofDays   bool
	period   schema.StatRange
	from, to *date.Date
}

// NewStatAggregate returns the aggregates of query's rows, such as those of
// the user's scope, Context.Scope, which Count, Sum, Avg, Min or Max
// computes as a stat.
func NewStatAggregate[M any](query *model.Builder[M]) *StatAggregate[M] {
	return &StatAggregate[M]{query: query}
}

// Label sets the stat's label, in place of the model's name in the plural for
// a count, or the column's label.
func (s *StatAggregate[M]) Label[T i18n.Words](label T) *StatAggregate[M] {
	s.label = i18n.LabelOf(label)

	return s
}

// ComparePrevious windows the stat to the last days days by its date column,
// one day or more, and compares its value with that of the days before
// them, which the stat shows as "+12% vs the previous 30 days".
func (s *StatAggregate[M]) ComparePrevious[T Moment](date func(m *M) *T, days int) *StatAggregate[M] {
	column, err := columnOf(date)
	if err != nil {
		s.problem = err
		return s
	}
	if days < 0 {
		s.problem = fmt.Errorf("a stat compares the last %d days with the days before them: give ComparePrevious one day or more", days)
		return s
	}
	s.compare = &comparison{date: column, ofDays: holdsDays[T](), period: schema.StatRangeDays(max(days, 1))}

	return s
}

// CompareBetween windows the stat to the rows whose date column falls on the
// days from from to to, both included, and compares its value with that of
// as many days before them, as ComparePrevious does. They are the days that
// Trend.Between takes, such as those of a dashboard's filter, in the time
// zone that the page shows its dates in. While the last day is today or
// later, both values stop at the current time, so that a day in progress
// compares with the same part of an earlier one.
func (s *StatAggregate[M]) CompareBetween[T Moment](column func(m *M) *T, from, to date.Date) *StatAggregate[M] {
	name, err := columnOf(column)
	if err != nil {
		s.problem = err
		return s
	}
	s.compare = &comparison{date: name, ofDays: holdsDays[T](), from: &from, to: &to}

	return s
}

// Ranges lets the user pick the range that the stat covers from ranges, in
// the order of its picker, which reloads the widget with
// {widget}[range]=7d. The comparison of ComparePrevious follows the pick,
// and its days are the range until the user picks one, so they are one of
// ranges. The stats of one overview that offer ranges share the pick. A
// month, a quarter and a year start in the request's time zone.
//
//	widgets.NewStatAggregate(subscribers).ComparePrevious(created, 30).
//		Ranges(c, schema.StatRangeDays(7), schema.StatRangeDays(30), schema.StatRangeMonthToDate).
//		Count(ctx)
func (s *StatAggregate[M]) Ranges[U, F any](c *Context[U, F], ranges ...schema.StatRange) *StatAggregate[M] {
	s.ranges = nil
	for _, period := range ranges {
		if !period.IsValid() {
			s.problem = fmt.Errorf("%q isn't a range: give Ranges schema.StatRangeDays of one day or more, schema.StatRangeMonthToDate, schema.StatRangeQuarterToDate or schema.StatRangeYearToDate", period)
			return s
		}
		if !slices.Contains(s.ranges, period) {
			s.ranges = append(s.ranges, period)
		}
	}
	if picked := schema.StatRange(c.run.Query.Get("range")); slices.Contains(s.ranges, picked) {
		s.picked = picked
	}

	return s
}

// Count returns the number of the query's rows as a stat, labelled with the
// model's name in the plural unless Label sets another.
func (s *StatAggregate[M]) Count(ctx context.Context) (*Stat, error) {
	return s.stat(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows as a stat, 0 when
// there is none.
func (s *StatAggregate[M]) Sum[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(rows.FunctionSum, column))
}

// Avg returns the average of column over the query's rows as a stat, null
// when there is none. A numeric.Decimal column's average is divided
// exactly, rounded to the scale of the column's sum, a tie away from zero,
// and sent as text.
func (s *StatAggregate[M]) Avg[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(rows.FunctionAvg, column))
}

// Min returns the smallest value of column among the query's rows as a
// stat, null when there is none.
func (s *StatAggregate[M]) Min[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(rows.FunctionMin, column))
}

// Max returns the largest value of column among the query's rows as a
// stat, null when there is none.
func (s *StatAggregate[M]) Max[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(rows.FunctionMax, column))
}

func (s *StatAggregate[M]) stat(ctx context.Context, a aggregate) (*Stat, error) {
	label := cmp.Or(s.label.Message(ctx), a.label)
	if problem := cmp.Or(s.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("the %s stat: %w", label, problem)
	}
	if s.compare == nil {
		if s.ranges != nil {
			return nil, fmt.Errorf("the %s stat offers ranges of the date that ComparePrevious names: give it one", label)
		}
		value, _, err := rows.Value(ctx, a.Aggregate, s.query)
		if err != nil {
			return nil, err
		}
		return &Stat{stat: schema.Stat{Label: label, Value: value}}, nil
	}
	now := date.Now(ctx).In(i18n.Timezone(ctx))
	if s.compare.from != nil {
		if s.ranges != nil {
			return nil, fmt.Errorf("the %s stat covers the days of CompareBetween, which no range replaces: leave out its Ranges, or compare with ComparePrevious", label)
		}
		return s.compared(ctx, a, label, rows.SpansBetween(*s.compare.from, *s.compare.to, now))
	}
	period := s.compare.period
	if s.ranges != nil {
		if !slices.Contains(s.ranges, period) {
			return nil, fmt.Errorf("the %s stat covers %s until the user picks a range, which isn't one of its Ranges: add it to them", label, period)
		}
		period = cmp.Or(s.picked, period)
	}
	spans, err := rows.Spans(period, now)
	if err != nil {
		return nil, err
	}
	stat, err := s.compared(ctx, a, label, spans)
	if err != nil {
		return nil, err
	}
	if s.ranges != nil {
		stat.stat.Range, stat.stat.Ranges = period, slices.Clone(s.ranges)
	}

	return stat, nil
}

func (s *StatAggregate[M]) compared(ctx context.Context, a aggregate, label string, spans rows.StatSpans) (*Stat, error) {
	value, comparison, err := rows.Compared(ctx, a.Aggregate, spans, func(from, to time.Time) rows.Source {
		if s.compare.ofDays {
			zone := i18n.Timezone(ctx)
			return s.query.WhereGe(s.compare.date, rows.FirstDay(from, zone)).WhereLt(s.compare.date, rows.FirstDay(to, zone))
		}
		return s.query.WhereGe(s.compare.date, from).WhereLt(s.compare.date, to)
	})
	if err != nil {
		return nil, err
	}

	return &Stat{stat: schema.Stat{Label: label, Value: value, Comparison: comparison}}, nil
}

func holdsDays[T Moment]() bool {
	switch any(*new(T)).(type) {
	case date.Date, *date.Date:
		return true
	}

	return false
}

// TrendValue is a bucket of a trend: its first moment, in the time zone that
// the page shows its dates in, its interval, the aggregate over its rows, 0
// for a bucket without any, and whether it holds the current moment, so that
// it is still filling.
type TrendValue struct {
	Start     time.Time
	Interval  schema.Interval
	Aggregate float64
	Partial   bool

	link listLink
}

// Label returns the bucket's label on a chart: its date, as 2026-11-30, or
// for a minute or an hour, its moment in UTC, as 2026-11-30T14:00:00Z.
func (v TrendValue) Label() string {
	if v.Interval == schema.IntervalMinute || v.Interval == schema.IntervalHour {
		return v.Start.UTC().Format("2006-01-02T15:04:05Z")
	}

	return v.Start.Format(time.DateOnly)
}

// Trend is an aggregate of a query's rows per minute, hour, day, week, month
// or year of a date column, over the last buckets up to the current one, or
// between two dates, which its terminal call computes:
//
//	widgets.NewTrend(posts, func(p *models.Post) **time.Time { return &p.PublishedAt }).Per(schema.IntervalWeek).Count(ctx)
//
// A bucket without rows is 0. A day, a week, a month and a year start at a
// midnight of the time zone that the page shows its dates in, as the ranges
// of a stat do.
type Trend[M any] struct {
	query    *model.Builder[M]
	date     string
	ofDays   bool
	calendar rows.Calendar
	last     int
	from, to *date.Date
	link     func(ctx context.Context, days string) (listLink, error)
	problem  error
}

// NewTrend returns the trend of query's rows by date, a pointer to the
// probe's date field: a bucket per day of the last 30, which Per, Last and
// Between change.
func NewTrend[M any, T Moment](query *model.Builder[M], date func(m *M) *T) *Trend[M] {
	column, err := columnOf(date)

	return &Trend[M]{query: query, date: column, ofDays: holdsDays[T](), calendar: rows.Calendar{Interval: schema.IntervalDay, WeekStart: time.Monday}, last: 30, problem: err}
}

// Per buckets the rows per interval, a day unless set.
func (t *Trend[M]) Per(interval schema.Interval) *Trend[M] {
	t.calendar.Interval = interval

	return t
}

// FirstDayOfWeek starts each week on day, Monday unless set, as ISO 8601
// weeks do.
func (t *Trend[M]) FirstDayOfWeek(day time.Weekday) *Trend[M] {
	t.calendar.WeekStart = day

	return t
}

// Last keeps the last count buckets, the current one included.
func (t *Trend[M]) Last(count int) *Trend[M] {
	t.last, t.from, t.to = max(count, 1), nil, nil

	return t
}

// Between keeps the buckets from the one of from to the one of to, both
// included, of the rows dated on those days.
func (t *Trend[M]) Between(from, to date.Date) *Trend[M] {
	if to.Before(from) {
		from, to = to, from
	}
	t.from, t.to = &from, &to

	return t
}

// URLFunc links each value to the list that url returns for its bucket,
// which a chart opens for a user who may see that list. days are the
// bucket's as a date filter takes them, as 2026-12-01..2026-12-07, or for a
// minute or an hour, its times, as 2026-12-01T09:00..2026-12-01T09:59, which
// a filter with a time takes:
//
//	trend.URLFunc(func(_ context.Context, days string) (*widgets.ListURL[models.Post], error) {
//		return widgets.NewListURL(admin.Posts()).Filter(func(p *models.Post) *time.Time { return &p.CreatedAt }, days), nil
//	})
func (t *Trend[M]) URLFunc[L any](url func(ctx context.Context, days string) (*ListURL[L], error)) *Trend[M] {
	t.link = linkFunc(url)

	return t
}

// Count returns the number of the query's rows in each of the trend's
// buckets, in order.
func (t *Trend[M]) Count(ctx context.Context) ([]TrendValue, error) {
	return t.get(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows in each of the
// trend's buckets, in order.
func (t *Trend[M]) Sum[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(rows.FunctionSum, column))
}

// Avg returns the average of column over the query's rows in each of the
// trend's buckets, in order.
func (t *Trend[M]) Avg[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(rows.FunctionAvg, column))
}

// Min returns the smallest value of column among the query's rows in each
// of the trend's buckets, in order.
func (t *Trend[M]) Min[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(rows.FunctionMin, column))
}

// Max returns the largest value of column among the query's rows in each of
// the trend's buckets, in order.
func (t *Trend[M]) Max[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(rows.FunctionMax, column))
}

func (t *Trend[M]) get(ctx context.Context, a aggregate) ([]TrendValue, error) {
	if problem := cmp.Or(t.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("a trend: %w", problem)
	}
	if !t.calendar.IsValid() {
		return nil, fmt.Errorf("a trend per %q: give Per one of the intervals of schema.Interval", t.calendar.Interval)
	}
	now := date.Now(ctx).In(i18n.Timezone(ctx))
	span := t.calendar.Last(now, t.last)
	if t.from != nil {
		span = t.calendar.Between(*t.from, *t.to, now)
	}
	points, err := rows.Trend(ctx, a.Aggregate, span, rows.Dated{Date: t.date, OfDays: t.ofDays, Within: func(from, to any) rows.Source {
		return t.query.WhereGe(t.date, from).WhereLt(t.date, to)
	}})
	if err != nil {
		return nil, err
	}

	values := make([]TrendValue, len(points))
	for i, point := range points {
		values[i] = TrendValue{Start: point.Start, Interval: t.calendar.Interval, Aggregate: point.Aggregate, Partial: point.Partial}
		if t.link != nil {
			if values[i].link, err = t.link(ctx, point.Filter); err != nil {
				return nil, err
			}
		}
	}

	return values, nil
}

// PartitionValue is a group of a partition: its label, and the aggregate
// over the group's rows.
type PartitionValue struct {
	Label     string
	Aggregate float64

	link listLink
}

type partitionRow struct {
	Key   string           `db:"grouped"`
	Label *string          `db:"label"`
	Value *numeric.Decimal `db:"aggregate"`
	Count int64            `db:"counted"`
}

// Partition is an aggregate of a query's rows per related record of a
// belongs-to relationship, labelled by a column of the related model, as
// one GROUP BY that joins the related model, in the order of the labels,
// which its terminal call computes once Labels names the column:
//
//	widgets.NewPartition(posts, func(p *models.Post) **models.Category { return &p.Category }).
//		Labels(func(c *models.Category) *string { return &c.Name }).
//		Count(ctx)
//
// A row without a related record is left out. NewValuesPartition groups by
// a column's own values.
type Partition[M, R any] struct {
	query    *model.Builder[M]
	relation bind.Relation
	title    string
	link     func(ctx context.Context, key string) (listLink, error)
	problem  error
}

// NewPartition returns the partition of query's rows by relation, a pointer
// to the probe's field of a belongs-to relationship, which Labels labels by
// a column of the related model.
func NewPartition[M, R any](query *model.Builder[M], relation func(m *M) **R) *Partition[M, R] {
	probe, m := bind.NewProbe[M]()
	found, err := probe.Relation(relation(m))
	if err == nil && found.Kind != "belongs_to" {
		err = fmt.Errorf("%s is a %s, and a partition groups by a belongs_to relationship's foreign key", found.Name, found.Kind)
	}

	return &Partition[M, R]{query: query, relation: found, problem: err}
}

// Labels labels each group with title, a pointer to the related probe's
// text field, as the category's name.
func (p *Partition[M, R]) Labels(title func(r *R) *string) *Partition[M, R] {
	column, err := columnOf(title)
	if err != nil {
		p.problem = cmp.Or(p.problem, fmt.Errorf("a partition's labels: %w", err))
		return p
	}
	p.title = column

	return p
}

// URLFunc links each value to the list that url returns for its group,
// which a chart opens for a user who may see that list. key is the related
// record's, as a filter takes it:
//
//	partition.URLFunc(func(_ context.Context, category string) (*widgets.ListURL[models.Post], error) {
//		return widgets.NewListURL(admin.Posts()).Filter(func(p *models.Post) *int64 { return &p.CategoryID }, category), nil
//	})
func (p *Partition[M, R]) URLFunc[L any](url func(ctx context.Context, key string) (*ListURL[L], error)) *Partition[M, R] {
	p.link = linkFunc(url)

	return p
}

// Count returns the number of the query's rows in each group.
func (p *Partition[M, R]) Count(ctx context.Context) ([]PartitionValue, error) {
	return p.get(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows in each group.
func (p *Partition[M, R]) Sum[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionSum, column))
}

// Avg returns the average of column over the query's rows in each group.
func (p *Partition[M, R]) Avg[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionAvg, column))
}

// Min returns the smallest value of column among the query's rows in each
// group.
func (p *Partition[M, R]) Min[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionMin, column))
}

// Max returns the largest value of column among the query's rows in each
// group.
func (p *Partition[M, R]) Max[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionMax, column))
}

func (p *Partition[M, R]) get(ctx context.Context, a aggregate) ([]PartitionValue, error) {
	if problem := cmp.Or(p.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("a partition: %w", problem)
	}
	if p.title == "" {
		return nil, fmt.Errorf("a partition by %s labels its groups by a column of the related model: give it Labels", p.relation.Name)
	}
	found := p.relation
	related := bind.TableOf(found.Related)
	columns := []string{found.ForeignKey}
	if a.Column != "" && a.Column != found.ForeignKey {
		columns = append(columns, a.Column)
	}
	dialect := db.From(ctx).Dialect()
	value := "1"
	if a.Column != "" {
		value = dialect.Quote("halogen_rows." + a.Column)
	}
	label := dialect.Quote(related + "." + p.title)
	counted := "count(*)"
	if a.Column != "" {
		counted = "count(" + value + ")"
	}
	read, err := db.TableSub(p.query.Select(columns...), "halogen_rows").
		Join(related, related+"."+found.OwnerKey, "=", "halogen_rows."+found.ForeignKey).
		SelectRaw(dialect.Quote("halogen_rows."+found.ForeignKey)+" as grouped, "+label+" as label, "+a.SQL(value)+" as aggregate, "+counted+" as counted").
		GroupBy("halogen_rows."+found.ForeignKey, related+"."+p.title).
		OrderBy(related + "." + p.title).
		Get[partitionRow](ctx)
	if err != nil {
		return nil, err
	}
	values := make([]PartitionValue, 0, len(read))
	for _, row := range read {
		group := PartitionValue{}
		if row.Label != nil {
			group.Label = *row.Label
		}
		if p.link != nil {
			if group.link, err = p.link(ctx, row.Key); err != nil {
				return nil, err
			}
		}
		switch {
		case a.IsExactAverage():
			if average := rows.DecimalAverage(row.Value, row.Count); average != nil {
				group.Aggregate = average.Float64()
			}
		case row.Value != nil:
			group.Aggregate = row.Value.Float64()
		}
		values = append(values, group)
	}

	return values, nil
}

// ValuesPartition is an aggregate of a query's rows per value of a column,
// as one GROUP BY, which its terminal call computes:
//
//	widgets.NewValuesPartition(subscribers, func(s *models.Subscriber) *models.SubscriberStatus { return &s.Status }).
//		Options(statuses...).
//		Count(ctx)
//
// A bool column's groups are true and false, labelled as the panel's
// values.true and values.false read. Any other column has a group for each
// of its Options, in their order, with 0 where no row holds the value. The
// groups past the first 49, a row without a value and a value that the
// options lack count under "Other", the panel's widgets.chart.other, which
// shows when it isn't 0.
type ValuesPartition[M any] struct {
	query   *model.Builder[M]
	column  string
	boolean bool
	options []schema.SelectOption
	link    func(ctx context.Context, value string) (listLink, error)
	problem error
}

// NewValuesPartition returns the partition of query's rows by column, a
// pointer to the probe's field: a bool, or a column whose values Options or
// EnumOptions labels.
func NewValuesPartition[M any, V comparable](query *model.Builder[M], column func(m *M) *V) *ValuesPartition[M] {
	field, err := fieldOf(column)

	return &ValuesPartition[M]{query: query, column: field.Column, boolean: rows.IsBoolean(reflect.TypeFor[V]()), problem: err}
}

// Options labels the column's values, each a group in their order.
func (p *ValuesPartition[M]) Options(options ...schema.SelectOption) *ValuesPartition[M] {
	p.options = append(p.options, options...)

	return p
}

// EnumOptions labels the column's values with values, such as each constant
// of an enum type, each a group in their order.
func (p *ValuesPartition[M]) EnumOptions[E interface {
	comparable
	Label() string
}](values ...E) *ValuesPartition[M] {
	for _, value := range values {
		p.options = append(p.options, schema.SelectOption{Value: fmt.Sprint(value), Label: value.Label()})
	}

	return p
}

// URLFunc links each value to the list that url returns for its group,
// which a chart opens for a user who may see that list. value is the
// group's, as a filter takes it: an option's value, or true or false. "Other"
// leads nowhere.
//
//	partition.URLFunc(func(_ context.Context, status string) (*widgets.ListURL[models.Post], error) {
//		return widgets.NewListURL(admin.Posts()).Filter(func(p *models.Post) *models.PostStatus { return &p.Status }, status), nil
//	})
func (p *ValuesPartition[M]) URLFunc[L any](url func(ctx context.Context, value string) (*ListURL[L], error)) *ValuesPartition[M] {
	p.link = linkFunc(url)

	return p
}

// Count returns the number of the query's rows in each group.
func (p *ValuesPartition[M]) Count(ctx context.Context) ([]PartitionValue, error) {
	return p.get(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows in each group.
func (p *ValuesPartition[M]) Sum[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionSum, column))
}

// Avg returns the average of column over the query's rows in each group.
func (p *ValuesPartition[M]) Avg[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionAvg, column))
}

// Min returns the smallest value of column among the query's rows in each
// group.
func (p *ValuesPartition[M]) Min[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionMin, column))
}

// Max returns the largest value of column among the query's rows in each
// group.
func (p *ValuesPartition[M]) Max[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(rows.FunctionMax, column))
}

func (p *ValuesPartition[M]) get(ctx context.Context, a aggregate) ([]PartitionValue, error) {
	if problem := cmp.Or(p.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("a partition: %w", problem)
	}
	named := named(ctx, p.boolean, p.options)
	if len(named) == 0 {
		return nil, fmt.Errorf("a partition by %s names a group by each of its values: give it Options or EnumOptions", p.column)
	}
	grouped, err := rows.Groups(ctx, a.Aggregate, p.query, p.column, named, p.boolean)
	if err != nil {
		return nil, err
	}

	values := make([]PartitionValue, 0, len(grouped.Values)+1)
	for i, value := range grouped.Values {
		group := PartitionValue{Label: named[i].Label, Aggregate: value}
		if p.link != nil {
			if group.link, err = p.link(ctx, named[i].Value); err != nil {
				return nil, err
			}
		}
		values = append(values, group)
	}
	if grouped.Other != nil {
		values = append(values, PartitionValue{Label: messages.Message(ctx, "widgets.chart.other"), Aggregate: *grouped.Other})
	}

	return values, nil
}

// A boolean's groups read as the locale of ctx has them.
func named(ctx context.Context, boolean bool, options []schema.SelectOption) []rows.Named {
	if boolean {
		return []rows.Named{
			{Value: "true", Label: messages.Message(ctx, "values.true")},
			{Value: "false", Label: messages.Message(ctx, "values.false")},
		}
	}
	named := make([]rows.Named, len(options))
	for i, option := range options {
		named[i] = rows.Named{Value: option.Value, Label: option.Label}
	}

	return named
}
