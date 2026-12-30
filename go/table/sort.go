package table

import (
	"errors"
	"fmt"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
)

// Collation is how a sort orders a text column's values (D41).
type Collation int

// The collations of a sort.
const (
	// CollationCaseInsensitive orders them alphabetically, upper and lower
	// case together: the database's own collation on PostgreSQL, MySQL and
	// MariaDB, which a UTF-8 database orders by language, and NOCASE on
	// SQLite, which folds the case of ASCII letters alone until SQLite folds
	// the others. A table that pages by cursor keeps the database's own
	// collation on SQLite too, which its cursor compares with. The default.
	CollationCaseInsensitive Collation = iota
	// CollationBinary orders them by code point, which tells case apart and
	// puts upper case first, as for paths and codes: "C" on PostgreSQL,
	// utf8mb4_bin on MySQL and MariaDB, and SQLite's own BINARY.
	CollationBinary
)

// SortCollation sets how a sort by the column orders its text, such as
// table.CollationBinary for paths and codes. It sorts alphabetically, upper
// and lower case together, by default. A column that isn't text keeps the
// panel from booting.
func (c *TextColumn) SortCollation(collation Collation) *TextColumn {
	c.collation = collation

	return c
}

func matching(table *bind.Table, column bound, options columnOptions) error {
	name, shown := column.base.Name, column.source
	if options.nullsFirst {
		table.NullsFirst = append(table.NullsFirst, name)
	}
	if !options.exact && options.collation == CollationCaseInsensitive {
		return nil
	}
	setter := "SortCollation orders"
	if options.exact {
		setter = "WithoutSearchFolding matches"
	}
	var columns []string
	switch {
	case shown.computed != nil:
		columns = append(slices.Clone(shown.searchBy), shown.sortBy...)
	case shown.related != nil:
		if !isText(shown.field.Type) && !bind.IsLocaleMap(shown.field.Type) {
			return fmt.Errorf("the %s column holds %s, but %s text alone: leave it off", name, shown.field.Type, setter)
		}
		shown.related.Exact = options.exact
	case shown.joinRow != nil:
		return fmt.Errorf("the %s column shows a column of a join row, which the list neither sorts nor searches by: leave it off", name)
	case column.translatable:
		columns = []string{name}
	case shown.aggregate != nil && !options.exact && isText(shown.field.Type):
	case shown.aggregate != nil || !isText(shown.field.Type):
		return fmt.Errorf("the %s column holds %s, but %s text alone: leave it off", name, shown.field.Type, setter)
	default:
		columns = []string{name}
	}
	var problems []error
	for _, model := range columns {
		if !slices.Contains(table.Text, model) && !column.translatable {
			problems = append(problems, fmt.Errorf("the %s column is computed from %s, which isn't text, but %s text alone: leave it off", name, model, setter))
		}
	}
	if options.exact && shown.related == nil {
		for _, model := range columns {
			if !slices.Contains(table.Exact, model) {
				table.Exact = append(table.Exact, model)
			}
		}
	}
	if options.collation == CollationBinary {
		table.Binary = append(table.Binary, name)
	}

	return errors.Join(problems...)
}

// A searched column that isn't text matches its own text exactly, having no case or accents to fold, but a translatable
// one, whose locales hold text.
func settled(table *bind.Table) error {
	for _, column := range table.Searchable {
		if !slices.Contains(table.Text, column) && !slices.Contains(table.Exact, column) && !slices.Contains(table.Translatable, column) {
			table.Exact = append(table.Exact, column)
		}
	}
	if !table.Cursor {
		return nil
	}
	var problems []error
	for _, name := range table.Sortable {
		columns, computed := table.SortBy[name]
		if !computed {
			columns = []string{name}
		}
		for _, column := range columns {
			switch {
			case !slices.Contains(table.Nullable, column):
			case computed:
				problems = append(problems, fmt.Errorf("the table pages by cursor, which can't sort the %s column by %s, which may hold NULL: sort it by columns that hold none, or page by number", name, column))
			default:
				problems = append(problems, fmt.Errorf("the table pages by cursor, which can't sort by the %s column, which may hold NULL: leave it unsortable, or page by number", name))
			}
		}
	}

	return errors.Join(problems...)
}
