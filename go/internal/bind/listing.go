package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// Listing is the records of a list in its order, which a page, a count and
// an export read.
type Listing struct {
	// Capped is whether a search engine found more records than the list
	// reads.
	Capped bool
	// What a page loads of its records, of those that the user may reach.
	loaded   rows.Rows
	matching rows.Rows
	key      string
	order    []orderTerm
}

// List returns the records of q, the query of those that the user may reach,
// as the list's page reads them for query: loading what its columns show,
// keeping the records that the searches find and those that its filters and
// its open tab keep, in the order of its group, then of the sort, or by
// relevance to a full-text search while it asks for none, and then in the
// default sort's, then key's, in the direction of the level before it, so
// that a page holds the same records each time.
func List(ctx context.Context, q rows.Rows, table *Table, query schema.TableQuery, key string, totals Totals) (Listing, error) {
	if relations := table.Relations(query); len(relations) > 0 {
		q = q.With(relations...)
	}
	q = WithAggregates(q, table.Aggregates, totals)
	matching, capped, err := Searches(ctx, q, table, query)
	if err != nil {
		return Listing{}, err
	}
	if matching, err = Narrow(ctx, matching, table, query); err != nil {
		return Listing{}, err
	}
	// Every table of a page shows the page's content locale.
	query.Locale = ShownContentLocale(ctx)

	return Listing{Capped: capped, loaded: q, matching: matching, key: key, order: table.order(db.From(ctx).Dialect(), query, key, totals)}, nil
}

// Found returns limit of the records of q that search finds in searched's
// columns and that narrow keeps, the most relevant to a full-text search
// first, then in narrow's order, if any, and then the highest key first.
// With ranks, narrow's order comes first, then those with a column equal to
// search, then those with one that starts with it, then the most relevant.
func Found(ctx context.Context, q rows.Rows, searched Searched, search, key string, narrow func(rows.Rows) rows.Rows, ranks bool, limit int) ([]any, error) {
	matching, _, err := Search(ctx, q, searched, search)
	if err != nil {
		return nil, err
	}
	order := searched.relevance(db.From(ctx).Dialect(), search)
	if ranks {
		order = append(searched.closest(ctx, search), order...)
		matching = ordered(narrow(matching), order)
	} else {
		matching = narrow(ordered(matching, order))
	}
	matching = ordered(matching, []orderTerm{{column: key, descending: true}})

	return page(ctx, narrow(q), matching, order, key, 0, limit)
}

func (t *Table) order(d db.Dialect, query schema.TableQuery, key string, totals Totals) []orderTerm {
	var terms []orderTerm
	descending := false
	if group, ok := t.OpenGroup(query); ok {
		descending = query.Group.Descending
		terms = t.groupTerms(d, group, query.Locale, descending)
	}
	levels := query.Sort
	if t.OrdersByRelevance(query) {
		levels = t.defaultSort()
		terms = append(terms, t.Searched().relevance(d, *query.Search)...)
	}
	var sorted []string
	for _, level := range levels {
		if slices.Contains(sorted, level.Name) {
			continue
		}
		sorted = append(sorted, level.Name)
		descending = level.Descending
		terms = append(terms, t.sortTerms(d, level, query.Locale, totals)...)
	}
	if !slices.Contains(sorted, key) {
		terms = append(terms, orderTerm{column: key, descending: descending})
	}

	return terms
}

// Ordered returns the listing's query in its order, which no full-text
// search ranks. An order that reads a related column reads it through a
// join that only a select of the keys adds.
func (l Listing) Ordered() rows.Rows {
	return ordered(l.matching, l.order)
}

