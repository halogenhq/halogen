package table

import (
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// LayoutComponent is a part of a table's columns layout: one of the table's
// columns, or a [Split], a [Stack] or a [Panel] of parts.
type LayoutComponent interface {
	layoutComponent()
}

func (c *column[C]) layoutComponent() {}

// Split sets its parts side by side, as a venue's photo beside its name and
// city, once the card is as wide as From sets, and one above the other below
// it. A part takes the width of its content, unless it is a column that
// grows into the width the others leave.
type Split struct {
	components []LayoutComponent
	from       schema.ContainerSize
}

// NewSplit returns a split of components, columns of the table and layouts.
func NewSplit(components ...LayoutComponent) *Split {
	return &Split{components: components}
}

// From sets the parts side by side only once the card is size wide, as
// schema.ContainerSizeMD, and one above the other in a narrower one.
func (s *Split) From(size schema.ContainerSize) *Split {
	s.from = size

	return s
}

func (*Split) layoutComponent() {}

// Stack sets its parts one above the other, as a venue's name over its
// city.
type Stack struct {
	components []LayoutComponent
	alignment  schema.Alignment
}

// NewStack returns a stack of components, columns of the table and
// layouts.
func NewStack(components ...LayoutComponent) *Stack {
	return &Stack{components: components}
}

// Alignment aligns the parts across the stack, as schema.AlignmentEnd for a
// stack at the end of a split.
func (s *Stack) Alignment(alignment schema.Alignment) *Stack {
	s.alignment = alignment

	return s
}

func (*Stack) layoutComponent() {}

// Panel sets its parts on a surface of their own, under the record's other
// parts, for details that a reader opens when they need them, such as a
// subscriber's contact details.
type Panel struct {
	components  []LayoutComponent
	collapsible bool
	collapsed   bool
}

// NewPanel returns a panel of components, columns of the table and layouts.
func NewPanel(components ...LayoutComponent) *Panel {
	return &Panel{components: components}
}

// Collapsible lets the user collapse and expand the panel, which starts
// expanded.
func (p *Panel) Collapsible() *Panel {
	p.collapsible = true

	return p
}

// Collapsed starts the panel collapsed, behind a button that expands it.
func (p *Panel) Collapsed() *Panel {
	p.collapsible, p.collapsed = true, true

	return p
}

func (*Panel) layoutComponent() {}

// ColumnGroup is a heading over some of a table's columns, as "Publishing"
// over a post's published flag, its publication date and its expiry, which
// [Table.ColumnGroup] adds after the table's other columns.
type ColumnGroup struct {
	label      string
	columns    []Column
	alignment  schema.Alignment
	wrapHeader bool
}

// NewColumnGroup returns a group of columns headed by label.
func NewColumnGroup(label string, columns ...Column) *ColumnGroup {
	return &ColumnGroup{label: label, columns: columns}
}

// Alignment aligns the heading over its columns, as schema.AlignmentStart.
// It is centered by default.
func (g *ColumnGroup) Alignment(alignment schema.Alignment) *ColumnGroup {
	g.alignment = alignment

	return g
}

// WrapHeader wraps the heading onto more lines rather than widen its
// columns for it.
func (g *ColumnGroup) WrapHeader() *ColumnGroup {
	g.wrapHeader = true

	return g
}

// ColumnsLayout lays each record out as a card of parts, columns and the
// [Split], [Stack] and [Panel] layouts of them, on every screen, rather than
// as a row of cells. The table then has no header, and sorts through a
// select. The layout's columns join the table's columns after the ones it
// already has.
func (t *Table) ColumnsLayout(parts ...LayoutComponent) *Table {
	t.layout = append(t.layout, parts...)
	for _, part := range parts {
		t.columns = append(t.columns, layoutColumns(part)...)
	}

	return t
}

// ColumnGroup adds the columns of group after the table's other columns,
// under its heading.
func (t *Table) ColumnGroup(group *ColumnGroup) *Table {
	t.columnGroups = append(t.columnGroups, group)
	t.columns = append(t.columns, group.columns...)

	return t
}

// layoutColumns returns the columns that part holds, in order.
func layoutColumns(part LayoutComponent) []Column {
	var parts []LayoutComponent
	switch part := part.(type) {
	case Column:
		return []Column{part}
	case *Split:
		parts = part.components
	case *Stack:
		parts = part.components
	case *Panel:
		parts = part.components
	}
	var columns []Column
	for _, part := range parts {
		columns = append(columns, layoutColumns(part)...)
	}

	return columns
}

// columnsLayout returns parts as the schema lays them out, each column by
// the name that names gives it, without a column that the table leaves out
// and the layouts that are left without one.
func columnsLayout(parts []LayoutComponent, names map[Column]string) []schema.ColumnLayout {
	layout := make([]schema.ColumnLayout, 0, len(parts))
	for _, part := range parts {
		var laid schema.ColumnLayout
		switch part := part.(type) {
		case Column:
			name, ok := names[part]
			if !ok {
				continue
			}
			laid = schema.ColumnLayout{Type: schema.ColumnLayoutTypeColumn, Name: &name}
		case *Split:
			laid = schema.ColumnLayout{Type: schema.ColumnLayoutTypeSplit, Components: columnsLayout(part.components, names), From: part.from}
		case *Stack:
			laid = schema.ColumnLayout{Type: schema.ColumnLayoutTypeStack, Components: columnsLayout(part.components, names), Alignment: part.alignment}
		case *Panel:
			laid = schema.ColumnLayout{Type: schema.ColumnLayoutTypePanel, Components: columnsLayout(part.components, names)}
			if part.collapsible {
				laid.Collapsible = new(true)
			}
			if part.collapsed {
				laid.Collapsed = new(true)
			}
		default:
			continue
		}
		layout = append(layout, laid)
	}

	return bind.ShownLayout(layout, func(string) bool { return true })
}

// columnGroups returns the table's groups as the schema heads them, over
// the columns that names gives names to, without the groups left without
// one.
func columnGroups(groups []*ColumnGroup, names map[Column]string) []schema.ColumnGroup {
	var headed []schema.ColumnGroup
	for _, group := range groups {
		heading := schema.ColumnGroup{Label: group.label, Columns: []string{}, Alignment: group.alignment}
		if group.wrapHeader {
			heading.WrapHeader = new(true)
		}
		for _, column := range group.columns {
			if name, ok := names[column]; ok {
				heading.Columns = append(heading.Columns, name)
			}
		}
		headed = append(headed, heading)
	}

	return bind.ShownColumnGroups(headed, func(string) bool { return true })
}
