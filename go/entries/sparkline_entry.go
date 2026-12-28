package entries

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/sparkline"
	"halogenhq.dev/halogen/schema"
)

// SparklineEntry draws the record's numbers, in the order of time, as a line
// without axes, as a table's SparklineColumn does. An infolist alone holds
// it.
type SparklineEntry struct {
	entry[*SparklineEntry]

	color schema.Color
}

// NewSparklineEntry returns an entry that draws the records that relation, a
// pointer to the probe's field of a relationship to several, relates to the
// record, per bucket of date, their date column:
//
//	entries.NewSparklineEntry(&v.Meetups, func(m *models.Meetup) *db.Timestamp { return &m.StartsAt }).Per(schema.IntervalMonth).Last(12)
//
// It draws how many there are, unless Sum, Avg, Min or Max computes a column
// of theirs. When the panel has a resource of the related records, the entry
// reads those that the user reaches through it, and shows its placeholder to
// a user who may not list them.
func NewSparklineEntry[R, V any](relation *[]R, date func(record *R) *V) *SparklineEntry {
	e := &SparklineEntry{}
	e.ofTrend(e, e.bindEntry, sparkline.Of(relation, date))

	return e
}

// NewLoadedSparklineEntry returns an entry that draws the numbers that load
// reads for the record, under name, which also gives the default label, as
// [NewLoadedTextEntry] shows a value. One function serves it and
// table.NewLoadedSparklineColumn.
func NewLoadedSparklineEntry[M any, K comparable](name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K][]float64, error)) *SparklineEntry {
	e := &SparklineEntry{}
	ofLoaded(&e.entry, e, e.bindEntry, name, key, load)

	return e
}

// Count draws how many related records each bucket holds, which is the
// default.
func (e *SparklineEntry) Count() *SparklineEntry {
	return e.compute("Count", rows.FunctionCount, bind.RelatedColumns{})
}

// Sum draws the sum of column, a column of the related model, over the
// related records of each bucket.
func (e *SparklineEntry) Sum[R, V any](column func(record *R) *V) *SparklineEntry {
	return e.compute("Sum", rows.FunctionSum, bind.RelatedBy(column))
}

// Avg draws the average of column over the related records of each bucket.
func (e *SparklineEntry) Avg[R, V any](column func(record *R) *V) *SparklineEntry {
	return e.compute("Avg", rows.FunctionAvg, bind.RelatedBy(column))
}

// Min draws the smallest value of column among the related records of each
// bucket.
func (e *SparklineEntry) Min[R, V any](column func(record *R) *V) *SparklineEntry {
	return e.compute("Min", rows.FunctionMin, bind.RelatedBy(column))
}

// Max draws the largest value of column among the related records of each
// bucket.
func (e *SparklineEntry) Max[R, V any](column func(record *R) *V) *SparklineEntry {
	return e.compute("Max", rows.FunctionMax, bind.RelatedBy(column))
}

// Per buckets the related records per interval, a day unless set. A week
// starts on Monday, and a day at midnight in the time zone that the page
// shows its dates in, as a widgets.Trend's does.
func (e *SparklineEntry) Per(interval schema.Interval) *SparklineEntry {
	return e.trended("Per", func(trend *sparkline.Trend) { trend.Per(interval) })
}

// Last draws the last count buckets, the current one included: the last 30
// unless set. A bucket without records is 0.
func (e *SparklineEntry) Last(count int) *SparklineEntry {
	return e.trended("Last", func(trend *sparkline.Trend) { trend.Last(count) })
}

func (e *SparklineEntry) compute(setter string, function rows.Function, column bind.RelatedColumns) *SparklineEntry {
	return e.trended(setter, func(trend *sparkline.Trend) { trend.Compute(function, column) })
}

func (e *SparklineEntry) trended(setter string, set func(trend *sparkline.Trend)) *SparklineEntry {
	if e.trend == nil {
		e.problems = append(e.problems, fmt.Errorf("the %s entry loads its numbers, which %s doesn't change: take the setter out", e.name, setter))
		return e
	}
	set(e.trend)

	return e
}

// Color sets the color of the line, schema.ColorPrimary unless set.
func (e *SparklineEntry) Color(color schema.Color) *SparklineEntry {
	e.color = color

	return e
}

func (e *SparklineEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}

	return e.finish(probe, b, schema.BuiltinComponent{SparklineEntry: &schema.SparklineEntry{EntryBase: b.base, Color: e.color}}, err)
}