// CursorPage returns the page of the listing's records past page's cursor.
// An order that reads a related column pages the records' keys through its
// join, as a page by number does, and then reads their records from loaded.
func (l Listing) CursorPage(ctx context.Context, page pagination.Page) (*pagination.CursorPaginator[any], error) {
	keys, joins := joined(l.matching.Select(TableOf(l.matching.Model())+"."+l.key), l.order)
	if !joins {
		return l.Ordered().CursorPaginate(ctx, page)
	}
	for _, term := range l.order {
		if term.column == "" {
			return nil, fmt.Errorf("halogen: a cursor pages by columns alone, and the list's order reads %s", term.sql)
		}
		direction := db.Asc
		if term.descending {
			direction = db.Desc
		}
		keys = keys.OrderByDirection(term.column, direction)
	}
	found, err := keys.CursorPaginate[cursorKey](ctx, page)
	if err != nil {
		return nil, err
	}
	read := make([]any, len(found.Items()))
	for i, key := range found.Items() {
		read[i] = key.value
	}
	records := []any{}
	if len(read) > 0 {
		if records, err = l.loaded.Reorder().WhereIn(l.key, read).InOrderOf(l.key, read...).Get(ctx); err != nil {
			return nil, err
		}
	}

	return pagination.NewCursor(records, page, found.PreviousCursor(), found.NextCursor()), nil
}

// A cursorKey is a record's key as its column holds it. The framework checks
// each value of a cursor against a row that scans whole, and a scanner takes
// them all.
type cursorKey struct{ value any }

func (k *cursorKey) Scan(value any) error {
	if text, ok := value.([]byte); ok {
		value = string(text)
	}
	k.value = value

	return nil
}

// Matching returns the listing's query in no order, for a read of some of its
// records by key.
func (l Listing) Matching() rows.Rows {
	return l.matching
}

// Count returns how many records the listing holds, or counts limit of them
// at most unless it is 0.
func (l Listing) Count(ctx context.Context, limit int) (int, error) {
	if limit > 0 {
		return l.matching.Limit(limit).Count(ctx)
	}

	return l.matching.Count(ctx)
}

// Get returns limit of the listing's records at most, after the first offset
// of them.
func (l Listing) Get(ctx context.Context, offset, limit int) ([]any, error) {
	return page(ctx, l.loaded, l.Ordered(), l.order, l.key, offset, limit)
}

// Reverses reports whether the listing also reads from the end of its
// order, which a function, a group's labels, a count and a full-text
// search's ranks order one way alone.
func (l Listing) Reverses() bool {
	_, ok := reversed(l.order)

	return ok
}

// Window returns the window's records in the listing's order.
func (l Listing) Window(ctx context.Context, window Window) ([]any, error) {
	if !window.FromEnd {
		return l.Get(ctx, window.Offset, window.Limit)
	}
	l.order, _ = reversed(l.order)
	items, err := l.Get(ctx, window.Offset, window.Limit)
	slices.Reverse(items)

	return items, err
}

// Keys returns the keys of the listing's records, the first limit of them
// unless it is 0.
func (l Listing) Keys(ctx context.Context, limit int) ([]any, error) {
	keys := l.Ordered().Select(l.key)
	if limit > 0 {
		keys = keys.Limit(limit)
	}

	keys, _ = joined(keys, l.order)

	return pluckKeys(ctx, keys, TableOf(l.matching.Model())+"."+l.key)
}

// page returns limit of the records of matching, a query in the order of
// terms, at most, after the first offset of them. Terms that read a join
// read the page's keys first, and then their records from loaded.
func page(ctx context.Context, loaded, matching rows.Rows, terms []orderTerm, key string, offset, limit int) ([]any, error) {
	window := matching.Offset(offset).Limit(limit)
	found, joins := joined(window.Select(key), terms)
	if !joins {
		return window.Get(ctx)
	}
	keys, err := pluckKeys(ctx, found, TableOf(loaded.Model())+"."+key)
	if err != nil || len(keys) == 0 {
		return []any{}, err
	}

	return loaded.Reorder().WhereIn(key, keys).InOrderOf(key, keys...).Get(ctx)
}

