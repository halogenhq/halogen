package table

import (
	"errors"
	"fmt"
	"maps"
	"slices"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// presentation is how a table draws its records, beside what it lists.
type presentation struct {
	layout                 []LayoutComponent
	columnGroups           []*ColumnGroup
	contentGrid            *schema.Responsive[int]
	heading                string
	description            string
	striped                bool
	columnBorders          bool
	withoutStackedOnMobile bool
	recordClick            schema.RecordClick
	openInNewTab           bool
	expansion              *entries.Infolist
	expandSingle           bool
	selectable             bool
	withoutPersistence     bool
	withoutSavedViews      bool
	density                schema.TableDensity
	managerLayout          schema.ColumnManagerLayout
	managerColumns         int
	actionsPosition        schema.RecordActionsPosition
	clientSide             bool
}

// ContentGrid sets the cards of the ColumnsLayout side by side, as many of
// columns as fit the list's container at 14rem each. One card fills each
// line without it.
func (t *Table) ContentGrid(columns int) *Table {
	t.contentGrid = new(grid.Columns(columns))

	return t
}

// ResponsiveContentGrid sets the cards of the ColumnsLayout side by side,
// columns of them by the list's container size.
func (t *Table) ResponsiveContentGrid(columns schema.Responsive[int]) *Table {
	t.contentGrid = new(grid.Counts(columns))

	return t
}

// Heading sets the heading above the table: words, or a catalog's label,
// which reads in the request's locale.
func (t *Table) Heading[T i18n.Words](heading T) *Table {
	var key *i18n.Label
	t.heading, key = i18n.WordsOf(heading)
	t.texts.set("heading", key)

	return t
}

// Description sets the text under the table's Heading: words, or a
// catalog's label.
func (t *Table) Description[T i18n.Words](description T) *Table {
	var key *i18n.Label
	t.description, key = i18n.WordsOf(description)
	t.texts.set("description", key)

	return t
}

// Striped tints every other row, which helps the eye follow a row across a
// wide table.
func (t *Table) Striped() *Table {
	t.striped = true

	return t
}

// ColumnBorders parts the columns with lines, as the rows are.
func (t *Table) ColumnBorders() *Table {
	t.columnBorders = true

	return t
}

// WithoutStackedOnMobile shows the rows as rows of cells on phones too,
// which scroll sideways, rather than as cards of labels and values.
func (t *Table) WithoutStackedOnMobile() *Table {
	t.withoutStackedOnMobile = true

	return t
}

// RecordClick sets what a click on a row does: it opens the row's URL by
// default, selects the row, expands it to the table's Expand, or opens the
// record's View page in a modal.
func (t *Table) RecordClick(click schema.RecordClick) *Table {
	t.recordClick = click

	return t
}

// OpenRecordURLInNewTab opens each row's URL in a new tab, for a table whose
// rows lead outside the panel.
func (t *Table) OpenRecordURLInNewTab() *Table {
	t.openInNewTab = true

	return t
}

// Expand lets each row expand to infolist, whose entries the page loads for
// the record as its row expands, as a comment's full body under its excerpt.
func (t *Table) Expand(infolist *entries.Infolist) *Table {
	t.expansion = infolist

	return t
}

// ExpandSingle collapses the expanded row as another expands.
func (t *Table) ExpandSingle() *Table {
	t.expandSingle = true

	return t
}

// Selectable lets the rows be selected without a bulk action, for the record
// actions that read the selection.
func (t *Table) Selectable() *Table {
	t.selectable = true

	return t
}

// WithoutQueryPersistence forgets the list's search, filters, sort and page
// once the user leaves it, which the browser keeps for each user otherwise.
func (t *Table) WithoutQueryPersistence() *Table {
	t.withoutPersistence = true

	return t
}

// WithoutSavedViews leaves the Views menu off the list, though its panel
// keeps saved views.
func (t *Table) WithoutSavedViews() *Table {
	t.withoutSavedViews = true

	return t
}

// Density sets how dense the rows are until the viewer chooses in the column
// manager: compact by default, or comfortable for a list read row by row on
// touch screens.
func (t *Table) Density(density schema.TableDensity) *Table {
	t.density = density

	return t
}

// ColumnManagerLayout opens the column manager in a modal rather than a
// dropdown, for a table with many columns.
func (t *Table) ColumnManagerLayout(layout schema.ColumnManagerLayout) *Table {
	t.managerLayout = layout

	return t
}

// ColumnManagerColumns lists the table's columns in the column manager in
// columns columns, from 1 to 4.
func (t *Table) ColumnManagerColumns(columns int) *Table {
	if columns < 1 || columns > 4 {
		t.problems = append(t.problems, fmt.Errorf("the table's column manager lists its columns in 1 to 4 columns, not %d", columns))
	}
	t.managerColumns = columns

	return t
}

// RecordActionsPosition moves the row actions between the selection's
// checkboxes and the other columns, or before every column. They come after
// the other columns by default.
func (t *Table) RecordActionsPosition(position schema.RecordActionsPosition) *Table {
	t.actionsPosition = position

	return t
}

// ClientSide sends every record at once and lets the browser sort and search
// them, with no request: a bounded table that a user sorts and searches
// often. The filters and tabs still ask the server. The panel refuses it on
// a table that the browser couldn't sort or search, or whose selection holds
// more than the 1000 records the browser receives at most.
func (t *Table) ClientSide() *Table {
	t.clientSide = true

	return t.WithoutPagination()
}

// present writes the table's presentation into its schema, with names, the
// columns' names by the column that declared them.
func (t *Table) present(table *schema.Table, names map[Column]string) {
	p := t.presentation
	table.ColumnsLayout = columnsLayout(p.layout, names)
	table.ColumnGroups = columnGroups(p.columnGroups, names)
	table.ContentGrid = p.contentGrid
	if p.heading != "" {
		table.Heading = new(p.heading)
	}
	if p.description != "" {
		table.Description = new(p.description)
	}
	table.RecordClick = p.recordClick
	table.Density = p.density
	table.ColumnManagerLayout = p.managerLayout
	if p.managerColumns > 0 {
		table.ColumnManagerColumns = new(p.managerColumns)
	}
	table.RecordActionsPosition = p.actionsPosition
	for flag, set := range map[**bool]bool{
		&table.Striped:                 p.striped,
		&table.ColumnBorders:           p.columnBorders,
		&table.WithoutStackedOnMobile:  p.withoutStackedOnMobile,
		&table.OpenRecordURLInNewTab:   p.openInNewTab,
		&table.ExpandSingle:            p.expandSingle,
		&table.Selectable:              p.selectable,
		&table.WithoutQueryPersistence: p.withoutPersistence,
		&table.WithoutSavedViews:       p.withoutSavedViews,
		&table.ClientSide:              p.clientSide,
	} {
		if set {
			*flag = new(true)
		}
	}
}

// maxClientSideRecords is how many records a client-side table sends the
// browser at once at most.
const maxClientSideRecords = 1000

// bindExpansion binds what the table's rows expand to into table.
func (t *Table) bindExpansion(probe *bind.Probe, table *bind.Table) error {
	if t.expansion == nil {
		return nil
	}
	expansion, err := t.expansion.BindInfolist(probe)
	if err != nil {
		return fmt.Errorf("the table's expansion: %w", err)
	}
	table.Expansion = &expansion
	table.Schema.Expansion = &expansion.Schema

	return nil
}

// clientSideProblems returns what a client-side table asks of the browser
// that it can't do: hold more than maxClientSideRecords, group, sort a
// column other than by its own values, or search a column that no column
// shows.
func (t *Table) clientSideProblems(table *bind.Table, maxSelectable int, shown map[Column]string) []error {
	if !t.clientSide {
		return nil
	}
	var problems []error
	if maxSelectable > maxClientSideRecords {
		problems = append(problems, fmt.Errorf("the table sends its records to the browser at once, at most %d: lower MaxSelectableRecords(%d) or drop ClientSide", maxClientSideRecords, maxSelectable))
	}
	if len(table.Groups) > 0 {
		problems = append(problems, errors.New("the table can't group its records in the browser: drop its Groups or ClientSide"))
	}
	for _, name := range table.Sortable {
		if columns, computed := table.SortBy[name]; computed && !slices.Equal(columns, []string{name}) {
			problems = append(problems, fmt.Errorf("the table can't sort by %s in the browser, which sorts a column by its own values: drop its sort or ClientSide", name))
		}
	}
	if len(table.SearchRelated) > 0 {
		problems = append(problems, errors.New("the table can't search a related record's column in the browser: drop its search or ClientSide"))
	}
	for _, searched := range table.Searchable {
		if !slices.Contains(slices.Collect(maps.Values(shown)), searched) {
			problems = append(problems, fmt.Errorf("the table can't search %s in the browser, which searches the values that its columns show: show it in a column or drop ClientSide", searched))
		}
	}

	return problems
}
