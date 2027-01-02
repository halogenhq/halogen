package table

import (
	"context"
	"errors"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/progress"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// ProgressColumn shows a number as a bar that fills as it nears a maximum,
// beside both as text, as "6 of 80". A value above the maximum fills the bar
// and one below zero leaves it empty, and the text keeps the value as it is.
// A record whose maximum is zero or nothing shows the value alone.
//
// Max, MaxValue or MaxFunc sets the maximum, without which the panel doesn't
// register.
type ProgressColumn struct {
	column[*ProgressColumn]

	bar         progress.Bar
	placeholder string
	summaries   []summary
	cells       cells
}

// NewProgressColumn returns a column that shows the number that field, a
// pointer to a field of the probe that the resource's table function
// receives, holds as a bar:
//
//	table.NewProgressColumn(&p.ReservedSeats).Max(&p.Capacity).LowerIsBetter()
func NewProgressColumn[V any](field *V) *ProgressColumn {
	c := &ProgressColumn{}
	c.column = newColumn(c, field)

	return c
}

// NewCountProgressColumn returns a column that shows how many records
// relation relates to each record as a bar, as [NewCountTextColumn] shows
// them as text:
//
//	table.NewCountProgressColumn(&p.Deliveries).MaxFunc(func(issue *models.Issue) float64 { return float64(issue.Readers) })
func NewCountProgressColumn[R any](relation *R) *ProgressColumn {
	c := &ProgressColumn{}
	c.column = newColumn(c, relation)
	c.kind = kindCount

	return c
}

// NewSumProgressColumn returns a column that shows the sum of column over
// the records that relation relates to each record as a bar, as
// [NewSumTextColumn] shows it as text.
func NewSumProgressColumn[T, R, V any](relation *T, column func(record *R) *V) *ProgressColumn {
	c := &ProgressColumn{}
	c.column = newColumn(c, relation)
	c.kind = kindSum
	c.relates(bind.RelatedBy(column))

	return c
}

// Max fills the bar at the record's value of the column of field, a pointer
// to a field of the probe, as a meetup's capacity fills the bar of its
// reserved seats. A user from whom the table withholds that column sees the
// value alone.
func (c *ProgressColumn) Max[V any](field *V) *ProgressColumn {
	c.bar.FillAtField(field)

	return c
}

// MaxValue fills the bar at value, which is above zero, on every record, as
// 100 for a percentage.
func (c *ProgressColumn) MaxValue(value float64) *ProgressColumn {
	c.bar.FillAt(value)

	return c
}

// MaxFunc fills the bar at the number that value returns for each record, or
// shows the column's value alone for 0. The list runs it on the server, for
// every user who sees the column.
func (c *ProgressColumn) MaxFunc[M any](value func(record *M) float64) *ProgressColumn {
	c.bar.FillWith(reflect.TypeFor[M](), func(record any) float64 { return value(rows.As[M](record)) })

	return c
}

// Color sets the color of the bar below its Thresholds. A bar with neither
// is schema.ColorPrimary, and schema.ColorSuccess once it is full.
func (c *ProgressColumn) Color(color schema.Color) *ProgressColumn {
	c.bar.Color = color

	return c
}

// Thresholds colors the bar from a share of its maximum up, as
// table.ProgressThreshold(50, schema.ColorWarning) gives it. The highest
// share that the value reaches wins, and a later color of a share replaces
// the earlier one.
func (c *ProgressColumn) Thresholds(thresholds ...schema.ProgressThreshold) *ProgressColumn {
	c.bar.Thresholds = progress.AddThresholds(c.bar.Thresholds, thresholds)

	return c
}

// LowerIsBetter warns as the bar fills, for a value that is worse the closer
// it is to its maximum, such as a quota: schema.ColorWarning from 75% and
// schema.ColorDanger once it is full.
func (c *ProgressColumn) LowerIsBetter() *ProgressColumn {
	return c.Thresholds(progress.LowerIsBetter...)
}

// Placeholder sets the text of a cell without a value.
func (c *ProgressColumn) Placeholder[T i18n.Words](placeholder T) *ProgressColumn {
	var key *i18n.Label
	c.placeholder, key = messages.WordsOf(placeholder)
	c.texts.set("placeholder", key)

	return c
}

// TooltipFunc shows the text that tooltip returns for each record on hover
// or focus of its cell, or none for "". The list runs it on the server, for
// each row.
func (c *ProgressColumn) TooltipFunc[M any](tooltip func(ctx context.Context, record *M) string) *ProgressColumn {
	c.cells.over(reflect.TypeFor[M](), "TooltipFunc")
	c.cells.tooltip = func(ctx context.Context, record any) string { return tooltip(ctx, rows.As[M](record)) }

	return c
}

// DescriptionFunc shows the text that description returns for each record
// below its bar, smaller and muted, or none for "". The list runs it on the
// server, for each row.
func (c *ProgressColumn) DescriptionFunc[M any](description func(ctx context.Context, record *M) string) *ProgressColumn {
	c.cells.over(reflect.TypeFor[M](), "DescriptionFunc")
	c.cells.description = func(ctx context.Context, record any) string { return description(ctx, rows.As[M](record)) }

	return c
}

// ProgressThreshold returns the color of a progress bar from percent of its
// maximum up.
func ProgressThreshold(percent int, color schema.Color) schema.ProgressThreshold {
	return schema.ProgressThreshold{From: int64(percent), Color: color}
}

func (c *ProgressColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	fixed, maximum, barErr := c.bar.Bind(probe, shown.field.Column, shown.field.Type)
	summarizers, summaries, summaryErr := bindSummaries(shown.field, c.kind, c.summaries)
	cell, err := c.cells.state(probe, shown.field.Column)
	bar := &schema.ProgressColumn{
		ColumnBase:  base,
		MaxValue:    fixed,
		Color:       c.bar.Color,
		Thresholds:  c.bar.Thresholds,
		Placeholder: optional.Of(c.placeholder),
		Summarizers: summarizers,
	}

	return bound{base: &bar.ColumnBase, label: c.shownLabel(), source: shown, builtin: schema.BuiltinColumn{ProgressColumn: bar}, cell: cell, maximum: maximum, summaries: summaries}, errors.Join(barErr, summaryErr, err)
}
