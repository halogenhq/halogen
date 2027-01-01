package rows

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"math"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

// Function is what an aggregate computes over the rows of a query.
type Function int

const (
	// FunctionCount counts the rows.
	FunctionCount Function = iota
	// FunctionSum adds a column up, 0 over no rows.
	FunctionSum
	// FunctionAvg averages a column.
	FunctionAvg
	// FunctionMin takes a column's least value.
	FunctionMin
	// FunctionMax takes a column's greatest value.
	FunctionMax
)

// Kind is the kind of number that a column holds.
type Kind int

const (
	// KindInteger is a whole number.
	KindInteger Kind = iota
	// KindFloat is a float.
	KindFloat
	// KindDecimal is an exact decimal, a numeric.Decimal.
	KindDecimal
)

// KindOf returns the kind of number that a column of Go type t holds, and
// false for a type that holds none: an integer, a float, a numeric.Decimal,
// or a pointer to one.
func KindOf(t reflect.Type) (Kind, bool) {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	switch {
	case t == reflect.TypeFor[numeric.Decimal]():
		return KindDecimal, true
	case t.Kind() == reflect.Float32 || t.Kind() == reflect.Float64:
		return KindFloat, true
	case t.Kind() >= reflect.Int && t.Kind() <= reflect.Uint64:
		return KindInteger, true
	}

	return 0, false
}

// IsMoment reports whether a column of Go type t is a date or a moment,
// which a trend buckets its rows by: a time.Time, a date.Date, or a pointer
// to one.
func IsMoment(t reflect.Type) bool {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]()
}

// IsDay reports whether a column of Go type t is a date.Date, or a pointer to
// one, which no time zone shifts.
func IsDay(t reflect.Type) bool {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[date.Date]()
}

// IsBoolean reports whether a column of Go type t is a bool, or a pointer to
// one.
func IsBoolean(t reflect.Type) bool {
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t.Kind() == reflect.Bool
}

// Aggregate is a function over a column of a query's rows, which a count
// takes none of.
type Aggregate struct {
	Function Function
	Column   string
	Kind     Kind
}

// Source is the rows that an aggregate reads: a typed builder's query or the
// engine's Rows. The aggregate selects the columns that it reads alone.
type Source interface {
	Count(ctx context.Context) (int, error)
	Select(columns ...string) *db.Query
}

// IsExactAverage reports whether a is the average of a decimal, which a sum
// and a count give exactly: a database's average of a decimal is a float on
// SQLite, which holds about 15 significant digits of an amount.
func (a Aggregate) IsExactAverage() bool {
	return a.Function == FunctionAvg && a.Kind == KindDecimal
}

// SQL returns the aggregate over value, a column of the rows or 1. An exact
// average is the sum, which the rows' count of value divides.
func (a Aggregate) SQL(value string) string {
	switch {
	case a.Function == FunctionCount:
		return "count(*)"
	case a.IsExactAverage():
		return "sum(" + value + ")"
	}

	return [...]string{"", "sum", "avg", "min", "max"}[a.Function] + "(" + value + ")"
}

