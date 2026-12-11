package bind

import (
	"context"
	"reflect"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// Filter is a table's filter, which ?filter[name]= sets.
type Filter struct {
	// Name is the filter's key in the query string.
	Name string
	// Default is the value that the filter takes while the query string
	// sets none, if any.
	Default *schema.FilterValue
	// Constrain returns what value keeps the records to, or nothing when it
	// keeps them all, as a blank choice does.
	Constrain func(value schema.FilterValue) []Constraint
	// Related is the model whose records a relationship's filter chooses, or
	// nil.
	Related reflect.Type
	// Options, when set, finds the options of a relationship's filter, which
	// the filter-options endpoint answers with as the user types.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// OptionLabels, when set, finds the labels of the chosen options, which
	// the list preloads.
	OptionLabels func(ctx context.Context, values []string) ([]schema.SelectOption, error)
}

// Tab is a table's tab, which ?tab= chooses, and which keeps the list to
// its constraints.
type Tab struct {
	Name        string
	Constraints []Constraint
}

// Constraint keeps a list to the records whose column passes it.
type Constraint struct {
	Column string
	Op     ConstraintOp
	// Values are what Eq compares with, one, and what In takes.
	Values []any
}

// ConstraintOp is how a [Constraint] tests its column.
type ConstraintOp int

// The tests of a constraint.
const (
	// The column equals the value.
	ConstraintEq ConstraintOp = iota + 1
	// The column equals one of the values.
	ConstraintIn
	// The column is null.
	ConstraintNull
	// The column isn't null.
	ConstraintNotNull
)

// Constrain keeps b's records to those that pass every one of constraints.
func Constrain[M any](b *model.Builder[M], constraints []Constraint) *model.Builder[M] {
	for _, constraint := range constraints {
		switch constraint.Op {
		case ConstraintEq:
			b = b.WhereEq(constraint.Column, constraint.Values[0])
		case ConstraintIn:
			b = b.WhereIn(constraint.Column, constraint.Values)
		case ConstraintNull:
			b = b.WhereNull(constraint.Column)
		case ConstraintNotNull:
			b = b.WhereNotNull(constraint.Column)
		}
	}

	return b
}

// likeEscape is the character that escapes the wildcards of a search's
// pattern. It isn't a backslash, which MySQL's string literals read as an
// escape of their own, so that one clause runs on every database (D41).
const likeEscape = "!"

// ContainsPattern returns the like pattern of text that contains term, with
// the term's wildcards escaped so that they match only themselves, until
// Laravel for Go's WhereLike escapes them (LG9).
func ContainsPattern(term string) string {
	escaped := strings.NewReplacer(likeEscape, likeEscape+likeEscape, "%", likeEscape+"%", "_", likeEscape+"_").Replace(term)

	return "%" + escaped + "%"
}

// Search keeps b's records to those that contain each word of search in one
// of columns, ignoring case: PostgreSQL's ilike, a lowered like on MySQL and
// MariaDB, and SQLite's like, which ignores the case of ASCII letters alone
// until Laravel for Go folds the others (LG9). The user's text matches
// literally.
func Search[M any](ctx context.Context, b *model.Builder[M], columns []string, search string) *model.Builder[M] {
	words := strings.Fields(search)
	if len(words) == 0 || len(columns) == 0 {
		return b
	}
	dialect := db.From(ctx).Dialect()
	for _, word := range words {
		pattern := ContainsPattern(word)
		b = b.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			for _, column := range columns {
				group = group.OrWhereRaw(containsSQL(dialect, column), pattern)
			}
			return group
		})
	}

	return b
}

// containsSQL returns the clause that matches column against a contains
// pattern, ignoring case, on dialect.
func containsSQL(dialect db.Dialect, column string) string {
	quoted := dialect.Quote(column)
	switch dialect {
	case db.Postgres:
		return "cast(" + quoted + " as text) ilike ? escape '" + likeEscape + "'"
	case db.MySQL, db.MariaDB:
		return "lower(" + quoted + ") like lower(?) escape '" + likeEscape + "'"
	}

	return quoted + " like ? escape '" + likeEscape + "'"
}

// OrderBy orders b's records by column, with its nulls last in both
// directions on every database (D41), through a key of Halogen's own until
// Laravel for Go orders nulls itself (LG8).
func OrderBy[M any](ctx context.Context, b *model.Builder[M], column string, descending bool) *model.Builder[M] {
	quoted := db.From(ctx).Dialect().Quote(column)
	b = b.OrderByRaw("case when " + quoted + " is null then 1 else 0 end")
	if descending {
		return b.OrderByDesc(column)
	}

	return b.OrderBy(column)
}

// OptionsQuery is what the field-options endpoint asks of a select's
// options: ?search=, the text that the user typed; ?parent=, the values of
// the fields that the options depend on, in order; and ?record=, the route
// key of the record being edited, which a select that ignores it leaves out.
type OptionsQuery struct {
	Search  string
	Parents []string
	Record  string
	// Base, for a relationship's options, is the related model's query that
	// the options keep to, a *model.Builder of the related model: the scope
	// of its resource in the panel. Without it, they are all its records.
	Base any
}
