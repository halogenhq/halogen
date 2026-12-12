package widgets

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"math"
	"reflect"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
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

// function is what an aggregate computes over the rows of a query.
type function int

const (
	functionCount function = iota
	functionSum
	functionAvg
	functionMin
	functionMax
)

// kind is the kind of number that an aggregate's column holds, which says
// how its value is read and sent.
type kind int

const (
	kindInteger kind = iota
	kindFloat
	kindDecimal
)

// Aggregate is a count of a query's rows, or the sum, the average, the
// smallest or the largest value of one of its model's columns, which a stat,
// a trend or a partition computes. A column is a pointer to a field of the
// probe that its function receives, so that adding up a column of text
// fails to compile:
//
//	widgets.Sum(c.Scope(model.Query[models.Meetup]()), func(m *models.Meetup) *int64 { return &m.ReservedSeats })
type Aggregate[M any] struct {
	query    *model.Builder[M]
	function function
	column   string
	kind     kind
	compare  *comparison
	problem  error
}

// comparison is a stat's comparison with the window before its own.
type comparison struct {
	date string
	days int
}

// Count returns the number of query's rows.
func Count[M any](query *model.Builder[M]) *Aggregate[M] {
	return &Aggregate[M]{query: query, function: functionCount, kind: kindInteger}
}

// Sum returns the sum of column over query's rows.
func Sum[M any, V Summable](query *model.Builder[M], column func(m *M) *V) *Aggregate[M] {
	return of(query, functionSum, column)
}

// Avg returns the average of column over query's rows.
func Avg[M any, V Summable](query *model.Builder[M], column func(m *M) *V) *Aggregate[M] {
	return of(query, functionAvg, column)
}

// Min returns the smallest value of column among query's rows.
func Min[M any, V Summable](query *model.Builder[M], column func(m *M) *V) *Aggregate[M] {
	return of(query, functionMin, column)
}

// Max returns the largest value of column among query's rows.
func Max[M any, V Summable](query *model.Builder[M], column func(m *M) *V) *Aggregate[M] {
	return of(query, functionMax, column)
}

// of returns the aggregate function of column over query's rows.
func of[M any, V Summable](query *model.Builder[M], function function, column func(m *M) *V) *Aggregate[M] {
	aggregate := &Aggregate[M]{query: query, function: function, kind: kindOf(reflect.TypeFor[V]())}
	aggregate.column, aggregate.problem = columnOf(column)
	if function == functionAvg && aggregate.kind == kindInteger {
		aggregate.kind = kindFloat
	}

	return aggregate
}

// kindOf returns the kind of number that a column of type t holds.
func kindOf(t reflect.Type) kind {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	switch {
	case t == reflect.TypeFor[numeric.Decimal]():
		return kindDecimal
	case t.Kind() == reflect.Float32 || t.Kind() == reflect.Float64:
		return kindFloat
	}

	return kindInteger
}

// columnOf returns the column of M that field points into.
func columnOf[M, V any](field func(m *M) *V) (string, error) {
	probe, m := bind.NewProbe[M]()
	resolved, err := probe.Resolve(field(m))
	if err != nil {
		return "", err
	}

	return resolved.Column, nil
}

// ComparePrevious windows a stat to the last days days by its date column,
// and compares its value with that of the days before them.
func (a *Aggregate[M]) ComparePrevious[T Moment](date func(m *M) *T, days int) *Aggregate[M] {
	column, err := columnOf(date)
	if err != nil {
		a.problem = err
		return a
	}
	if days < 1 {
		a.problem = fmt.Errorf("a stat compares the last %d days with the days before them: give ComparePrevious one day or more", days)
		return a
	}
	a.compare = &comparison{date: column, days: days}

	return a
}

