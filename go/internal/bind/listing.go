package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// Listing is the records of a list in its order, which a page, a count and
// an export read.
type Listing[M any] struct {
	// Capped is whether a search engine found more records than the list
	// reads.
	Capped bool
	// What a page loads of its records, of those that the user may reach.
	loaded   *model.Builder[M]
	matching *model.Builder[M]
	key      string
	order    []orderTerm
}

// List returns the records of b, the query of those that the user may reach,
// as the list's page reads them for query: loading what its columns show,
// keeping the records that the searches find and those that its filters and
// its open tab keep, in the order of its group, then of the sort, or by
// relevance to a full-text search while it asks for none, and then in the
// default sort's, then key's, in the direction of the level before it, so
// that a page holds the same records each time.
func List[M any](ctx context.Context, b *model.Builder[M], table *Table, query schema.TableQuery, key string, filtered map[string]*db.Query) (Listing[M], error) {
	relations := table.Relations()
	if group, ok := table.OpenGroup(query); ok && group.Related != nil && !slices.Contains(relations, group.Related.Relation) {
		relations = append(relations, group.Related.Relation)
	}
	if len(relations) > 0 {
		b = b.With(relations...)
	}
	b = WithAggregates(b, table.Aggregates, filtered)
	matching, capped, err := Searches(ctx, b, table, query)
	if err != nil {
		return Listing[M]{}, err
	}
	if matching, err = Narrow(ctx, matching, table, query); err != nil {
		return Listing[M]{}, err
	}

	return Listing[M]{Capped: capped, loaded: b, matching: matching, key: key, order: table.order(db.From(ctx).Dialect(), query, key, filtered)}, nil
}

// Found returns limit of the records of b that search finds in searched's
// columns and that narrow keeps, the most relevant to a full-text search
// first, then in narrow's order, if any, and then the highest key first.
func Found[M any](ctx context.Context, b *model.Builder[M], searched Searched, search, key string, narrow func(*model.Builder[M]) *model.Builder[M], limit int) ([]M, error) {
	matching, _, err := Search(ctx, b, searched, search)
	if err != nil {
		return nil, err
	}
	order := searched.relevance(db.From(ctx).Dialect(), search)
	matching = ordered(narrow(ordered(matching, order)), []orderTerm{{column: key, descending: true}})

	return page(ctx, narrow(b), matching, order, key, 0, limit)
}

func (t *Table) order(d db.Dialect, query schema.TableQuery, key string, filtered map[string]*db.Query) []orderTerm {
	var terms []orderTerm
	descending := false
	if group, ok := t.OpenGroup(query); ok {
		descending = query.Group.Descending
		terms = t.groupTerms(d, group, descending)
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
		terms = append(terms, t.sortTerms(d, level, filtered)...)
	}
	if !slices.Contains(sorted, key) {
		terms = append(terms, orderTerm{column: key, descending: descending})
	}

	return terms
}

// Ordered returns the listing's query in its order, for a cursor's page,
// which no full-text search ranks and no related column orders.
func (l Listing[M]) Ordered() *model.Builder[M] {
	return ordered(l.matching, l.order)
}

// Count returns how many records the listing holds, or counts limit of them
// at most unless it is 0.
func (l Listing[M]) Count(ctx context.Context, limit int) (int, error) {
	if limit > 0 {
		return l.matching.Limit(limit).Count(ctx)
	}

	return l.matching.Count(ctx)
}

// Get returns limit of the listing's records at most, after the first offset
// of them.
func (l Listing[M]) Get(ctx context.Context, offset, limit int) ([]M, error) {
	return page(ctx, l.loaded, l.Ordered(), l.order, l.key, offset, limit)
}

// Reverses reports whether the listing also reads from the end of its
// order, which a function, a group's labels, a count and a full-text
// search's ranks order one way alone.
func (l Listing[M]) Reverses() bool {
	_, ok := reversed(l.order)

	return ok
}

