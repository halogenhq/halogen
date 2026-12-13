package table

import (
	"fmt"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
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
//     while the list asks for no sort: Laravel for Go's WhereFullText on
//     PostgreSQL, MySQL and MariaDB, and on SQLite the FTS5 table
//     {table}_fts, whose columns are named after the model's;
//   - SearchModeEngine keeps the records whose keys the model's search
//     engine finds, the first 1,000 of them, which go.laravel.com/search
//     reads from the models that the application lists as Searchable.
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

// searchProblem returns what the table's search mode asks of it that it
// can't have: a full-text search, which orders what it finds by relevance,
// on a table that pages by cursor, which orders by columns alone.
func (t *Table) searchProblem() error {
	if t.searchMode != schema.SearchModeFullText || t.pages != pagingCursor {
		return nil
	}

	return fmt.Errorf("the table orders what its full-text search finds by relevance, which CursorPaginate() can't page by: remove SearchMode(schema.SearchModeFullText) or CursorPaginate()")
}

// searching records in table what the table's search mode asks of the
// list: its mode, its language, the columns of each column's own search
// that match their exact text, and the searchable text columns that the
// search folds, which a full-text index covers.
func (t *Table) searching(table *bind.Table) {
	for name, searched := range table.Individual {
		for _, column := range searched.Columns {
			if !slices.Contains(table.Text, column) || slices.Contains(table.Exact, column) {
				searched.Exact = append(searched.Exact, column)
			}
		}
		table.Individual[name] = searched
	}
	if t.searchMode != schema.SearchModeContains && t.searchMode != "" {
		table.SearchMode, table.Schema.SearchMode = t.searchMode, t.searchMode
	}
	table.SearchLanguage = t.searchLanguage
	if t.searchMode != schema.SearchModeFullText {
		return
	}
	for _, column := range table.Searchable {
		if slices.Contains(table.Text, column) && !slices.Contains(table.Exact, column) {
			table.FullText = append(table.FullText, column)
		}
	}
}
