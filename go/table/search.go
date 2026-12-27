package table

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/model"
	"go.laravel.com/search"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// WithoutSearchFolding searches the column for its exact text, telling case
// and accents apart, as for paths and codes, where the search ignores them
// by default, so that "pho" finds "Phở". A column that isn't text keeps the
// panel from booting.
func (c *TextColumn) WithoutSearchFolding() *TextColumn {
	c.exact = true

	return c
}

// SearchableIndividually gives the column a search of its own under its
// header, ?search_columns[name]=, which keeps the records whose column
// contains each of its words, beside the table's search. It makes the
// column searchable, through the columns that SearchableBy names for a
// computed one.
func (c *TextColumn) SearchableIndividually() *TextColumn {
	c.searchable, c.individually = true, true

	return c
}

// WithoutGlobalSearch leaves the column out of the table's search, which a
// column searched on its own may not need.
func (c *TextColumn) WithoutGlobalSearch() *TextColumn {
	c.withoutGlobalSearch = true

	return c
}

// SearchMode sets how the search matches the searchable columns,
// schema.SearchModeContains by default:
//
//   - SearchModeTrigram matches as Contains does, through the trigram
//     indexes of PostgreSQL's pg_trgm over immutable_unaccent(column),
//     unaccent marked immutable, which the host's migration creates;
//   - SearchModeFullText finds the search's words in the full-text index of
//     the model's searchable text columns, the most relevant records first
//     while the list asks for no sort: Laravel Go's WhereFullText on
//     PostgreSQL, MySQL and MariaDB, and on SQLite the FTS5 table
//     {table}_fts, whose columns are named after the model's;
//   - SearchModeEngine keeps the records whose keys the model's search
//     engine finds, the first 1,000 of them, which go.laravel.com/search
//     reads from the models that the application lists as Searchable. A user
//     from whom the table withholds a text field of the engine's index
//     searches the columns that they see, as Contains does.
//
// In each mode, a relationship's column matches the related records whose
// column contains a word. A full-text search matches a number or boolean
// by value. Other modes look for the word in the value's text.
func (t *Table) SearchMode(mode schema.SearchMode) *Table {
	t.searchMode = mode

	return t
}

// SearchLanguage sets PostgreSQL's text search configuration of a full-text
// search, english unless set: the one that the full-text index was created
// with, such as one that folds accents through unaccent. MySQL and MariaDB
// split words with the index's parser, and SQLite with the FTS5 table's
// tokenizer.
func (t *Table) SearchLanguage(language string) *Table {
	t.searchLanguage = language

	return t
}

// SearchVector matches and ranks a full-text search on PostgreSQL by the
// table's search_vector column, a stored tsvector of the searched text,
// rather than by a full-text index of the columns, whose text PostgreSQL
// parses again for each record that it ranks. The application's migration
// adds the column, generated in the search's language over the columns that
// the list searches, with a GIN index. The model has no field for it.
func (t *Table) SearchVector() *Table {
	t.searchVector = true

	return t
}

// SearchOnBlur searches only as the search input loses the focus or the
// user presses Enter, rather than as the user types, for a search that
// costs the database much.
func (t *Table) SearchOnBlur() *Table {
	t.searchOnBlur = true

	return t
}

// SearchFunc searches the list through search, which receives the
// request's context, the query, the user and the search, rather than in the
// searchable columns: a search that no column's text holds, such as an
// order's number typed whole or any part of its notes. The table shows its
// search input without a searchable column, so word its placeholder for
// what search looks in. It runs on the server, over the resource's model M
// and its user U, which the panel checks at boot. A guest's search finds
// nothing.
func (t *Table) SearchFunc[M, U any](search func(ctx context.Context, query *model.Builder[M], user *U, search string) (*model.Builder[M], error)) *Table {
	t.searchQuery = bind.ValuedQueryOf(search)

	return t
}

// RelatedSearch is a column of the records that a relationship to several
// relates to each record, which [Table.Searchable] makes the table's search
// look in whether a column shows it or not.
type RelatedSearch struct {
	site     callsite.Site
	relation any
	column   string
	problem  error
}

// NewRelatedSearch returns column, a column of the records that relation, a
// pointer to the probe's field of a relationship to several, relates, for
// [Table.Searchable], as staff find an order by the name of a product in it:
//
//	table.New(...).Searchable(&o.Number, table.NewRelatedSearch(&o.Items, func(i *models.Item) *string { return &i.Name }))
//
// Searchable takes a column of a relationship to one record as it is,
// &o.Customer.Email.
func NewRelatedSearch[R, V any](relation *[]R, column func(record *R) *V) *RelatedSearch {
	name, err := bind.ColumnBy(column)

	return &RelatedSearch{site: callsite.Here(), relation: relation, column: name, problem: err}
}

