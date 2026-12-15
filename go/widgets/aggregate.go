package widgets

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"fmt"
	"math"
	"math/big"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/names"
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

// aggregate is a count of a query's rows, or the sum, the average, the
// smallest or the largest value of one of its model's columns, which a
// stat's, a trend's or a partition's terminal call computes. A column is a
// pointer to a field of the probe that its function receives, so that
// adding up a column of text fails to compile.
type aggregate struct {
	function function
	column   string
	label    string
	kind     kind
	problem  error
}

// countOf returns the number of M's rows, whose stat is labelled with the
// model's name in the plural, as its resource's navigation item is: "Blog
// Posts" for BlogPost.
func countOf[M any]() aggregate {
	return aggregate{function: functionCount, label: names.LabelsOf(reflect.TypeFor[M]().Name()).Navigation, kind: kindInteger}
}

// over returns the aggregate function of column over a query's rows, whose
// stat is labelled with the column's label.
func over[M any, V Summable](function function, column func(m *M) *V) aggregate {
	a := aggregate{function: function, kind: kindOf(reflect.TypeFor[V]())}
	field, err := fieldOf(column)
	a.column, a.label, a.problem = field.Column, field.Label(), err
	if function == functionAvg && a.kind == kindInteger {
		a.kind = kindFloat
	}

	return a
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
	resolved, err := fieldOf(field)

	return resolved.Column, err
}

// fieldOf returns the field of M that field points into.
func fieldOf[M, V any](field func(m *M) *V) (bind.Field, error) {
	probe, m := bind.NewProbe[M]()

	return probe.Resolve(field(m))
}

// StatAggregate is the aggregates of a query's rows that a stat shows,
// which NewStatAggregate starts: its label and its comparison, then the
// aggregate as the terminal call, which runs it:
//
//	widgets.NewStatAggregate(held).Label("Seats reserved").Sum(ctx, func(m *models.Meetup) *int32 { return &m.ReservedSeats })
type StatAggregate[M any] struct {
	query   *model.Builder[M]
	label   i18n.Label
	compare *comparison
	problem error
}

// comparison is a stat's comparison with the window before its own.
type comparison struct {
	date string
	days int
}

// NewStatAggregate returns the aggregates of query's rows, such as those of
// the user's scope, Context.Scope, which Count, Sum, Avg, Min or Max
// computes as a stat.
func NewStatAggregate[M any](query *model.Builder[M]) *StatAggregate[M] {
	return &StatAggregate[M]{query: query}
}

// Label sets the stat's label, words or a catalog's label, in place of the
// model's name in the plural for a count, or the column's label.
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
	s.compare = &comparison{date: column, days: max(days, 1)}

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
	return s.stat(ctx, over(functionSum, column))
}

// Avg returns the average of column over the query's rows as a stat, null
// when there is none. A numeric.Decimal column's average is divided
// exactly, rounded half to even to the scale of the column's sum, and sent
// as text.
func (s *StatAggregate[M]) Avg[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(functionAvg, column))
}

// Min returns the smallest value of column among the query's rows as a
// stat, null when there is none.
func (s *StatAggregate[M]) Min[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(functionMin, column))
}

// Max returns the largest value of column among the query's rows as a
// stat, null when there is none.
func (s *StatAggregate[M]) Max[V Summable](ctx context.Context, column func(m *M) *V) (*Stat, error) {
	return s.stat(ctx, over(functionMax, column))
}

// stat returns a's value over the query's rows as the stat, compared with
// the window before its own when ComparePrevious sets one.
func (s *StatAggregate[M]) stat(ctx context.Context, a aggregate) (*Stat, error) {
	label := cmp.Or(s.label.Message(ctx), a.label)
	if problem := cmp.Or(s.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("the %s stat: %w", label, problem)
	}
	if s.compare == nil {
		value, _, err := valueOf(ctx, a, s.query)
		if err != nil {
			return nil, err
		}
		return &Stat{stat: schema.Stat{Label: label, Value: value}}, nil
	}
	now := date.Now(ctx).UTC()
	window := time.Duration(s.compare.days) * 24 * time.Hour
	value, current, err := valueOf(ctx, a, s.within(now.Add(-window), now))
	if err != nil {
		return nil, err
	}
	_, previous, err := valueOf(ctx, a, s.within(now.Add(-2*window), now.Add(-window)))
	if err != nil {
		return nil, err
	}
	stat := &Stat{stat: schema.Stat{Label: label, Value: value}}
	stat.stat.Comparison = &schema.StatComparison{Days: int64(s.compare.days)}
	if current != nil && previous != nil && *previous != 0 {
		stat.stat.Comparison.Change = new((*current - *previous) / math.Abs(*previous))
	}

	return stat, nil
}

