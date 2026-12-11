// Package table builds a resource's list from columns over its model's
// columns. Each column takes a pointer to a field of the probe that the
// resource's table function receives, such as table.NewTextColumn(&p.Name),
// which the panel resolves to the column when it registers.
package table

import (
	"errors"
	"fmt"
	"slices"
	"time"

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

// SortDirection is the direction of a table's sort.
type SortDirection int

// The directions of a sort.
const (
	// From the lowest value up.
	SortDirectionAsc SortDirection = iota + 1
	// From the highest value down.
	SortDirectionDesc
)

// Sort is a level of a table's default sort: a column and the direction
// that it sorts the records in, which [Table.DefaultSortBy] takes.
type Sort struct {
	field     any
	direction SortDirection
}

// NewSort returns the level of a default sort by the column of field, a
// pointer to a field of the probe, in direction:
//
//	table.NewSort(&p.PublishedAt, table.SortDirectionDesc)
func NewSort[V any](field *V, direction SortDirection) *Sort {
	return &Sort{field: field, direction: direction}
}

// Table is a resource's list: its columns, which its query string searches
// and sorts, its filters and tabs, and how it pages.
type Table struct {
	columns          []Column
	filters          []Filter
	tabs             []*Tab
	searchable       []any
	defaultSort      []*Sort
	poll             time.Duration
	pageSizes        []int
	cursor           bool
	emptyHeading     string
	emptyDescription string
	emptyIcon        schema.Icon
	problems         []error
}

// Column is a column of a table, such as a [TextColumn].
type Column interface {
	// bind resolves the column's field over probe.
	bind(probe *bind.Probe) (bound, error)
}

// New returns a table of columns.
func New(columns ...Column) *Table {
	return &Table{columns: columns}
}

// Filters adds filters above the list.
func (t *Table) Filters(filters ...Filter) *Table {
	t.filters = append(t.filters, filters...)

	return t
}

// Tabs adds tabs above the list, the first of which it opens on.
func (t *Table) Tabs(tabs ...*Tab) *Table {
	t.tabs = append(t.tabs, tabs...)

	return t
}

// Searchable makes the table's search, ?search=, look in the columns of
// fields, pointers to fields of the probe, besides its searchable columns.
// A column need not show to be searched.
func (t *Table) Searchable(fields ...any) *Table {
	t.searchable = append(t.searchable, fields...)

	return t
}

// DefaultSort sorts the list by the column of field, a pointer to a field of
// the probe, in direction, while the query string sorts it by none.
func (t *Table) DefaultSort(field any, direction SortDirection) *Table {
	t.defaultSort = []*Sort{{field: field, direction: direction}}

	return t
}

// DefaultSortBy sorts the list by levels in turn while the query string
// sorts it by none, each of which orders the records that the ones before it
// order alike, as the posts by their stage, then the newest published:
//
//	t.DefaultSortBy(
//		table.NewSort(&p.Stage, table.SortDirectionAsc),
//		table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
//	)
func (t *Table) DefaultSortBy(levels ...*Sort) *Table {
	t.defaultSort = levels

	return t
}

// Poll reloads the list's records every interval, of a second at least.
func (t *Table) Poll(interval time.Duration) *Table {
	if interval < time.Second {
		t.problems = append(t.problems, fmt.Errorf("the table polls every %s, more often than once a second", interval))
	}
	t.poll = interval

	return t
}

// PageSizes sets the page sizes that ?per_page= may ask for, the first
// being the default, in place of 10, 25, 50 and 100.
func (t *Table) PageSizes(sizes ...int) *Table {
	t.pageSizes = sizes

	return t
}

// CursorPagination pages the list by cursor, ?cursor=, which reads a large
// table's later pages as fast as its first, without a total count.
func (t *Table) CursorPagination() *Table {
	t.cursor = true

	return t
}

// EmptyStateHeading sets the heading that an empty list shows.
func (t *Table) EmptyStateHeading(heading string) *Table {
	t.emptyHeading = heading

	return t
}

// EmptyStateDescription sets the text under an empty list's heading.
func (t *Table) EmptyStateDescription(description string) *Table {
	t.emptyDescription = description

	return t
}

// EmptyStateIcon sets the icon above an empty list's heading.
func (t *Table) EmptyStateIcon(icon schema.Icon) *Table {
	t.emptyIcon = icon

	return t
}

// BindTable resolves the table's columns over probe, the value that the
// resource's table function received, for records whose title is the column
// title, if any. The panel calls it when it registers, and fails with every
// column that isn't one of the model's.
func (t *Table) BindTable(probe *bind.Probe, title string) (bind.Table, error) {
	pageSizes := cmpOr(t.pageSizes, defaultPageSizes)
	table := bind.Table{PageSizes: pageSizes, Cursor: t.cursor}
	problems := slices.Clone(t.problems)
	var columns []bound
	for i, declared := range t.columns {
		column, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, fmt.Errorf("the table's column %d: %w", i+1, err))
			continue
		}
		if slices.ContainsFunc(columns, func(other bound) bool { return other.base.Name == column.base.Name }) {
			problems = append(problems, fmt.Errorf("the table has two columns of %s's %s column: keep one", probe.Model(), column.base.Name))
			continue
		}
		if column.base.Sortable {
			table.Sortable = append(table.Sortable, column.base.Name)
		}
		if column.count != "" {
			if column.base.Sortable && t.cursor {
				problems = append(problems, fmt.Errorf("the table pages by cursor, which can't sort by the %s column, a count: leave it unsortable, or page by number", column.base.Name))
			}
			if table.Counts == nil {
				table.Counts = map[string]string{}
			}
			table.Counts[column.base.Name] = column.count
		}
		if column.base.Searchable {
			table.Searchable = append(table.Searchable, column.base.Name)
		}
		columns = append(columns, column)
	}
	for _, ptr := range t.searchable {
		field, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, fmt.Errorf("the table's search: %w", err))
			continue
		}
		if !slices.Contains(table.Searchable, field.Column) {
			table.Searchable = append(table.Searchable, field.Column)
		}
	}
	placeOnCards(columns, title)

	table.Schema = schema.Table{
		Columns:                     []schema.Column{},
		Filters:                     []schema.Filter{},
		HeaderActions:               []schema.ActionItem{},
		RecordActions:               []schema.ActionItem{},
		ToolbarActions:              []schema.ActionItem{},
		CreateAnother:               new(true),
		PaginationPageOptions:       wideInts(pageSizes),
		DefaultPaginationPageOption: int64(pageSizes[0]),
		MaxSelectableRecords:        maxSelectableRecords,
		FiltersLayout:               schema.FiltersLayoutDropdown,
		FiltersFormColumns:          grid.Columns(filtersFormColumns),
		FiltersFormWidth:            schema.WidthSM,
	}
	if len(table.Searchable) > 0 {
		table.Schema.Searchable = new(true)
	}
	for _, size := range pageSizes {
		if size < 1 {
			problems = append(problems, fmt.Errorf("the table offers a page of %d records: a page holds one at least", size))
		}
	}
	for i, level := range t.defaultSort {
		field, err := probe.Resolve(level.field)
		if err != nil {
			problems = append(problems, fmt.Errorf("the table's default sort, level %d: %w", i+1, err))
			continue
		}
		sort := schema.DefaultSort{Column: field.Column, Descending: level.direction == SortDirectionDesc}
		if table.Schema.DefaultSort == nil {
			table.Schema.DefaultSort = &sort
		} else {
			table.Schema.DefaultSortThen = append(table.Schema.DefaultSortThen, sort)
		}
	}
	if t.poll > 0 {
		table.Schema.PollingInterval = new(t.poll.Milliseconds())
	}
	if t.emptyHeading != "" {
		table.Schema.EmptyStateHeading = new(t.emptyHeading)
	}
	if t.emptyDescription != "" {
		table.Schema.EmptyStateDescription = new(t.emptyDescription)
	}
	table.Schema.EmptyStateIcon = t.emptyIcon
	for _, declared := range t.tabs {
		tab, bound, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		if slices.ContainsFunc(table.Tabs, func(other bind.Tab) bool { return other.Name == bound.Name }) {
			problems = append(problems, fmt.Errorf("the table has two tabs named %s: keep one", bound.Name))
			continue
		}
		table.Schema.Tabs = append(table.Schema.Tabs, tab)
		table.Tabs = append(table.Tabs, bound)
	}
	for _, declared := range t.filters {
		filter, bound, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		if slices.ContainsFunc(table.Filters, func(other bind.Filter) bool { return other.Name == bound.Name }) {
			problems = append(problems, fmt.Errorf("the table has two filters named %s: keep one", bound.Name))
			continue
		}
		table.Schema.Filters = append(table.Schema.Filters, filter)
		table.Filters = append(table.Filters, bound)
	}
	for _, column := range columns {
		column, err := schema.ColumnOf(column.builtin)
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
// of them takes a place itself: the column title, or else the first column
// that isn't a badge, as the card's title; the first badge as its badge; and
// the two columns that show at first after the title as its meta. The others
// stay off the card.
func placeOnCards(columns []bound, title string) {
	if len(columns) == 0 || slices.ContainsFunc(columns, func(column bound) bool { return column.base.Card != "" }) {
		return
	}
	titled := slices.IndexFunc(columns, func(column bound) bool { return title != "" && column.base.Name == title })
	if titled < 0 {
		titled = slices.IndexFunc(columns, func(column bound) bool { return !column.badge })
	}
	if titled >= 0 {
		columns[titled].base.Card = schema.CardRoleTitle
	}
	if first := slices.IndexFunc(columns, func(column bound) bool { return column.base.Card == "" && column.badge }); first >= 0 {
		columns[first].base.Card = schema.CardRoleBadge
	}
	// The columns that follow the title say most about it; a key or a date
	// before it, the least.
	placed := 0
	for i := range columns {
		column := columns[(titled+1+i)%len(columns)].base
		hidden := column.ToggledHiddenByDefault != nil && *column.ToggledHiddenByDefault
		if placed == cardMeta || column.Card != "" || hidden {
			continue
		}
		column.Card = schema.CardRoleMeta
		placed++
	}
}

// cmpOr returns sizes, or fallback when sizes is empty.
func cmpOr(sizes, fallback []int) []int {
	if len(sizes) == 0 {
		return fallback
	}

	return sizes
}

// wideInts returns sizes as the schema's integers.
func wideInts(sizes []int) []int64 {
	wide := make([]int64, 0, len(sizes))
	for _, size := range sizes {
		wide = append(wide, int64(size))
	}

	return wide
}