// Value returns the aggregate over the rows of source as a stat's value on
// the wire, and as a float to compare, nil without a value: a count and a sum
// of no rows are 0, and the others null.
func Value(ctx context.Context, a Aggregate, source Source) (jsontext.Value, *float64, error) {
	if a.Function == FunctionCount {
		count, err := source.Count(ctx)
		return encoded(count), new(float64(count)), err
	}
	over := db.TableSub(source.Select(a.Column), "halogen_rows")
	switch {
	case a.IsExactAverage():
		average, err := exactAverage(ctx, a, over)
		if err != nil || average == nil {
			return jsontext.Value("null"), nil, err
		}
		return encoded(average.String()), new(average.Float64()), nil
	case a.Function == FunctionAvg || a.Kind == KindFloat:
		var value *float64
		var err error
		switch a.Function {
		case FunctionAvg:
			value, err = over.Avg[*float64](ctx, a.Column)
		case FunctionSum:
			var sum float64
			sum, err = over.Sum[float64](ctx, a.Column)
			value = &sum
		case FunctionMin:
			value, err = over.Min[*float64](ctx, a.Column)
		default:
			value, err = over.Max[*float64](ctx, a.Column)
		}
		if err != nil || value == nil {
			return jsontext.Value("null"), nil, err
		}
		return encoded(*value), value, nil
	}
	var value *numeric.Decimal
	var err error
	switch a.Function {
	case FunctionSum:
		var sum numeric.Decimal
		sum, err = over.Sum[numeric.Decimal](ctx, a.Column)
		value = &sum
	case FunctionMin:
		value, err = over.Min[*numeric.Decimal](ctx, a.Column)
	default:
		value, err = over.Max[*numeric.Decimal](ctx, a.Column)
	}
	if err != nil || value == nil {
		return jsontext.Value("null"), nil, err
	}
	float := value.Float64()
	if a.Kind == KindDecimal {
		return encoded(value.String()), &float, nil
	}
	if whole, err := strconv.ParseInt(value.String(), 10, 64); err == nil {
		return encoded(whole), &float, nil
	}

	return encoded(value.String()), &float, nil
}

func encoded(value any) jsontext.Value {
	text, _ := json.Marshal(value)

	return text
}

type averageRow struct {
	Total *numeric.Decimal `db:"total"`
	Count int64            `db:"counted"`
}

func exactAverage(ctx context.Context, a Aggregate, over *db.Query) (*numeric.Decimal, error) {
	column := db.From(ctx).Dialect().Quote(a.Column)
	read, err := over.SelectRaw("sum(" + column + ") as total, count(" + column + ") as counted").Get[averageRow](ctx)
	if err != nil || len(read) == 0 {
		return nil, err
	}

	return DecimalAverage(read[0].Total, read[0].Count), nil
}

// DecimalAverage returns sum divided by count at sum's scale, rounding a tie
// away from zero, as conformance/vectors/averages.json has it, and nil when
// count is 0. sum's scale is the column's on PostgreSQL and MySQL, and the
// stored values' on SQLite.
func DecimalAverage(sum *numeric.Decimal, count int64) *numeric.Decimal {
	if sum == nil || count == 0 {
		return nil
	}
	average := sum.Div(numeric.FromInt(count), sum.Scale())

	return &average
}

// Compared returns the aggregate over the rows of the current one of spans,
// as Value does, and how it compares with the span before it: the change
// from that one, none when either has no value or the earlier one is 0.
// within gives the rows from a moment up to another.
func Compared(ctx context.Context, a Aggregate, spans StatSpans, within func(from, to time.Time) Source) (jsontext.Value, *schema.StatComparison, error) {
	value, current, err := Value(ctx, a, within(spans.Current[0], spans.Current[1]))
	if err != nil {
		return nil, nil, err
	}
	_, previous, err := Value(ctx, a, within(spans.Previous[0], spans.Previous[1]))
	if err != nil {
		return nil, nil, err
	}
	comparison := &schema.StatComparison{Days: int64(spans.Days)}
	if current != nil && previous != nil && *previous != 0 {
		comparison.Change = new((*current - *previous) / math.Abs(*previous))
	}

	return value, comparison, nil
}

// StatSpans is what a stat covers, from its first moment to the moment after
// its last, and the span that it compares with: the days before its days, or
// the same stretch of the month, the quarter or the year before, which ends on
// the same day of it, or on its last day when that is earlier, as March 31's
// ends on February 28.
type StatSpans struct {
	Current, Previous [2]time.Time
	// Days is how many days each span covers, or the days of the month, the
	// quarter or the year so far, today's included.
	Days int
}