// within returns the stat's query of the rows whose date is at from or
// later, and before to.
func (s *StatAggregate[M]) within(from, to time.Time) *model.Builder[M] {
	return s.query.WhereGe(s.compare.date, from).WhereLt(s.compare.date, to)
}

// valueOf returns a's value over query's rows, as JSON, and as a float to
// compare, nil when there is none.
func valueOf[M any](ctx context.Context, a aggregate, query *model.Builder[M]) (jsontext.Value, *float64, error) {
	switch {
	case a.function == functionCount:
		count, err := query.Count(ctx)
		return wire(count), new(float64(count)), err
	case a.isExactAverage():
		average, err := exactAverage(ctx, a, query)
		if err != nil || average == nil {
			return jsontext.Value("null"), nil, err
		}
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

// isExactAverage reports whether the aggregate averages a numeric.Decimal
// column, which it divides itself from the column's sum and count: a
// database's average of a decimal is a float on SQLite, which holds about
// 15 significant digits of an amount.
func (a aggregate) isExactAverage() bool {
	return a.function == functionAvg && a.kind == kindDecimal
}

// averageRow is the sum and the count of a column's values, which one
// query reads.
type averageRow struct {
	Total *numeric.Decimal `db:"total"`
	Count int64            `db:"counted"`
}

// exactAverage returns the average of a's column over query's rows, nil
// without a value.
func exactAverage[M any](ctx context.Context, a aggregate, query *model.Builder[M]) (*numeric.Decimal, error) {
	column := db.From(ctx).Dialect().Quote(a.column)
	rows, err := db.TableSub(query.Select(a.column), "halogen_rows").
		SelectRaw("sum(" + column + ") as total, count(" + column + ") as counted").
		Get[averageRow](ctx)
	if err != nil || len(rows) == 0 {
		return nil, err
	}

	return decimalAverage(rows[0].Total, rows[0].Count), nil
}

// decimalAverage returns sum divided by count, rounded half to even to
// sum's scale, which is the column's on PostgreSQL and MySQL and the stored
// values' on SQLite, or nil without a value.
func decimalAverage(sum *numeric.Decimal, count int64) *numeric.Decimal {
	if sum == nil || count == 0 {
		return nil
	}
	scale := max(sum.Scale(), 0)
	quotient, ok := new(big.Rat).SetString(sum.String())
	if !ok {
		return nil
	}
	quotient.Quo(quotient, new(big.Rat).SetInt64(count))
	quotient.Mul(quotient, new(big.Rat).SetInt(new(big.Int).Exp(big.NewInt(10), big.NewInt(int64(scale)), nil)))
	whole, remainder := new(big.Int).QuoRem(quotient.Num(), quotient.Denom(), new(big.Int))
	twice := new(big.Int).Lsh(new(big.Int).Abs(remainder), 1)
	if c := twice.Cmp(quotient.Denom()); c > 0 || c == 0 && whole.Bit(0) == 1 {
		whole.Add(whole, big.NewInt(int64(quotient.Num().Sign())))
	}
	digits := new(big.Int).Abs(whole).String()
	if len(digits) <= scale {
		digits = strings.Repeat("0", scale-len(digits)+1) + digits
	}
	text := digits
	if scale > 0 {
		text = digits[:len(digits)-scale] + "." + digits[len(digits)-scale:]
	}
	if whole.Sign() < 0 {
		text = "-" + text
	}
	average, err := numeric.Parse(text)
	if err != nil {
		return nil
	}

	return &average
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

// Trend is an aggregate of a query's rows per minute, hour, day, week, month
// or year of a date column, over the last buckets up to the current one, or
// between two dates, in UTC, which its terminal call computes:
//
//	widgets.NewTrend(posts, func(p *models.Post) **time.Time { return &p.PublishedAt }).Per(schema.IntervalWeek).Count(ctx)
//
// A bucket without rows is 0.
type Trend[M any] struct {
	query     *model.Builder[M]
	date      string
	interval  schema.Interval
	weekStart time.Weekday
	last      int
	from, to  *date.Date
	problem   error
}

// NewTrend returns the trend of query's rows by date, a pointer to the
// probe's date field: a bucket per day of the last 30, which Per, Last and
// Between change.
func NewTrend[M any, T Moment](query *model.Builder[M], date func(m *M) *T) *Trend[M] {
	column, err := columnOf(date)

	return &Trend[M]{query: query, date: column, interval: schema.IntervalDay, weekStart: time.Monday, last: 30, problem: err}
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

// Count returns the number of the query's rows in each of the trend's
// buckets, in order.
func (t *Trend[M]) Count(ctx context.Context) ([]TrendValue, error) {
	return t.get(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows in each of the
// trend's buckets, in order.
func (t *Trend[M]) Sum[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(functionSum, column))
}

// Avg returns the average of column over the query's rows in each of the
// trend's buckets, in order.
func (t *Trend[M]) Avg[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(functionAvg, column))
}

// Min returns the smallest value of column among the query's rows in each
// of the trend's buckets, in order.
func (t *Trend[M]) Min[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(functionMin, column))
}

// Max returns the largest value of column among the query's rows in each of
// the trend's buckets, in order.
func (t *Trend[M]) Max[V Summable](ctx context.Context, column func(m *M) *V) ([]TrendValue, error) {
	return t.get(ctx, over(functionMax, column))
}

// get computes a per bucket of the trend: a value for each of its buckets,
// in order.
func (t *Trend[M]) get(ctx context.Context, a aggregate) ([]TrendValue, error) {
	if problem := cmp.Or(t.problem, a.problem); problem != nil {
		return nil, fmt.Errorf("a trend: %w", problem)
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
	rows, err := t.buckets(ctx, a, grain, from, to)
	if err != nil {
		return nil, err
	}

	return t.fill(a, from, to, now, rows), nil
}

// bucketRow is a bucket that the database read: its key, the aggregate
// over its rows, or their sum for an exact average, and how many of them
// have a value.
type bucketRow struct {
	Bucket string           `db:"bucket"`
	Value  *numeric.Decimal `db:"aggregate"`
	Count  int64            `db:"counted"`
}

// bucket is a bucket's rows, read by its first moment: their aggregate, or
// their sum for an exact average, and how many of them have a value.
type bucket struct {
	start time.Time
	value numeric.Decimal
	count int64
}

// buckets reads a per bucket of grain over the rows dated from from up to,
// and without, to, which a range of the date column bounds so that an index
// finds them.
func (t *Trend[M]) buckets(ctx context.Context, a aggregate, grain schema.Interval, from, to time.Time) ([]bucket, error) {
	columns := []string{t.date}
	if a.column != "" && a.column != t.date {
		columns = append(columns, a.column)
	}
	rows := t.query.WhereGe(t.date, from).WhereLt(t.date, to).Select(columns...)
	d := db.From(ctx).Dialect()
	value := "1"
	if a.column != "" {
		value = d.Quote(a.column)
	}
	dated := db.TableSub(rows, "halogen_rows").SelectRaw(dialect.Bucket(d, grain, d.Quote(t.date)) + " as bucket, " + value + " as value")
	read, err := db.TableSub(dated, "halogen_buckets").
		SelectRaw("bucket, " + a.sql("value") + " as aggregate, count(value) as counted").
		GroupBy("bucket").
		Get[bucketRow](ctx)
	if err != nil {
		return nil, err
	}
	buckets := make([]bucket, 0, len(read))
	for _, row := range read {
		start, err := dialect.ParseBucket(grain, row.Bucket)
		if err != nil {
			return nil, fmt.Errorf("a trend's bucket %q: %w", row.Bucket, err)
		}
		value := numeric.FromInt(0)
		if row.Value != nil {
			value = *row.Value
		}
		buckets = append(buckets, bucket{start: start, value: value, count: row.Count})
	}

	return buckets, nil
}

// sql returns the SQL of the aggregate over value, a column's SQL: for an
// exact average, the sum, which it divides itself.
func (a aggregate) sql(value string) string {
	switch {
	case a.function == functionCount:
		return "count(*)"
	case a.isExactAverage():
		return "sum(" + value + ")"
	}

	return [...]string{"", "sum", "avg", "min", "max"}[a.function] + "(" + value + ")"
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

// fill returns a value for each bucket from from until to: a over its rows,
// 0 for a bucket without any, and the bucket that holds now marked partial.
func (t *Trend[M]) fill(a aggregate, from, to, now time.Time, rows []bucket) []TrendValue {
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
			Aggregate: combine(a.function, a.isExactAverage(), own),
			Partial:   !now.Before(start) && now.Before(t.next(start)),
		})
	}

	return values
}

// combine returns the aggregate of a bucket from its rows, which are its
// own, or for a week, its days': an exact average divides their sums' total
// by their counts' total.
func combine(function function, exact bool, rows []bucket) float64 {
	if len(rows) == 0 {
		return 0
	}
	switch {
	case function == functionMin:
		least := math.Inf(1)
		for _, row := range rows {
			least = math.Min(least, row.value.Float64())
		}
		return least
	case function == functionMax:
		most := math.Inf(-1)
		for _, row := range rows {
			most = math.Max(most, row.value.Float64())
		}
		return most
	case function == functionAvg && exact:
		total, count := numeric.FromInt(0), int64(0)
		for _, row := range rows {
			total, count = total.Add(row.value), count+row.count
		}
		if average := decimalAverage(&total, count); average != nil {
			return average.Float64()
		}
		return 0
	case function == functionAvg:
		var weighted, count float64
		for _, row := range rows {
			weighted += row.value.Float64() * float64(row.count)
			count += float64(row.count)
		}
		if count == 0 {
			return 0
		}
		return weighted / count
	}
	total := numeric.FromInt(0)
	for _, row := range rows {
		total = total.Add(row.value)
	}

	return total.Float64()
}

// PartitionValue is a group of a partition: the related record's label,
// and the aggregate over the group's rows.
type PartitionValue struct {
	Label     string
	Aggregate float64
}

// partitionRow is a group that the database read: its label, the
// aggregate over its rows, or their sum for an exact average, and how many
// of them have a value.
type partitionRow struct {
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
// A row without a related record is left out.
type Partition[M, R any] struct {
	query    *model.Builder[M]
	relation bind.Relation
	title    string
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

// Count returns the number of the query's rows in each group.
func (p *Partition[M, R]) Count(ctx context.Context) ([]PartitionValue, error) {
	return p.get(ctx, countOf[M]())
}

// Sum returns the sum of column over the query's rows in each group.
func (p *Partition[M, R]) Sum[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(functionSum, column))
}

// Avg returns the average of column over the query's rows in each group.
func (p *Partition[M, R]) Avg[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(functionAvg, column))
}

// Min returns the smallest value of column among the query's rows in each
// group.
func (p *Partition[M, R]) Min[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(functionMin, column))
}

// Max returns the largest value of column among the query's rows in each
// group.
func (p *Partition[M, R]) Max[V Summable](ctx context.Context, column func(m *M) *V) ([]PartitionValue, error) {
	return p.get(ctx, over(functionMax, column))
}

// get computes a per group of the partition.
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
	if a.column != "" && a.column != found.ForeignKey {
		columns = append(columns, a.column)
	}
	dialect := db.From(ctx).Dialect()
	value := "1"
	if a.column != "" {
		value = dialect.Quote("halogen_rows." + a.column)
	}
	label := dialect.Quote(related + "." + p.title)
	counted := "count(*)"
	if a.column != "" {
		counted = "count(" + value + ")"
	}
	read, err := db.TableSub(p.query.Select(columns...), "halogen_rows").
		Join(related, related+"."+found.OwnerKey, "=", "halogen_rows."+found.ForeignKey).
		SelectRaw(label+" as label, "+a.sql(value)+" as aggregate, "+counted+" as counted").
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
		switch {
		case a.isExactAverage():
			if average := decimalAverage(row.Value, row.Count); average != nil {
				group.Aggregate = average.Float64()
			}
		case row.Value != nil:
			group.Aggregate = row.Value.Float64()
		}
		values = append(values, group)
	}

	return values, nil
}