// Window returns the window's records in the listing's order.
func (l Listing[M]) Window(ctx context.Context, window Window) ([]M, error) {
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
func (l Listing[M]) Keys(ctx context.Context, limit int) ([]any, error) {
	keys := l.Ordered().Select(l.key)
	if limit > 0 {
		keys = keys.Limit(limit)
	}

	keys, _ = joined(keys, l.order)

	return pluckKeys(ctx, keys, TableOf(reflect.TypeFor[M]())+"."+l.key)
}

// page returns limit of the records of matching, a query in the order of
// terms, at most, after the first offset of them. Terms that read a join
// read the page's keys first, and then their records from loaded.
func page[M any](ctx context.Context, loaded, matching *model.Builder[M], terms []orderTerm, key string, offset, limit int) ([]M, error) {
	window := matching.Offset(offset).Limit(limit)
	found, joins := joined(window.Select(key), terms)
	if !joins {
		return window.Get(ctx)
	}
	keys, err := pluckKeys(ctx, found, TableOf(reflect.TypeFor[M]())+"."+key)
	if err != nil || len(keys) == 0 {
		return []M{}, err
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
func WithAggregates[M any](b *model.Builder[M], aggregates []Aggregate, filtered map[string]*db.Query) *model.Builder[M] {
	for _, a := range aggregates {
		if filtered[a.Field.Column] != nil {
			continue
		}
		name := a.Relation.Name
		switch a.Fn {
		case "count":
			b = b.WithCount(name)
		case "exists":
			b = b.WithExists(name)
		case "sum":
			b = b.WithSum(name, a.Column)
		case "avg":
			b = b.WithAvg(name, a.Column)
		}
	}
	return b
}

// Searches keeps b's records to those that query's search finds in the
// table's searchable columns, and those that each of its columns' own
// searches finds in the column, and reports whether a search engine found
// more records than the list reads. A column's own search matches the text
// that the column contains, through a trigram index in Trigram mode.
func Searches[M any](ctx context.Context, b *model.Builder[M], table *Table, query schema.TableQuery) (*model.Builder[M], bool, error) {
	capped := false
	switch {
	case query.Search != nil && table.SearchQuery != nil:
		b = b.Scope(func(b *model.Builder[M]) *model.Builder[M] {
			return table.SearchQuery.Narrow(ctx, b, *query.Search).(*model.Builder[M])
		})
	case query.Search != nil:
		var err error
		if b, capped, err = Search(ctx, b, table.Searched(), *query.Search); err != nil {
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
		b = containsSearch(ctx, b, searched, searchTerms(query.SearchColumns[name]))
	}

	return b, capped, nil
}

// Narrow keeps b's records to those that query's filters and its open tab
// keep.
func Narrow[M any](ctx context.Context, b *model.Builder[M], table *Table, query schema.TableQuery) (*model.Builder[M], error) {
	for _, filter := range table.Filters {
		value, ok := query.Filters[filter.Name]
		if !ok {
			continue
		}
		constraints, err := filter.Constrain(ctx, value)
		if err != nil {
			return nil, err
		}
		if b, err = Constrain(ctx, b, constraints); err != nil {
			return nil, err
		}
	}
	if query.Tab != nil {
		if tab, ok := table.OpenTab(*query.Tab); ok {
			return Constrain(ctx, b, tab.Constraints)
		}
	}

	return b, nil
}

// Row adds to row, the attributes of record's own columns that the list
// shows, what the list computes of record, a pointer to a struct of the
// model's type: the related records' columns that it loaded, its counts and
// aggregates, which a field that omits its zero value leaves out of the
// record's JSON for a relationship with no records, and its computed
// columns, null for a value that doesn't encode.
func (t *Table) Row(writer *wire.Writer, record any, row schema.ResourceRecord) error {
	for name, column := range t.Related {
		value, err := writer.Related(record, column.Relation, column.Column)
		if err != nil {
			return err
		}
		row[name] = value
	}
	for _, aggregate := range t.Aggregates {
		name := aggregate.Field.Column
		value, err := writer.Attribute(record, name)
		if err != nil {
			return err
		}
		if value != nil {
			row[name] = value
			continue
		}
		// A field that omits its zero value leaves out a relationship with no
		// records, whose average is none.
		switch aggregate.Fn {
		case "sum", "count":
			row[name] = jsontext.Value("0")
		case "exists":
			row[name] = jsontext.Value("false")
		default:
			row[name] = jsontext.Value("null")
		}
	}
	for _, computed := range t.Computed {
		encoded, err := json.Marshal(computed.State(record))
		if err != nil {
			encoded = jsontext.Value("null")
		}
		row[computed.Name] = encoded
	}
	cells := map[string]*schema.CellState{}
	for _, cell := range t.Cells {
		if state := cell.State(record); state != nil {
			cells[cell.Name] = state
		}
	}
	if len(cells) > 0 {
		if encoded, err := json.Marshal(cells); err == nil {
			row[schema.CellStates] = encoded
		}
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

// CellIcons returns the icons that the columns' functions give the cells of
// rows, as Row writes them.
func (t *Table) CellIcons(rows []schema.ResourceRecord) []schema.Icon {
	var names []string
	for _, cell := range t.Cells {
		if cell.HasIcon {
			names = append(names, cell.Name)
		}
	}
	if names == nil {
		return nil
	}
	var icons []schema.Icon
	for _, row := range rows {
		var cells map[string]schema.CellState
		if json.Unmarshal(row[schema.CellStates], &cells) != nil {
			continue
		}
		for _, name := range names {
			icons = append(icons, cells[name].Icon)
		}
	}

	return icons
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
func BlankRow[M any](M) schema.ResourceRecord {
	return nil
}