// Stat returns the aggregate's value as the stat labelled label: the number
// of rows, or for a column the sum of none is 0, and an average, a smallest
// and a largest value of none is null.
func (a *Aggregate[M]) Stat(ctx context.Context, label string) (*Stat, error) {
	if a.problem != nil {
		return nil, fmt.Errorf("the %s stat: %w", label, a.problem)
	}
	if a.compare == nil {
		value, _, err := a.value(ctx, a.query)
		if err != nil {
			return nil, err
		}
		return &Stat{stat: schema.Stat{Label: label, Value: value}}, nil
	}
	now := date.Now(ctx).UTC()
	window := time.Duration(a.compare.days) * 24 * time.Hour
	value, current, err := a.value(ctx, a.within(now.Add(-window), now))
	if err != nil {
		return nil, err
	}
	_, previous, err := a.value(ctx, a.within(now.Add(-2*window), now.Add(-window)))
	if err != nil {
		return nil, err
	}
	stat := &Stat{stat: schema.Stat{Label: label, Value: value}}
	stat.stat.Comparison = &schema.StatComparison{Days: int64(a.compare.days)}
	if current != nil && previous != nil && *previous != 0 {
		stat.stat.Comparison.Change = new((*current - *previous) / math.Abs(*previous))
	}

	return stat, nil
}

// within returns the aggregate's query of the rows whose date is at from
// or later, and before to.
func (a *Aggregate[M]) within(from, to time.Time) *model.Builder[M] {
	return a.query.WhereGe(a.compare.date, from).WhereLt(a.compare.date, to)
}

// value returns the aggregate's value over query's rows, as JSON, and as a
// float to compare, nil when there is none.
func (a *Aggregate[M]) value(ctx context.Context, query *model.Builder[M]) (jsontext.Value, *float64, error) {
	switch {
	case a.function == functionCount:
		count, err := query.Count(ctx)
		return wire(count), new(float64(count)), err
	case a.function == functionAvg && a.kind == kindDecimal:
		sum, err := query.Sum[numeric.Decimal](ctx, a.column)
		if err != nil {
			return nil, nil, err
		}
		count, err := query.WhereNotNull(a.column).Count(ctx)
		if err != nil || count == 0 {
			return jsontext.Value("null"), nil, err
		}
		average := sum.Div(numeric.FromInt(int64(count)), max(sum.Scale(), 0))
		return wire(average.String()), new(average.Float64()), nil
	case a.function == functionAvg || a.kind == kindFloat:
		var value *float64
		var err error
		switch a.function {
		case functionAvg:
			value, err = query.Avg[*float64](ctx, a.column)
		case functionSum:
			var sum float64
			sum, err = query.Sum[float64](ctx, a.column)
			value = &sum
		case functionMin:
			value, err = query.Min[*float64](ctx, a.column)
		default:
			value, err = query.Max[*float64](ctx, a.column)
		}
		if err != nil || value == nil {
			return jsontext.Value("null"), nil, err
		}
		return wire(*value), value, nil
	}
	var value *numeric.Decimal
	var err error
	switch a.function {
	case functionSum:
		var sum numeric.Decimal
		sum, err = query.Sum[numeric.Decimal](ctx, a.column)
		value = &sum
	case functionMin:
		value, err = query.Min[*numeric.Decimal](ctx, a.column)
	default:
		value, err = query.Max[*numeric.Decimal](ctx, a.column)
	}
	if err != nil || value == nil {
		return jsontext.Value("null"), nil, err
	}
	float := value.Float64()
	if a.kind == kindDecimal {
		return wire(value.String()), &float, nil
	}
	if whole, err := strconv.ParseInt(value.String(), 10, 64); err == nil {
		return wire(whole), &float, nil
	}

	return wire(value.String()), &float, nil
}

// TrendValue is a bucket of a trend: its first moment, in UTC, its
// interval, the aggregate over its rows, 0 for a bucket without any, and
// whether it holds the current moment, so that it is still filling.
type TrendValue struct {
	Start     time.Time
	Interval  schema.Interval
	Aggregate float64
	Partial   bool
}

// Label returns the bucket's label on a chart: its date, as 2026-11-30, or
// for a minute or an hour, its moment in UTC, as 2026-11-30T14:00:00Z.
func (v TrendValue) Label() string {
	if v.Interval == schema.IntervalMinute || v.Interval == schema.IntervalHour {
		return v.Start.UTC().Format("2006-01-02T15:04:05Z")
	}

	return v.Start.UTC().Format(time.DateOnly)
}