// Spans returns what period covers up to now, in UTC. A month, a quarter and
// a year start at a midnight of now's location.
func Spans(period schema.StatRange, now time.Time) (StatSpans, error) {
	today, wall := date.Of(now), localize.Wall(now, now.Location())
	at := func(wall time.Time) time.Time { return localize.At(wall, now.Location()).UTC() }
	toDate := func(first date.Date, months int) (StatSpans, error) {
		return StatSpans{
			Current:  [2]time.Time{at(first.In(time.UTC)), now.UTC()},
			Previous: [2]time.Time{at(first.AddMonths(-months).In(time.UTC)), at(date.AddMonths(wall, -months))},
			Days:     first.DaysUntil(today) + 1,
		}, nil
	}
	switch period {
	case schema.StatRangeMonthToDate:
		return toDate(date.Date{Year: today.Year, Month: today.Month, Day: 1}, 1)
	case schema.StatRangeQuarterToDate:
		return toDate(date.Date{Year: today.Year, Month: today.Month - (today.Month-1)%3, Day: 1}, 3)
	case schema.StatRangeYearToDate:
		return toDate(date.Date{Year: today.Year, Month: time.January, Day: 1}, 12)
	}
	days, ok := period.Days()
	if !ok {
		return StatSpans{}, fmt.Errorf("%q isn't a stat's range, such as 30d, mtd, qtd or ytd", period)
	}
	window := time.Duration(days) * 24 * time.Hour
	end := now.UTC()
	start := end.Add(-window)

	return StatSpans{Current: [2]time.Time{start, end}, Previous: [2]time.Time{start.Add(-window), start}, Days: days}, nil
}

// SpansBetween returns the days from from to to, both included, which start
// at a midnight of now's location, and as many days before them, in UTC. The
// days after today are left out, and today ends now.
func SpansBetween(from, to date.Date, now time.Time) StatSpans {
	if to.Before(from) {
		from, to = to, from
	}
	today := date.Of(now)
	if !today.Before(from) && today.Before(to) {
		to = today
	}
	days := from.DaysUntil(to) + 1
	midnight := func(day date.Date) time.Time { return localize.At(day.In(time.UTC), now.Location()).UTC() }
	start := midnight(from)
	end, previousEnd := midnight(to.AddDays(1)), start
	if to == today {
		end, previousEnd = now.UTC(), localize.At(localize.Wall(now, now.Location()).AddDate(0, 0, -days), now.Location()).UTC()
	}

	return StatSpans{Current: [2]time.Time{start, end}, Previous: [2]time.Time{midnight(from.AddDays(-days)), previousEnd}, Days: days}
}

// Calendar buckets moments by an interval, its weeks starting on WeekStart.
type Calendar struct {
	Interval  schema.Interval
	WeekStart time.Weekday
}

// IsValid reports whether the calendar's interval is one that it buckets by.
func (c Calendar) IsValid() bool {
	return slices.Contains([]schema.Interval{schema.IntervalMinute, schema.IntervalHour, schema.IntervalDay, schema.IntervalWeek, schema.IntervalMonth, schema.IntervalYear}, c.Interval)
}

// The start of the bucket that holds at, a time on the span's clock.
func (c Calendar) start(at time.Time) time.Time {
	year, month, day := at.Date()
	switch c.Interval {
	case schema.IntervalMinute:
		return at.Truncate(time.Minute)
	case schema.IntervalHour:
		return at.Truncate(time.Hour)
	case schema.IntervalWeek:
		offset := (int(at.Weekday()) - int(c.WeekStart) + 7) % 7
		return time.Date(year, month, day-offset, 0, 0, 0, 0, time.UTC)
	case schema.IntervalMonth:
		return time.Date(year, month, 1, 0, 0, 0, 0, time.UTC)
	case schema.IntervalYear:
		return time.Date(year, time.January, 1, 0, 0, 0, 0, time.UTC)
	}

	return time.Date(year, month, day, 0, 0, 0, 0, time.UTC)
}

