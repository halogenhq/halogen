package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// List returns b, the query of the records that the user may reach, as the
// list's page reads it for query: loading what its columns show, keeping
// the records that the searches find and those that its filters and its
// open tab keep, in the sort's order, or by relevance to a full-text search
// while it asks for none, then key's, in the direction of the sort's last
// level, so that a page holds the same records each time. It reports
// whether a search engine found more records than the list reads.
func List[M any](ctx context.Context, b *model.Builder[M], table *Table, query schema.TableQuery, key string, filtered map[string]*db.Query) (*model.Builder[M], bool, error) {
	relations := table.Relations()
	group, grouped := table.OpenGroup(query)
	if grouped && group.Related != nil && !slices.Contains(relations, group.Related.Relation) {
		relations = append(relations, group.Related.Relation)
	}
	if len(relations) > 0 {
		b = b.With(relations...)
	}
	b = WithAggregates(b, table.Aggregates, filtered)
	b, capped, err := Searches(ctx, b, table, query)
	if err != nil {
		return nil, false, err
	}
	if b, err = Narrow(ctx, b, table, query); err != nil {
		return nil, false, err
	}
	if table.OrdersByRelevance(query) {
		b = Relevance(ctx, b, table.Searched(), *query.Search)
	}
	if grouped {
		b = orderByGroup(ctx, b, table, group, query.Group.Descending)
	}
	var sorted []string
	descending := false
	for _, level := range query.Sort {
		if slices.Contains(sorted, level.Name) {
			continue
		}
		sorted = append(sorted, level.Name)
		descending = level.Descending
		if sub := filtered[level.Name]; sub != nil && table.Counts[level.Name] != "" {
			if descending {
				b = b.OrderBySubDesc(sub)
			} else {
				b = b.OrderBySub(sub)
			}
		} else {
			b = sort(ctx, b, table, level)
		}
	}
	switch {
	case slices.Contains(sorted, key):
	case descending:
		b = b.OrderByDesc(key)
	default:
		b = b.OrderBy(key)
	}

	return b, capped, nil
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
	if value, ok := query.Filters[TabKey]; ok {
		if tab, ok := table.OpenTab(value.Value); ok {
			return Constrain(ctx, b, tab.Constraints)
		}
	}

	return b, nil
}

// sort orders b's records by level: a named sort by its function, a
// count by its relationship's count, with no related records as 0; a
// related record's column, as [Table.relatedOrdering] says; a computed
// column by the model's columns that it names; and a column by itself, as
// [Table.ordering] says.
func sort[M any](ctx context.Context, b *model.Builder[M], table *Table, level schema.SortLevel) *model.Builder[M] {
	if named, ok := table.NamedSorts[level.Name]; ok {
		return named.Order(b, level.Descending).(*model.Builder[M])
	}
	if relation, ok := table.Counts[level.Name]; ok {
		if level.Descending {
			return b.OrderByCountDesc(relation)
		}
		return b.OrderByCount(relation)
	}
	if related, ok := table.Related[level.Name]; ok {
		return orderByRelated(ctx, b, related, table.relatedOrdering(level.Name, related), level.Descending)
	}
	columns, ok := table.SortBy[level.Name]
	if !ok {
		columns = []string{level.Name}
	}
	owner := TableOf(table.Model)
	for _, column := range columns {
		b = order(ctx, b, owner+"."+column, table.ordering(level.Name, column), level.Descending)
	}

	return b
}

// ordering returns how a sort by the table's column name orders column, a
// model's column that it sorts by: its nulls apart, last unless the column
// puts them first, when it may hold NULL, and its text in the column's
// collation. A cursor pages by the columns' own values, and so orders them
// by those alone.
func (t *Table) ordering(name, column string) ordering {
	if t.Cursor {
		return ordering{}
	}

	return ordering{
		nullable:   slices.Contains(t.Nullable, column),
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       slices.Contains(t.Text, column),
		binary:     slices.Contains(t.Binary, name),
	}
}

// relatedOrdering returns how a sort by the table's column name orders
// related, the related record's column that it shows.
func (t *Table) relatedOrdering(name string, related RelatedColumn) ordering {
	return ordering{
		nullsFirst: slices.Contains(t.NullsFirst, name),
		text:       related.Text,
		binary:     slices.Contains(t.Binary, name),
	}
}

// Row returns the attributes of record, a pointer to a struct of the
// model's type, that the list shows, from attributes, the record as the
// browser receives it: those of columns, the related records' columns that
// it loaded, its counts and aggregates, which a field that omits its zero
// value leaves out of attributes for a relationship with no records, and
// its computed columns, null for a value that doesn't encode.
func (t *Table) Row(record any, attributes schema.ResourceRecord, columns []string) schema.ResourceRecord {
	row := schema.ResourceRecord{}
	for _, column := range columns {
		if value, ok := attributes[column]; ok {
			row[column] = value
		}
	}
	for name, column := range t.Related {
		var related map[string]jsontext.Value
		if value, ok := attributes[column.Relation]; ok && json.Unmarshal(value, &related) == nil && related[column.Column] != nil {
			row[name] = related[column.Column]
			continue
		}
		row[name] = jsontext.Value("null")
	}
	for _, aggregate := range t.Aggregates {
		name := aggregate.Field.Column
		if value, ok := attributes[name]; ok {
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

	return row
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