// Trend is an aggregate per minute, hour, day, week, month or year of a date
// column, over the last buckets up to the current one, or between two dates,
// in UTC. A bucket without rows is 0.
type Trend[M any] struct {
	aggregate *Aggregate[M]
	date      string
	interval  schema.Interval
	weekStart time.Weekday
	last      int
	from, to  *date.Date
	problem   error
}

// Trend returns the aggregate per day of date, over the last 30 days, which
// Per, Last and Between change.
func (a *Aggregate[M]) Trend[T Moment](date func(m *M) *T) *Trend[M] {
	column, err := columnOf(date)

	return &Trend[M]{aggregate: a, date: column, interval: schema.IntervalDay, weekStart: time.Monday, last: 30, problem: err}
}

// Per buckets the rows per interval, a day unless set.
func (t *Trend[M]) Per(interval schema.Interval) *Trend[M] {
	t.interval = interval

	return t
}

// FirstDayOfWeek starts each week on day, Monday unless set, as ISO 8601
// weeks do.
func (t *Trend[M]) FirstDayOfWeek(day time.Weekday) *Trend[M] {
	t.weekStart = day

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

// Get computes the trend: a value for each of its buckets, in order.
func (t *Trend[M]) Get(ctx context.Context) ([]TrendValue, error) {
	if t.problem == nil {
		t.problem = t.aggregate.problem
	}
	if t.problem != nil {
		return nil, fmt.Errorf("a trend: %w", t.problem)
	}
	if !slices.Contains([]schema.Interval{schema.IntervalMinute, schema.IntervalHour, schema.IntervalDay, schema.IntervalWeek, schema.IntervalMonth, schema.IntervalYear}, t.interval) {
		return nil, fmt.Errorf("a trend per %q: give Per one of the intervals of schema.Interval", t.interval)
	}
	now := date.Now(ctx).UTC()
	from, to := t.bounds(now)
	// A week's rows come by day, which fill adds up into the week that
	// holds the day.
	grain := t.interval
	if grain == schema.IntervalWeek {
		grain = schema.IntervalDay
	}
	rows, err := t.buckets(ctx, grain, from, to)
	if err != nil {
		return nil, err
	}

	return t.fill(from, to, now, rows), nil
}

// bucketRow is a bucket that the database read: its key, the aggregate
// over its rows and how many of them have a value.
type bucketRow struct {
	Bucket string   `db:"bucket"`
	Value  *float64 `db:"aggregate"`
	Rows   int64    `db:"rows"`
}

// bucket is a bucket's rows, read by its first moment.
type bucket struct {
	start time.Time
	value float64
	rows  int64
}

// buckets reads the aggregate per bucket of grain over the rows dated from
// from up to, and without, to, which a range of the date column bounds so
// that an index finds them.
func (t *Trend[M]) buckets(ctx context.Context, grain schema.Interval, from, to time.Time) ([]bucket, error) {
	a := t.aggregate
	columns := []string{t.date}
	if a.column != "" && a.column != t.date {
		columns = append(columns, a.column)
	}
	rows := a.query.WhereGe(t.date, from).WhereLt(t.date, to).Select(columns...)
	dialect := db.From(ctx).Dialect()
	value := "1"
	if a.column != "" {
		value = dialect.Quote(a.column)
	}
	dated := db.TableSub(rows, "halogen_rows").SelectRaw(bucketSQL(dialect, grain, dialect.Quote(t.date)) + " as bucket, " + value + " as value")
	read, err := db.TableSub(dated, "halogen_buckets").
		SelectRaw("bucket, " + aggregateSQL(a.function, "value") + " as aggregate, count(value) as rows").
		GroupBy("bucket").
		Get[bucketRow](ctx)
	if err != nil {
		return nil, err
	}
	buckets := make([]bucket, 0, len(read))
	for _, row := range read {
		start, err := time.ParseInLocation(bucketLayouts[grain], row.Bucket, time.UTC)
		if err != nil {
			return nil, fmt.Errorf("a trend's bucket %q: %w", row.Bucket, err)
		}
		value := 0.0
		if row.Value != nil {
			value = *row.Value
		}
		buckets = append(buckets, bucket{start: start, value: value, rows: row.Rows})
	}

	return buckets, nil
}

// aggregateSQL returns the SQL of function over value, a column's SQL.
func aggregateSQL(function function, value string) string {
	if function == functionCount {
		return "count(*)"
	}

	return [...]string{"", "sum", "avg", "min", "max"}[function] + "(" + value + ")"
}

// bucketLayouts are the layouts of the buckets' keys by interval.
var bucketLayouts = map[schema.Interval]string{
	schema.IntervalMinute: "2006-01-02 15:04",
	schema.IntervalHour:   "2006-01-02 15",
	schema.IntervalDay:    time.DateOnly,
	schema.IntervalMonth:  "2006-01",
	schema.IntervalYear:   "2006",
}

// bucketSQL returns the SQL of the key of the bucket of interval that holds
// column's moment, in the layout of bucketLayouts, in the dialect's own
// function.
func bucketSQL(dialect db.Dialect, interval schema.Interval, column string) string {
	switch dialect {
	case db.Postgres:
		return "to_char(" + column + ", '" + map[schema.Interval]string{
			schema.IntervalMinute: "YYYY-MM-DD HH24:MI", schema.IntervalHour: "YYYY-MM-DD HH24",
			schema.IntervalDay: "YYYY-MM-DD", schema.IntervalMonth: "YYYY-MM", schema.IntervalYear: "YYYY",
		}[interval] + "')"
	case db.SQLite:
		return "strftime('" + map[schema.Interval]string{
			schema.IntervalMinute: "%Y-%m-%d %H:%M", schema.IntervalHour: "%Y-%m-%d %H",
			schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
		}[interval] + "', " + column + ")"
	}

	return "date_format(" + column + ", '" + map[schema.Interval]string{
		schema.IntervalMinute: "%Y-%m-%d %H:%i", schema.IntervalHour: "%Y-%m-%d %H",
		schema.IntervalDay: "%Y-%m-%d", schema.IntervalMonth: "%Y-%m", schema.IntervalYear: "%Y",
	}[interval] + "')"
}

// start returns the first moment of the bucket that holds at.
func (t *Trend[M]) start(at time.Time) time.Time {
	year, month, day := at.Date()
	switch t.interval {
	case schema.IntervalMinute:
		return at.Truncate(time.Minute)
	case schema.IntervalHour:
		return at.Truncate(time.Hour)
	case schema.IntervalWeek:
		offset := (int(at.Weekday()) - int(t.weekStart) + 7) % 7
		return time.Date(year, month, day-offset, 0, 0, 0, 0, time.UTC)
	case schema.IntervalMonth:
		return time.Date(year, month, 1, 0, 0, 0, 0, time.UTC)
	case schema.IntervalYear:
		return time.Date(year, time.January, 1, 0, 0, 0, 0, time.UTC)
	}

	return time.Date(year, month, day, 0, 0, 0, 0, time.UTC)
}

// next returns the first moment of the bucket after the one that starts at
// start.
func (t *Trend[M]) next(start time.Time) time.Time {
	switch t.interval {
	case schema.IntervalMinute:
		return start.Add(time.Minute)
	case schema.IntervalHour:
		return start.Add(time.Hour)
	case schema.IntervalWeek:
		return start.AddDate(0, 0, 7)
	case schema.IntervalMonth:
		return start.AddDate(0, 1, 0)
	case schema.IntervalYear:
		return start.AddDate(1, 0, 0)
	}

	return start.AddDate(0, 0, 1)
}

// bounds returns the first moment of the trend's first bucket, and the
// moment after its last, which no row of the trend reaches.
func (t *Trend[M]) bounds(now time.Time) (time.Time, time.Time) {
	if t.from != nil {
		from := time.Date(t.from.Year, t.from.Month, t.from.Day, 0, 0, 0, 0, time.UTC)
		to := time.Date(t.to.Year, t.to.Month, t.to.Day+1, 0, 0, 0, 0, time.UTC)
		return t.start(from), to
	}
	current := t.start(now)
	first := current
	for range t.last - 1 {
		first = t.start(first.Add(-time.Nanosecond))
	}

	return first, t.next(current)
}

// fill returns a value for each bucket from from until to: the aggregate
// of its rows, 0 for a bucket without any, and the bucket that holds now
// marked partial.
func (t *Trend[M]) fill(from, to, now time.Time, rows []bucket) []TrendValue {
	var values []TrendValue
	for start := from; start.Before(to); start = t.next(start) {
		var own []bucket
		for _, row := range rows {
			if t.start(row.start).Equal(start) {
				own = append(own, row)
			}
		}
		values = append(values, TrendValue{
			Start:     start,
			Interval:  t.interval,
			Aggregate: combine(t.aggregate.function, own),
			Partial:   !now.Before(start) && now.Before(t.next(start)),
		})
	}

	return values
}

// combine returns the aggregate of a bucket from its rows, which are its
// own, or for a week, its days'.
func combine(function function, rows []bucket) float64 {
	if len(rows) == 0 {
		return 0
	}
	switch function {
	case functionMin:
		least := math.Inf(1)
		for _, row := range rows {
			least = math.Min(least, row.value)
		}
		return least
	case functionMax:
		most := math.Inf(-1)
		for _, row := range rows {
			most = math.Max(most, row.value)
		}
		return most
	case functionAvg:
		var weighted, count float64
		for _, row := range rows {
			weighted += row.value * float64(row.rows)
			count += float64(row.rows)
		}
		if count == 0 {
			return 0
		}
		return weighted / count
	}
	total := 0.0
	for _, row := range rows {
		total += row.value
	}

	return total
}

// PartitionValue is a group of a partition: the related record's label,
// and the aggregate over the group's rows.
type PartitionValue struct {
	Label     string
	Aggregate float64
}

// partitionRow is a group that the database read.
type partitionRow struct {
	Label *string  `db:"label"`
	Value *float64 `db:"aggregate"`
}

// Partition computes the aggregate per related record of relation, a
// pointer to the probe's field of a belongs-to relationship, labelled by its
// titleColumn, as one GROUP BY that joins the related model, in the order of
// the labels. A row without a related record is left out:
//
//	widgets.Count(posts).Partition(ctx, func(p *models.Post) **models.Category { return &p.Category }, "name")
func (a *Aggregate[M]) Partition[R any](ctx context.Context, relation func(m *M) **R, titleColumn string) ([]PartitionValue, error) {
	if a.problem != nil {
		return nil, fmt.Errorf("a partition: %w", a.problem)
	}
	probe, m := bind.NewProbe[M]()
	found, err := probe.Relation(relation(m))
	if err != nil {
		return nil, fmt.Errorf("a partition: %w", err)
	}
	if found.Kind != "belongs_to" {
		return nil, fmt.Errorf("a partition groups by a belongs_to relationship's foreign key, but %s is a %s", found.Name, found.Kind)
	}
	related := bind.TableOf(found.Related)
	if _, err := bind.ColumnOf(found.Related, titleColumn); err != nil {
		return nil, fmt.Errorf("a partition's labels: %w", err)
	}
	columns := []string{found.ForeignKey}
	if a.column != "" && a.column != found.ForeignKey {
		columns = append(columns, a.column)
	}
	dialect := db.From(ctx).Dialect()
	value := "1"
	if a.column != "" {
		value = dialect.Quote("halogen_rows." + a.column)
	}
	label := dialect.Quote(related + "." + titleColumn)
	read, err := db.TableSub(a.query.Select(columns...), "halogen_rows").
		Join(related, related+"."+found.OwnerKey, "=", "halogen_rows."+found.ForeignKey).
		SelectRaw(label+" as label, "+aggregateSQL(a.function, value)+" as aggregate").
		GroupBy("halogen_rows."+found.ForeignKey, related+"."+titleColumn).
		OrderBy(related + "." + titleColumn).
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
		if row.Value != nil {
			group.Aggregate = *row.Value
		}
		values = append(values, group)
	}

	return values, nil
}