func (c Calendar) next(start time.Time) time.Time {
	switch c.Interval {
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

// clock returns the clock that shows midnight where a day of zone starts. An
// hour starts where zone shows a whole one by its offset at a moment, so the
// hour that a change of the clocks repeats is two.
func (c Calendar) clock(zone *time.Location, at time.Time) *time.Location {
	length := map[schema.Interval]int{schema.IntervalMinute: 60, schema.IntervalHour: 3600}[c.Interval]
	if length == 0 {
		return zone
	}
	_, offset := at.In(zone).Zone()

	return time.FixedZone("", ((offset%length)+length)%length)
}

// Span is a trend's range by its calendar, for a reader in a time zone.
type Span struct {
	calendar    Calendar
	zone, clock *time.Location
	// Times on clock, in UTC: the starts of the first bucket and of the one
	// after the last, and the current time.
	from, to, now time.Time
}

// Last returns the span of the last count buckets up to the one that holds
// now, in now's location.
func (c Calendar) Last(now time.Time, count int) Span {
	clock := c.clock(now.Location(), now)
	wall := localize.Wall(now, clock)
	current := c.start(wall)
	first := current
	for range count - 1 {
		first = c.start(first.Add(-time.Nanosecond))
	}

	return Span{calendar: c, zone: now.Location(), clock: clock, from: first, to: c.next(current), now: wall}
}

// Between returns the span from the bucket of from to the end of to's day, in
// now's location.
func (c Calendar) Between(from, to date.Date, now time.Time) Span {
	first, end := localize.At(from.In(time.UTC), now.Location()), localize.At(to.AddDays(1).In(time.UTC), now.Location())
	span := Span{calendar: c, zone: now.Location(), clock: c.clock(now.Location(), first)}
	span.now = localize.Wall(now, span.clock)
	if span.clock == span.zone {
		// A midnight that the clocks skip is still where the day starts.
		span.from, span.to = c.start(from.In(time.UTC)), to.AddDays(1).In(time.UTC)
	} else {
		span.from, span.to = localize.Wall(first, span.clock), localize.Wall(end, span.clock)
	}

	return span
}

// Bounds returns the moment that the span starts at and the moment after its
// last, as a column of moments compares them, or with ofDays, as a column of
// dates does.
func (s Span) Bounds(ofDays bool) (any, any) {
	from, to := localize.At(s.from, s.clock).UTC(), localize.At(s.to, s.clock).UTC()
	if ofDays {
		return FirstDay(from, s.zone), FirstDay(to, s.zone)
	}

	return from, to
}

// FirstDay returns the first day of zone that starts at a moment or later.
func FirstDay(at time.Time, zone *time.Location) date.Date {
	day := date.Of(at.In(zone))
	if localize.At(day.In(time.UTC), zone).Before(at) {
		return day.AddDays(1)
	}

	return day
}

// stretches returns the parts of the span over each of which its clock keeps
// its offset, none for a clock that keeps to UTC.
func (s Span) stretches() []dialect.Stretch {
	var stretches []dialect.Stretch
	shifts := false
	start, to := localize.At(s.from, s.clock), localize.At(s.to, s.clock)
	for start.Before(to) {
		_, until := start.ZoneBounds()
		if until.IsZero() || until.After(to) {
			until = to
		}
		_, offset := start.Zone()
		shifts = shifts || offset != 0
		if last := len(stretches) - 1; last >= 0 && stretches[last].Offset == offset {
			stretches[last].Until = until.UTC()
		} else {
			stretches = append(stretches, dialect.Stretch{Until: until.UTC(), Offset: offset})
		}
		start = until.In(s.clock)
	}
	if !shifts {
		return nil
	}

	return stretches
}

// Point is a bucket of a trend: its first moment, in the reader's location,
// the aggregate over its rows, 0 for a bucket without any, and whether it holds now, so that it is
// still filling.
type Point struct {
	Start     time.Time
	Aggregate float64
	Partial   bool
	// Filter is what a date filter takes to keep the bucket's rows: its first
	// and last day, or for a minute or an hour, its first and last minute.
	Filter string
}

type bucketRow struct {
	Bucket string           `db:"bucket"`
	Value  *numeric.Decimal `db:"aggregate"`
	Count  int64            `db:"counted"`
}

type bucket struct {
	start time.Time
	value numeric.Decimal
	count int64
}

// Dated is the rows that a trend buckets by their column Date, which holds
// days when OfDays is set. Within gives those whose date falls in a range, so
// that an index finds them.
type Dated struct {
	Within func(from, to any) Source
	Date   string
	OfDays bool
}

// Trend returns the aggregate over the rows in each bucket of span, with the
// one that holds the current moment marked partial.
func Trend(ctx context.Context, a Aggregate, span Span, dated Dated) ([]Point, error) {
	grain, date := span.calendar.grain(), dated.Date
	columns := []string{date}
	if a.Column != "" && a.Column != date {
		columns = append(columns, a.Column)
	}
	d := db.From(ctx).Dialect()
	value := "1"
	if a.Column != "" {
		value = d.Quote(a.Column)
	}
	rows := dated.Within(span.Bounds(dated.OfDays)).Select(columns...)
	key, args := dialect.Bucket(d, grain, d.Quote(date), span.shifts(dated.OfDays))
	bucketed := db.TableSub(rows, "halogen_rows").SelectRaw(key+" as bucket, "+value+" as value", args...)
	read, err := db.TableSub(bucketed, "halogen_buckets").
		SelectRaw("bucket, " + a.SQL("value") + " as aggregate, count(value) as counted").
		GroupBy("bucket").
		Get[bucketRow](ctx)
	if err != nil {
		return nil, err
	}
	buckets := make([]bucket, 0, len(read))
	for _, row := range read {
		parsed, err := row.parse(grain)
		if err != nil {
			return nil, err
		}
		buckets = append(buckets, parsed)
	}

	return span.fill(a, buckets, dated.OfDays), nil
}

// A week's rows come by day, which the points add up into the week that holds the day.
func (c Calendar) grain() schema.Interval {
	if c.Interval == schema.IntervalWeek {
		return schema.IntervalDay
	}

	return c.Interval
}

func (r bucketRow) parse(grain schema.Interval) (bucket, error) {
	start, err := dialect.ParseBucket(grain, r.Bucket)
	if err != nil {
		return bucket{}, fmt.Errorf("a trend's bucket %q: %w", r.Bucket, err)
	}
	value := numeric.FromInt(0)
	if r.Value != nil {
		value = *r.Value
	}

	return bucket{start: start, value: value, count: r.Count}, nil
}

// Owned is the rows that several records own: a query of them, and its
// qualified columns of the owner's key, of the date that buckets them, which
// holds days when OfDays is set, and of the value that an aggregate reads, ""
// for a count.
type Owned struct {
	Query              *db.Query
	Owner, Date, Value string
	OfDays             bool
}

type ownedBucketRow struct {
	Owner string `db:"owner"`
	bucketRow
}

// OwnedTrends returns, for each of keys in their order, the aggregate over
// the rows that it owns in each bucket of span, as one GROUP BY.
func OwnedTrends(ctx context.Context, a Aggregate, span Span, owned Owned, keys []any) ([][]float64, error) {
	d := db.From(ctx).Dialect()
	from, to := span.Bounds(owned.OfDays)
	value := "1"
	if owned.Value != "" {
		value = d.Quote(owned.Value)
	}
	grain := span.calendar.grain()
	key, args := dialect.Bucket(d, grain, d.Quote(owned.Date), span.shifts(owned.OfDays))
	dated := owned.Query.
		SelectRaw(d.Quote(owned.Owner)+" as owner, "+key+" as bucket, "+value+" as value", args...).
		WhereIn(owned.Owner, keys).
		WhereGe(owned.Date, from).
		WhereLt(owned.Date, to)
	read, err := db.TableSub(dated, "halogen_buckets").
		SelectRaw("owner, bucket, "+a.SQL("value")+" as aggregate, count(value) as counted").
		GroupBy("owner", "bucket").
		Get[ownedBucketRow](ctx)
	if err != nil {
		return nil, err
	}
	byOwner := map[string][]bucket{}
	for _, row := range read {
		parsed, err := row.parse(grain)
		if err != nil {
			return nil, err
		}
		byOwner[row.Owner] = append(byOwner[row.Owner], parsed)
	}
	lines := make([][]float64, len(keys))
	for i, key := range keys {
		points := span.fill(a, byOwner[fmt.Sprint(key)], owned.OfDays)
		lines[i] = make([]float64, len(points))
		for at, point := range points {
			lines[i][at] = point.Aggregate
		}
	}

	return lines, nil
}

// The stretches that shift a column of moments to the clock. A column of days is on it already.
func (s Span) shifts(ofDays bool) []dialect.Stretch {
	if ofDays {
		return nil
	}

	return s.stretches()
}

func (s Span) fill(a Aggregate, rows []bucket, ofDays bool) []Point {
	starts := make([]time.Time, len(rows))
	for i, row := range rows {
		at := row.start
		if ofDays {
			at = localize.Wall(localize.At(at, s.zone), s.clock)
		}
		starts[i] = s.calendar.start(at)
	}
	var points []Point
	for start := s.from; start.Before(s.to); start = s.calendar.next(start) {
		next := s.calendar.next(start)
		var own []bucket
		for i, row := range rows {
			if starts[i].Equal(start) {
				own = append(own, row)
			}
		}
		points = append(points, Point{
			Start:     localize.At(start, s.clock).In(s.zone),
			Aggregate: combine(a, own),
			Partial:   !s.now.Before(start) && s.now.Before(next),
			Filter:    s.filter(start, next),
		})
	}

	return points
}

func (s Span) filter(start, next time.Time) string {
	until := next
	if until.After(s.to) {
		until = s.to
	}
	if s.clock == s.zone {
		return start.Format(time.DateOnly) + ".." + until.AddDate(0, 0, -1).Format(time.DateOnly)
	}
	shown := func(at time.Time) string { return localize.At(at, s.clock).In(s.zone).Format("2006-01-02T15:04") }

	return shown(start) + ".." + shown(until.Add(-time.Minute))
}

// An exact average divides its parts' sums by their counts, rather than averaging their averages.
func combine(a Aggregate, rows []bucket) float64 {
	if a.Function == FunctionMin || a.Function == FunctionMax {
		// The least of no value is NULL, which isn't the least of all.
		rows = slices.DeleteFunc(slices.Clone(rows), func(row bucket) bool { return row.count == 0 })
	}
	if len(rows) == 0 {
		return 0
	}
	switch {
	case a.Function == FunctionMin:
		least := math.Inf(1)
		for _, row := range rows {
			least = math.Min(least, row.value.Float64())
		}
		return least
	case a.Function == FunctionMax:
		most := math.Inf(-1)
		for _, row := range rows {
			most = math.Max(most, row.value.Float64())
		}
		return most
	case a.IsExactAverage():
		total, count := numeric.FromInt(0), int64(0)
		for _, row := range rows {
			total, count = total.Add(row.value), count+row.count
		}
		if average := DecimalAverage(&total, count); average != nil {
			return average.Float64()
		}
		return 0
	case a.Function == FunctionAvg:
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

// MaxGroups is the most groups that a partition by a column's values shows,
// the last of them "Other" when the rows hold more values.
const MaxGroups = 50

// Named is a value of a column that names a group of a partition: its text,
// as the database gives it, and its label.
type Named struct {
	Value string
	Label string
}

// Grouped is the aggregate of each group of a partition, in the order of its
// names, and that of "Other", nil when it is 0.
type Grouped struct {
	Values []float64
	Other  *float64
}

type groupRow struct {
	Key   *string          `db:"grouped"`
	Value *numeric.Decimal `db:"aggregate"`
	Count int64            `db:"counted"`
}

// Groups returns the aggregate over the rows of source per value of the
// column by, as one GROUP BY: a group for each of the first MaxGroups - 1 of
// named, in its order, with 0 for a value that no row holds, and "Other" for
// the rows without a value, of a value that named lacks, and of the values
// past those. boolean reads the database's 1 and 0 as true and false.
func Groups(ctx context.Context, a Aggregate, source Source, by string, named []Named, boolean bool) (Grouped, error) {
	read, err := grouped(ctx, a, source, by)
	if err != nil {
		return Grouped{}, err
	}

	return arranged(a, read, named, boolean), nil
}

// The aggregate of source's rows per value of their column by, as one GROUP BY.
func grouped(ctx context.Context, a Aggregate, source Source, by string) ([]groupRow, error) {
	columns := []string{by}
	if a.Column != "" && a.Column != by {
		columns = append(columns, a.Column)
	}
	d := db.From(ctx).Dialect()
	value := "1"
	if a.Column != "" {
		value = d.Quote(a.Column)
	}

	return db.TableSub(source.Select(columns...), "halogen_rows").
		SelectRaw(d.Quote(by) + " as grouped, " + a.SQL(value) + " as aggregate, count(" + value + ") as counted").
		GroupBy(by).
		Get[groupRow](ctx)
}

// KeyGroup is the aggregate of the rows that relate one record, by the key that their foreign key holds, as the
// database gives it, nil for the rows that relate none.
type KeyGroup struct {
	Key   *string
	value numeric.Decimal
	count int64
}

// KeyGroups returns the aggregate of source's rows per value of their foreign key by, as one GROUP BY, in no order.
func KeyGroups(ctx context.Context, a Aggregate, source Source, by string) ([]KeyGroup, error) {
	read, err := grouped(ctx, a, source, by)
	if err != nil {
		return nil, err
	}
	groups := make([]KeyGroup, 0, len(read))
	for _, row := range read {
		group := KeyGroup{Key: row.Key, value: numeric.FromInt(0), count: row.Count}
		if row.Value != nil {
			group.value = *row.Value
		}
		groups = append(groups, group)
	}

	return groups, nil
}

// Value is the aggregate of the group's rows.
func (g KeyGroup) Value(a Aggregate) float64 {
	return combine(a, []bucket{{value: g.value, count: g.count}})
}

// Ranked returns the groups of a key, the most value first and then the least key, MaxGroups - 1 of them at most, and
// the rest: the groups past them and the rows that relate none.
func Ranked(a Aggregate, groups []KeyGroup) (top, rest []KeyGroup) {
	for _, group := range groups {
		if group.Key == nil {
			rest = append(rest, group)
		} else {
			top = append(top, group)
		}
	}
	slices.SortStableFunc(top, func(x, y KeyGroup) int {
		if order := cmp.Compare(y.Value(a), x.Value(a)); order != 0 {
			return order
		}
		return compareKeys(*x.Key, *y.Key)
	})
	if len(top) > MaxGroups-1 {
		rest = append(rest, top[MaxGroups-1:]...)
		top = top[:MaxGroups-1]
	}

	return top, rest
}

// Whole numbers compare as numbers, and any other keys as text.
func compareKeys(x, y string) int {
	a, errA := strconv.ParseInt(x, 10, 64)
	b, errB := strconv.ParseInt(y, 10, 64)
	if errA == nil && errB == nil {
		return cmp.Compare(a, b)
	}

	return strings.Compare(x, y)
}

// Other returns the aggregate of groups together, as "Other" shows it, nil when it is 0.
func Other(a Aggregate, groups []KeyGroup) *float64 {
	parts := make([]bucket, 0, len(groups))
	for _, group := range groups {
		parts = append(parts, bucket{value: group.value, count: group.count})
	}
	if other := combine(a, parts); other != 0 {
		return &other
	}

	return nil
}

func arranged(a Aggregate, read []groupRow, named []Named, boolean bool) Grouped {
	shown := named[:min(len(named), MaxGroups-1)]
	parts := make([][]bucket, len(shown))
	var rest []bucket
	for _, row := range read {
		part := bucket{value: numeric.FromInt(0), count: row.Count}
		if row.Value != nil {
			part.value = *row.Value
		}
		index := -1
		if row.Key != nil {
			key := *row.Key
			if boolean {
				key = booleanText(key)
			}
			for i, name := range shown {
				if name.Value == key {
					index = i
					break
				}
			}
		}
		if index < 0 {
			rest = append(rest, part)
			continue
		}
		parts[index] = append(parts[index], part)
	}
	grouped := Grouped{Values: make([]float64, len(shown))}
	for i, own := range parts {
		grouped.Values[i] = combine(a, own)
	}
	if other := combine(a, rest); other != 0 {
		grouped.Other = &other
	}

	return grouped
}

// The text of a stored boolean, which SQLite and MySQL keep as 1 and 0.
func booleanText(key string) string {
	switch key {
	case "1", "t", "true", "TRUE":
		return "true"
	case "0", "f", "false", "FALSE":
		return "false"
	}

	return key
}