func pluckKeys(ctx context.Context, matching *db.Query, key string) ([]any, error) {
	keys, err := matching.Pluck[any](ctx, key)
	for i, value := range keys {
		if text, ok := value.([]byte); ok {
			keys[i] = string(text)
		}
	}

	return keys, err
}

// WithAggregates leaves calculations that need a trash condition to the page query.
func WithAggregates(q rows.Rows, aggregates []Aggregate, totals Totals) rows.Rows {
	for _, a := range aggregates {
		if totals.Values[a.Field.Column] != nil {
			continue
		}
		name := a.Relation.Name
		switch a.Fn {
		case "count":
			q = q.WithCount(name)
		case "exists":
			q = q.WithExists(name)
		case "sum":
			q = q.WithSum(name, a.Column)
		case "avg":
			q = q.WithAvg(name, a.Column)
		case "max":
			q = q.WithMax(name, a.Column)
		case "min":
			q = q.WithMin(name, a.Column)
		}
	}
	return q
}

// Searches keeps q's records to those that query's search finds in the
// table's searchable columns, and those that each of its columns' own
// searches finds in the column, and reports whether a search engine found
// more records than the list reads. A column's own search matches the text
// that the column contains, through a trigram index in Trigram mode.
func Searches(ctx context.Context, q rows.Rows, table *Table, query schema.TableQuery) (rows.Rows, bool, error) {
	capped := false
	switch {
	case query.Search != nil && table.SearchQuery != nil:
		q = table.SearchQuery.Apply(ctx, q, *query.Search)
	case query.Search != nil:
		var err error
		if q, capped, err = Search(ctx, q, table.Searched(), *query.Search); err != nil {
			return nil, false, err
		}
	}
	for _, name := range slices.Sorted(maps.Keys(query.SearchColumns)) {
		searched, ok := table.Individual[name]
		if !ok {
			continue
		}
		if table.SearchMode == schema.SearchModeTrigram {
			searched.Mode = schema.SearchModeTrigram
		}
		var err error
		if q, err = containsSearch(ctx, q, searched, searchTerms(query.SearchColumns[name])); err != nil {
			return nil, false, err
		}
	}

	return q, capped, nil
}

// Narrow keeps q's records to those that query's filters and its open tab
// keep.
func Narrow(ctx context.Context, q rows.Rows, table *Table, query schema.TableQuery) (rows.Rows, error) {
	for _, filter := range table.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok {
			continue
		}
		constraints, err := filter.Constrain(ctx, value)
		if err != nil {
			return nil, err
		}
		q = Constrain(ctx, q, table.constraintsShown(constraints))
	}
	if query.Tab != nil {
		if tab, ok := table.OpenTab(*query.Tab); ok {
			return Constrain(ctx, q, tab.Constraints), nil
		}
	}

	return q, nil
}

// Row adds to row, the attributes of record's own columns that the list
// shows, what the list computes of record, a pointer to a struct of the
// model's type: the related records' columns that it loaded, its counts and
// aggregates, which a field that omits its zero value leaves out of the
// record's JSON for a relationship with no records, its computed columns,
// null for a value that doesn't encode, and the maximums of its progress
// columns.
func (t *Table) Row(ctx context.Context, writer *wire.Writer, record any, row schema.ResourceRecord) error {
	for name, column := range t.Related {
		value, err := column.read(ctx, writer, record)
		if err != nil {
			return err
		}
		row[name] = value
	}
	for _, aggregate := range t.Aggregates {
		value, err := aggregate.read(writer, record)
		if err != nil {
			return err
		}
		row[aggregate.Field.Column] = value
	}
	for _, computed := range t.Computed {
		row[computed.Name] = encodedState(computed.State(ctx, record))
	}
	cells := map[string]*schema.CellState{}
	for _, cell := range t.Cells {
		state, err := cell.State(ctx, record)
		if err != nil {
			return err
		}
		if state != nil {
			cells[cell.Name] = state
		}
	}
	if len(cells) > 0 {
		if encoded, err := json.Marshal(cells); err == nil {
			row[schema.CellStates] = encoded
		}
	}
	if err := writeMaxValues(row, t.Maximums, record, func(column string) (jsontext.Value, error) { return writer.Attribute(record, column) }); err != nil {
		return err
	}
	if t.RecordColor != nil {
		if color := t.RecordColor(record); color != "" {
			if encoded, err := json.Marshal(color); err == nil {
				row[schema.RecordColor] = encoded
			}
		}
	}
	t.RenderRow(row)

	return nil
}

