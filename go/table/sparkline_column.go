package table

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/sparkline"
	"halogenhq.dev/halogen/schema"
)

// SparklineColumn draws a record's numbers, in the order of time, as a line
// without axes: how its related records come in, or numbers that another
// service holds. The list can't sort or search it, and an export leaves it
// out.
type SparklineColumn struct {
	column[*SparklineColumn]

	color       schema.Color
	placeholder string
}

// NewSparklineColumn returns a column that draws the records that relation,
// a pointer to the probe's field of a relationship to several, relates to
// each record, per bucket of date, their date column:
//
//	table.NewSparklineColumn(&p.Posts, func(p *models.Post) **db.Timestamp { return &p.PublishedAt }).Per(schema.IntervalWeek).Last(12)
//
// It draws how many there are, unless Sum, Avg, Min or Max computes a column
// of theirs. One query reads the values of every record of the page. The
// column is named after both, posts_trend_published_at, so a table has one
// trend of a relationship by a date.
func NewSparklineColumn[R, V any](relation *[]R, date func(record *R) *V) *SparklineColumn {
	c := &SparklineColumn{}
	c.column = newColumn(c, relation)
	c.kind, c.trend = kindTrend, sparkline.Of(relation, date)

	return c
}

// NewLoadedSparklineColumn returns a column that draws the numbers that load
// reads at once for the records of a page, under name, which also gives the
// default label, as [NewLoadedTextColumn] shows a value. The cell shows a
// placeholder until the table shows and asks for them:
//
//	table.NewLoadedSparklineColumn("page_views", func(p *models.Post) int64 { return p.ID }, analytics.DailyViews)
func NewLoadedSparklineColumn[M any, K comparable](name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K][]float64, error)) *SparklineColumn {
	c := &SparklineColumn{}
	c.column = NewLoadedTextColumn(name, key, load).forSparkline(c)

	return c
}

func (c *TextColumn) forSparkline(self *SparklineColumn) column[*SparklineColumn] {
	return column[*SparklineColumn]{self: self, site: c.site, kind: c.kind, name: c.name, model: c.model, computed: c.computed, state: c.state, load: c.load}
}

// Count draws how many related records each bucket holds, which is the
// default.
func (c *SparklineColumn) Count() *SparklineColumn {
	return c.compute("Count", rows.FunctionCount, bind.RelatedColumns{})
}

// Sum draws the sum of column, a column of the related model, over the
// related records of each bucket.
func (c *SparklineColumn) Sum[R, V any](column func(record *R) *V) *SparklineColumn {
	return c.compute("Sum", rows.FunctionSum, bind.RelatedBy(column))
}

// Avg draws the average of column over the related records of each bucket.
func (c *SparklineColumn) Avg[R, V any](column func(record *R) *V) *SparklineColumn {
	return c.compute("Avg", rows.FunctionAvg, bind.RelatedBy(column))
}

// Min draws the smallest value of column among the related records of each
// bucket.
func (c *SparklineColumn) Min[R, V any](column func(record *R) *V) *SparklineColumn {
	return c.compute("Min", rows.FunctionMin, bind.RelatedBy(column))
}

// Max draws the largest value of column among the related records of each
// bucket.
func (c *SparklineColumn) Max[R, V any](column func(record *R) *V) *SparklineColumn {
	return c.compute("Max", rows.FunctionMax, bind.RelatedBy(column))
}

// Per buckets the related records per interval, a day unless set. A week
// starts on Monday, and a day at midnight in the time zone that the page
// shows its dates in, as a widgets.Trend's does.
func (c *SparklineColumn) Per(interval schema.Interval) *SparklineColumn {
	return c.trended("Per", func(trend *sparkline.Trend) { trend.Per(interval) })
}

// Last draws the last count buckets, the current one included: the last 30
// unless set. A bucket without records is 0.
func (c *SparklineColumn) Last(count int) *SparklineColumn {
	return c.trended("Last", func(trend *sparkline.Trend) { trend.Last(count) })
}

func (c *SparklineColumn) compute(setter string, function rows.Function, column bind.RelatedColumns) *SparklineColumn {
	return c.trended(setter, func(trend *sparkline.Trend) { trend.Compute(function, column) })
}

func (c *SparklineColumn) trended(setter string, set func(trend *sparkline.Trend)) *SparklineColumn {
	if c.trend == nil {
		c.problems = append(c.problems, fmt.Errorf("the %s column loads its numbers, which %s doesn't change: take the setter out", c.name, setter))
		return c
	}
	set(c.trend)

	return c
}

// Color sets the color of the line, schema.ColorPrimary unless set.
func (c *SparklineColumn) Color(color schema.Color) *SparklineColumn {
	c.color = color

	return c
}

// Placeholder sets the text of a cell without numbers.
func (c *SparklineColumn) Placeholder[T i18n.Words](placeholder T) *SparklineColumn {
	var key *i18n.Label
	c.placeholder, key = messages.WordsOf(placeholder)
	c.texts.set("placeholder", key)

	return c
}

func (c *SparklineColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	line := &schema.SparklineColumn{ColumnBase: base, Color: c.color, Placeholder: optional.Of(c.placeholder)}
	if shown.computed != nil {
		shown.computed.Lazy = true
		line.Lazy = new(true)
	}

	return bound{base: &line.ColumnBase, label: c.shownLabel(), source: shown, builtin: schema.BuiltinColumn{SparklineColumn: line}}, nil
}

func (c *column[Self]) trendSource(probe *bind.Probe) (source, error) {
	trend, err := c.trend.Bind(probe)
	if err != nil {
		return source{}, err
	}
	if c.sortable || c.searchable {
		return source{}, fmt.Errorf("the %s column draws related records, which the list neither sorts nor searches by: leave Sortable and Searchable off", trend.Field.Column)
	}

	return source{field: trend.Field, trend: &trend}, nil
}
