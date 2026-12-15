package form

import (
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Grid lays its components out in as many of its columns as its container
// fits, two unless it sets others, each component spanning one unless it
// sets its ColumnSpan.
type Grid struct {
	layout[*Grid]

	columns     schema.Responsive[int]
	inlineLabel bool
	components  []Component
}

// NewGrid returns a grid of two columns:
//
//	form.NewGrid().Columns(3).Schema(form.NewTextInput(&p.Title), form.NewTextInput(&p.Slug))
func NewGrid() *Grid {
	g := &Grid{columns: grid.Columns(2)}
	g.self = g

	return g
}

// Schema adds components to the grid.
func (g *Grid) Schema(components ...Component) *Grid {
	g.components = append(g.components, components...)

	return g
}

// Columns lays the grid out in as many of columns as its container fits, one
// on a narrow screen.
func (g *Grid) Columns(columns int) *Grid {
	g.columns = grid.Columns(columns)

	return g
}

// ResponsiveColumns lays the grid out in columns that follow the container's
// size.
func (g *Grid) ResponsiveColumns(columns schema.Responsive[int]) *Grid {
	g.columns = grid.Counts(columns)

	return g
}

// InlineLabel puts the labels of the fields inside beside their inputs,
// unless a nested layout says otherwise, from the sm container size up.
func (g *Grid) InlineLabel() *Grid {
	g.inlineLabel = true

	return g
}

func (g *Grid) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := g.visibility(probe, outer, "a grid")
	children, inputs, childErr := bindChildren(probe, shown, "a grid", g.components)

	return builtin(schema.BuiltinComponent{Grid: &schema.Grid{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: g.columnOrder,
		ColumnSpan:  g.columnSpan,
		ColumnStart: g.columnStart,
		Columns:     g.columns,
		InlineLabel: optional.Of(g.inlineLabel),
	}}, inputs, err, childErr)
}

// Group lays its components out without any chrome, in one column unless it
// sets more, as a column of a [Flex] row or components that show and hide
// together.
type Group struct {
	layout[*Group]

	columns     *schema.Responsive[int]
	inlineLabel bool
	withoutGrow bool
	components  []Component
}

// NewGroup returns a group of one column:
//
//	form.NewGroup().VisibleWhen(form.Field(&p.Published).IsTrue()).Schema(form.NewDateTimePicker(&p.PublishedAt))
func NewGroup() *Group {
	g := &Group{}
	g.self = g

	return g
}

// Schema adds components to the group.
func (g *Group) Schema(components ...Component) *Group {
	g.components = append(g.components, components...)

	return g
}

// Columns lays the group out in as many of columns as its container fits,
// one on a narrow screen.
func (g *Group) Columns(columns int) *Group {
	g.columns = new(grid.Columns(columns))

	return g
}

// ResponsiveColumns lays the group out in columns that follow the
// container's size.
func (g *Group) ResponsiveColumns(columns schema.Responsive[int]) *Group {
	g.columns = new(grid.Counts(columns))

	return g
}

// InlineLabel puts the labels of the fields inside beside their inputs,
// unless a nested layout says otherwise, from the sm container size up.
func (g *Group) InlineLabel() *Group {
	g.inlineLabel = true

	return g
}

// WithoutGrow keeps the fixed width of an aside in a [Flex] row, rather than
// taking the room that the row leaves.
func (g *Group) WithoutGrow() *Group {
	g.withoutGrow = true

	return g
}

func (g *Group) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := g.visibility(probe, outer, "a group")
	children, inputs, childErr := bindChildren(probe, shown, "a group", g.components)

	return builtin(schema.BuiltinComponent{Group: &schema.Group{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: g.columnOrder,
		ColumnSpan:  g.columnSpan,
		ColumnStart: g.columnStart,
		Columns:     g.columns,
		Grow:        grows(g.withoutGrow),
		InlineLabel: optional.Of(g.inlineLabel),
	}}, inputs, err, childErr)
}

// Flex lays its components out in a row once its container is wide enough,
// and under one another below that. In the row, a [Section] or a [Group]
// WithoutGrow keeps the fixed width of an aside, and the others share the
// room that is left, as a main column and a sidebar do.
type Flex struct {
	layout[*Flex]

	from       schema.ContainerSize
	components []Component
}

// NewFlex returns a row that its components always sit in, unless From sets
// the container size it starts at:
//
//	form.NewFlex().From(schema.ContainerSize4XL).Schema(main, form.NewGroup().WithoutGrow().Schema(aside))
func NewFlex() *Flex {
	f := &Flex{}
	f.self = f

	return f
}

// Schema adds components to the row.
func (f *Flex) Schema(components ...Component) *Flex {
	f.components = append(f.components, components...)

	return f
}

// From sets the container size from which the components sit in a row.
func (f *Flex) From(size schema.ContainerSize) *Flex {
	f.from = size

	return f
}

func (f *Flex) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := f.visibility(probe, outer, "a flex row")
	children, inputs, childErr := bindChildren(probe, shown, "a flex row", f.components)

	return builtin(schema.BuiltinComponent{Flex: &schema.Flex{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: f.columnOrder,
		ColumnSpan:  f.columnSpan,
		ColumnStart: f.columnStart,
		From:        f.from,
	}}, inputs, err, childErr)
}

// FusedGroup fuses fields into one control under one label, such as a postal
// code and a city: they sit side by side in one box, each named by its own
// label for assistive technology alone, and their errors show under the box
// together.
type FusedGroup struct {
	layout[*FusedGroup]

	label      string
	columns    *schema.Responsive[int]
	components []Component
}

// NewFusedGroup returns fused fields under label, each taking a column of
// the row unless Columns sets the row's columns:
//
//	form.NewFusedGroup("Postal code and city").Columns(3).Schema(form.NewTextInput(&v.PostalCode), form.NewTextInput(&v.City).ColumnSpan(2))
func NewFusedGroup(label string) *FusedGroup {
	g := &FusedGroup{label: label}
	g.self = g

	return g
}

// Schema adds fields to the group.
func (g *FusedGroup) Schema(components ...Component) *FusedGroup {
	g.components = append(g.components, components...)

	return g
}

// Columns sets the columns of the fields' row, as many of columns as its
// container fits.
func (g *FusedGroup) Columns(columns int) *FusedGroup {
	g.columns = new(grid.Columns(columns))

	return g
}

// ResponsiveColumns sets the columns of the fields' row by the container's
// size.
func (g *FusedGroup) ResponsiveColumns(columns schema.Responsive[int]) *FusedGroup {
	g.columns = new(grid.Counts(columns))

	return g
}

func (g *FusedGroup) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q fused group", g.label)
	shown, err := g.visibility(probe, outer, what)
	children, inputs, childErr := bindChildren(probe, shown, what, g.components)

	return builtin(schema.BuiltinComponent{FusedGroup: &schema.FusedGroup{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: g.columnOrder,
		ColumnSpan:  g.columnSpan,
		ColumnStart: g.columnStart,
		Columns:     g.columns,
		Label:       g.label,
	}}, inputs, err, childErr)
}