// The related column that a value of Searchable names, and whether it names one.
func relatedSearch(probe *bind.Probe, searched any) (bind.RelatedColumn, bool, error) {
	if several, ok := searched.(*RelatedSearch); ok {
		if several.problem != nil {
			return bind.RelatedColumn{}, true, several.site.At(several.problem)
		}
		column, err := relatedColumn(probe, several.relation, several.column)

		return column, true, several.site.At(err)
	}
	relation, name, err := probe.Related(searched)
	if relation == nil || err != nil {
		return bind.RelatedColumn{}, relation != nil, err
	}
	column, err := relatedColumn(probe, relation, name)

	return column, true, err
}

func relatedColumn(probe *bind.Probe, relation any, name string) (bind.RelatedColumn, error) {
	related, err := probe.Relation(relation)
	if err != nil {
		return bind.RelatedColumn{}, err
	}
	column, err := probe.RelatedColumnOf(related, name)
	if err != nil {
		return bind.RelatedColumn{}, err
	}
	field, err := bind.ColumnOf(related.Related, name)
	if err != nil {
		return bind.RelatedColumn{}, err
	}
	column.Text = isText(field.Type)

	return column, nil
}

// A full-text search orders what it finds by relevance, and a cursor pages by columns alone.
func (t *Table) searchProblem() error {
	contains := t.searchMode == "" || t.searchMode == schema.SearchModeContains
	switch {
	case t.searchVector && t.searchMode != schema.SearchModeFullText:
		return errors.New("the table reads its search vector in a full-text search alone: add SearchMode(schema.SearchModeFullText), or remove SearchVector()")
	case t.searchQuery != nil && !contains:
		return fmt.Errorf("the table searches through its SearchFunc, which leaves its search mode unused: remove SearchFunc or SearchMode(schema.SearchMode%s)", searchModeName(t.searchMode))
	case t.searchQuery != nil && t.clientSide:
		return errors.New("the table can't search through its SearchFunc in the browser: remove SearchFunc or ClientSide")
	case t.clientSide && !contains:
		return fmt.Errorf("the table searches in the browser, which leaves its search mode unused: remove SearchMode(schema.SearchMode%s) or ClientSide", searchModeName(t.searchMode))
	}
	if t.searchMode != schema.SearchModeFullText || t.pages != pagingCursor {
		return nil
	}

	return fmt.Errorf("the table orders what its full-text search finds by relevance, which CursorPaginate() can't page by: remove SearchMode(schema.SearchModeFullText) or CursorPaginate()")
}

func searchModeName(mode schema.SearchMode) string {
	switch mode {
	case schema.SearchModeTrigram:
		return "Trigram"
	case schema.SearchModeFullText:
		return "FullText"
	case schema.SearchModeEngine:
		return "Engine"
	}

	return "Contains"
}

// An engine's search of a table that hides a column of its index from everyone would tell its value, as it would to a
// user whose VisibleFor withholds one.
func (t *Table) searching(table *bind.Table, hidden []string) error {
	for name, searched := range table.Individual {
		for _, column := range searched.Columns {
			isText := slices.Contains(table.Text, column) || slices.Contains(table.Translatable, column)
			if !isText || slices.Contains(table.Exact, column) {
				searched.Exact = append(searched.Exact, column)
			}
		}
		searched.Translatable = table.Translatable
		table.Individual[name] = searched
	}
	if t.searchMode != schema.SearchModeContains && t.searchMode != "" {
		table.SearchMode, table.Schema.SearchMode = t.searchMode, t.searchMode
	}
	table.SearchLanguage, table.SearchVector = t.searchLanguage, t.searchVector
	switch t.searchMode {
	case schema.SearchModeFullText:
		for _, column := range table.Searchable {
			if slices.Contains(table.Text, column) && !slices.Contains(table.Exact, column) {
				table.FullText = append(table.FullText, column)
			}
		}
	case schema.SearchModeEngine:
		text, err := engineText(table.Model)
		if err != nil {
			return fmt.Errorf("the table searches its model's search engine: %w", err)
		}
		table.EngineText = text
		if slices.ContainsFunc(text, func(column string) bool { return slices.Contains(hidden, column) }) {
			table.SearchMode, table.Schema.SearchMode = schema.SearchModeContains, ""
		}
	}

	return nil
}

// An engine that keeps the index it is asked to sync: the framework tells what a model's search tags declare to an
// engine alone.
type indexReader struct {
	search.Discard
	index *search.Index
}

func (r *indexReader) SyncIndex(_ context.Context, index *search.Index) error {
	r.index = index

	return nil
}

func engineText(model reflect.Type) ([]string, error) {
	reader := &indexReader{}
	searcher, err := search.New(search.Config{
		Models:  []any{reflect.Zero(model).Interface()},
		Engine:  "halogen",
		Engines: map[string]search.Engine{"halogen": reader},
	})
	if err != nil {
		return nil, err
	}
	if _, err := searcher.SyncIndexes(context.Background()); err != nil {
		return nil, err
	}
	var columns []string
	for _, field := range reader.index.Text() {
		columns = append(columns, field.Column)
	}

	return columns, nil
}