func (c RelatedColumn) read(ctx context.Context, writer *wire.Writer, record any) (jsontext.Value, error) {
	if translations, ok := TranslationsOf(ctx); ok && c.Translated {
		shown, err := c.translation(ctx, translations, record)
		if err != nil {
			return nil, err
		}
		return json.Marshal(shown)
	}

	return writer.Related(record, c.Relation, c.Column)
}

// A field that omits its zero value leaves out a relationship with no records,
// whose average, maximum and minimum are none.
func (a Aggregate) read(writer *wire.Writer, record any) (jsontext.Value, error) {
	value, err := writer.Attribute(record, a.Field.Column)
	if err != nil || value != nil {
		return value, err
	}
	switch a.Fn {
	case "sum", "count":
		return jsontext.Value("0"), nil
	case "exists":
		return jsontext.Value("false"), nil
	}

	return jsontext.Value("null"), nil
}

func encodedState(state any) jsontext.Value {
	encoded, err := json.Marshal(state)
	if err != nil {
		return jsontext.Value("null")
	}

	return encoded
}

// CellIcons returns the icons that the columns' functions give the cells of
// rows, as Row writes them, and those that the values of the icon columns
// name.
func (t *Table) CellIcons(rows []schema.ResourceRecord) []schema.Icon {
	var given, named []string
	for _, cell := range t.Cells {
		if cell.HasIcon {
			given = append(given, cell.Name)
		}
	}
	for _, column := range t.Schema.Columns {
		if column.Component == "IconColumn" && column.Props["icons"] == nil && column.Props["boolean"] == nil {
			var name string
			if json.Unmarshal(column.Props["name"], &name) == nil {
				named = append(named, name)
			}
		}
	}
	var found []schema.Icon
	for _, row := range rows {
		for _, name := range named {
			found = append(found, icons.InValue(row[name])...)
		}
		var cells map[string]schema.CellState
		if len(given) == 0 || json.Unmarshal(row[schema.CellStates], &cells) != nil {
			continue
		}
		for _, name := range given {
			found = append(found, cells[name].Icon)
		}
	}

	return found
}

// RenderRow renders the text of the row's columns that render theirs, such
// as Markdown as sanitized HTML, in place.
func (t *Table) RenderRow(row schema.ResourceRecord) {
	for name, render := range t.Render {
		var text string
		if json.Unmarshal(row[name], &text) != nil {
			continue
		}
		if encoded, err := json.Marshal(render(text)); err == nil {
			row[name] = encoded
		}
	}
}

// PageRecords returns paginator, a paginator of the pagination package over
// a list's records, as the list's records prop sends it, with the records of
// the page that it holds, which the caller fills in place.
func PageRecords(paginator json.Marshaler) (schema.Records, []schema.ResourceRecord, error) {
	encoded, err := json.Marshal(paginator)
	if err != nil {
		return schema.Records{}, nil, err
	}
	var records schema.Records
	if err := json.Unmarshal(encoded, &records); err != nil {
		return schema.Records{}, nil, err
	}
	switch {
	case records.Paginator != nil:
		return records, records.Paginator.Data, nil
	case records.Simple != nil:
		return records, records.Simple.Data, nil
	}

	return records, records.Cursor.Data, nil
}

// BlankRow stands for a record in the paginator that PageRecords reads, so
// that the page's records are written once, from the columns that it shows.
func BlankRow(any) schema.ResourceRecord {
	return nil
}
