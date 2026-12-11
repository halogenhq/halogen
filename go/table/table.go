// Package table builds a resource's list from columns over its model's
// columns. Each column takes a pointer to a field of the probe that the
// resource's table function receives, such as table.NewTextColumn(&p.Name),
// which the panel resolves to the column when it registers.
package table

import (
	"errors"
	"fmt"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// defaultPageSizes are the page sizes that a table offers, the first being
// the default.
var defaultPageSizes = []int{10, 25, 50, 100}

const (
	// maxSelectableRecords is how many records a selection holds at most.
	maxSelectableRecords = 1000
	// filtersFormColumns are the columns of the filters' form, as many of
	// which show as its container fits.
	filtersFormColumns = 4
	// cardMeta is how many columns a record's card shows at its foot.
	cardMeta = 2
)

// Table is a resource's list: its columns, which its query string searches
// and sorts.
type Table struct {
	columns []Column
}

// Column is a column of a table, such as a [TextColumn].
type Column interface {
	// bind resolves the column's field over probe.
	bind(probe *bind.Probe) (*schema.TextColumn, error)
}

// New returns a table of columns.
func New(columns ...Column) *Table {
	return &Table{columns: columns}
}

// BindTable resolves the table's columns over probe, the value that the
// resource's table function received, for records whose title is the column
// title, if any. The panel calls it when it registers, and fails with every
// column that isn't one of the model's.
func (t *Table) BindTable(probe *bind.Probe, title string) (bind.Table, error) {
	table := bind.Table{PageSizes: defaultPageSizes}
	var columns []*schema.TextColumn
	var problems []error
	for i, declared := range t.columns {
		column, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the table's column %d: %w", i+1, err))
			continue
		}
		if slices.ContainsFunc(columns, func(other *schema.TextColumn) bool { return other.Name == column.Name }) {
			problems = append(problems, fmt.Errorf("the table has two columns of %s's %s column: keep one", probe.Model(), column.Name))
			continue
		}
		if column.Sortable {
			table.Sortable = append(table.Sortable, column.Name)
		}
		if column.Searchable {
			table.Searchable = append(table.Searchable, column.Name)
		}
		columns = append(columns, column)
	}
	placeOnCards(columns, title)

	table.Schema = schema.Table{
		Columns:                     []schema.Column{},
		Filters:                     []schema.Filter{},
		HeaderActions:               []schema.ActionItem{},
		RecordActions:               []schema.ActionItem{},
		ToolbarActions:              []schema.ActionItem{},
		CreateAnother:               new(true),
		PaginationPageOptions:       wideInts(defaultPageSizes),
		DefaultPaginationPageOption: int64(defaultPageSizes[0]),
		MaxSelectableRecords:        maxSelectableRecords,
		FiltersLayout:               schema.FiltersLayoutDropdown,
		FiltersFormColumns:          grid.Columns(filtersFormColumns),
		FiltersFormWidth:            schema.WidthSM,
	}
	if len(table.Searchable) > 0 {
		table.Schema.Searchable = new(true)
	}
	for _, column := range columns {
		column, err := schema.ColumnOf(schema.BuiltinColumn{TextColumn: column})
		if err != nil {
			problems = append(problems, err)
			continue
		}
		table.Schema.Columns = append(table.Schema.Columns, column)
	}

	return table, errors.Join(problems...)
}

// placeOnCards gives columns their places on a record's card, which shows the
// record where the table's container is too narrow for its rows, unless one
// of them takes a place itself: the column title, or else the first text
// column that isn't a badge, as the card's title; the first badge as its
// badge; and the two columns that show at first after the title as its meta.
// The others stay off the card.
func placeOnCards(columns []*schema.TextColumn, title string) {
	if slices.ContainsFunc(columns, func(column *schema.TextColumn) bool { return column.Card != "" }) {
		return
	}
	badge := func(column *schema.TextColumn) bool { return column.Badge != nil && *column.Badge }
	titled := slices.IndexFunc(columns, func(column *schema.TextColumn) bool { return title != "" && column.Name == title })
	if titled < 0 {
		titled = slices.IndexFunc(columns, func(column *schema.TextColumn) bool { return !badge(column) })
	}
	if titled >= 0 {
		columns[titled].Card = schema.CardRoleTitle
	}
	if first := slices.IndexFunc(columns, func(column *schema.TextColumn) bool { return column.Card == "" && badge(column) }); first >= 0 {
		columns[first].Card = schema.CardRoleBadge
	}
	// The columns that follow the title say most about it; a key or a date
	// before it, the least.
	placed := 0
	for i := range columns {
		column := columns[(titled+1+i)%len(columns)]
		hidden := column.ToggledHiddenByDefault != nil && *column.ToggledHiddenByDefault
		if placed == cardMeta || column.Card != "" || hidden {
			continue
		}
		column.Card = schema.CardRoleMeta
		placed++
	}
}

// wideInts returns sizes as the schema's integers.
func wideInts(sizes []int) []int64 {
	wide := make([]int64, 0, len(sizes))
	for _, size := range sizes {
		wide = append(wide, int64(size))
	}

	return wide
}
