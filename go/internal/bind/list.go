package bind

import (
	"context"
	"fmt"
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
	// Column is the model's column that the filter keeps, or "" for a
	// filter of a relationship or of a query.
	Column string
	// Default is the value that the filter takes while the query string
	// sets none, if any.
	Default *schema.FilterValue
	// Constrain returns what value keeps the records to for the request on
	// ctx, or nothing when it keeps them all, as a blank choice or an
	// invalid value does.
	Constrain func(ctx context.Context, value schema.FilterValue) ([]Constraint, error)
	// Indicators, when set, returns the chips above the list that say what
	// value keeps, which the filter's own function gives.
	Indicators func(ctx context.Context, value schema.FilterValue) ([]schema.FilterIndicator, error)
	// Query is the type of the function that narrows the list's query when
	// the filter applies, which the resource checks against its model and
	// user when it boots, or nil for a filter of a column.
	Query *Callback
	// WithoutQuery is true for a filter that applies a query of its own
	// but was given none, which the resource refuses when it boots.
	WithoutQuery bool
	// Related is the model whose records a relationship's filter chooses, or
	// nil.
	Related reflect.Type
	// Preloads is whether the list page sends a relationship's filter its
	// first options, rather than leaving them to a search.
	Preloads bool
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
	// BadgeCount is whether the list counts the records that the tab keeps,
	// which its badge shows.
	BadgeCount bool
	// Query is the type of the function that narrows the tab's records, as
	// [Filter.Query] is.
	Query *Callback
}

// Callback is the type of a builder's function over the list's query: the
// model whose query it narrows, the user it reads, and the input of a
// filter's form that it reads, if any.
type Callback struct {
	Model, User, Input reflect.Type
}

// Check returns the problem of a callback of owner, such as "the mine
// filter", over another model or user than the resource's.
func (c Callback) Check(owner string, model, user reflect.Type) error {
	if c.Model != model || c.User != user {
		return fmt.Errorf("%s's function narrows a *model.Builder[%s] for the user type *%s, but the resource lists %s for *%s: write it over *model.Builder[%s] and *%s",
			owner, c.Model.Name(), c.User.Name(), model.Name(), user.Name(), model.Name(), user.Name())
	}

	return nil
}

// Constraint keeps a list to the records whose column passes it.
type Constraint struct {
	Column string
	Op     ConstraintOp
	// Values are what Eq, Gt, Ge, Lt and Le compare with, one, what In
	// takes, and the two ends of Between.
	Values []any
	// Scope, for ConstraintScope, narrows the list's query, a
	// *model.Builder of the resource's model, for the request on ctx, and
	// returns the narrowed query.
	Scope func(ctx context.Context, query any) (any, error)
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
	// The column is greater than the value.
	ConstraintGt
	// The column is the value or greater.
	ConstraintGe
	// The column is less than the value.
	ConstraintLt
	// The column is the value or less.
	ConstraintLe
	// The column is between the two values, both included.
	ConstraintBetween
	// A function of the builder's narrows the query.
	ConstraintScope
)

// Constrain keeps b's records to those that pass every one of constraints,
// for the request on ctx.
func Constrain[M any](ctx context.Context, b *model.Builder[M], constraints []Constraint) (*model.Builder[M], error) {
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
		case ConstraintGt:
			b = b.WhereGt(constraint.Column, constraint.Values[0])
		case ConstraintGe:
			b = b.WhereGe(constraint.Column, constraint.Values[0])
		case ConstraintLt:
			b = b.WhereLt(constraint.Column, constraint.Values[0])
		case ConstraintLe:
			b = b.WhereLe(constraint.Column, constraint.Values[0])
		case ConstraintBetween:
			b = b.WhereBetween(constraint.Column, constraint.Values[0], constraint.Values[1])
		case ConstraintScope:
			narrowed, err := constraint.Scope(ctx, b)
			if err != nil {
				return nil, err
			}
			typed, ok := narrowed.(*model.Builder[M])
			if !ok {
				return nil, fmt.Errorf("halogen: a list's function narrowed a value of type %T, not the list's *model.Builder", narrowed)
			}
			b = typed
		}
	}

	return b, nil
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

// RelatedColumn is a column of the record that a belongs-to relationship
// relates to each record of a list: the relationship, the related model's
// table, the column of its key that the foreign key holds, the list's table
// and its foreign key, and the column.
type RelatedColumn struct {
	Relation, Table, Key, Owner, ForeignKey, Column string
}

// relatedAlias names the related table in a related column's subquery, so
// that a relationship to the list's own model reads its own rows.
const relatedAlias = "halogen_related"

// where returns the subquery's condition that joins the related row to the
// list's.
func (c RelatedColumn) where(dialect db.Dialect) string {
	return dialect.Quote(relatedAlias+"."+c.Key) + " = " + dialect.Quote(c.Owner+"."+c.ForeignKey)
}

// value returns the scalar subquery of the related record's column.
func (c RelatedColumn) value() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		Select(relatedAlias+"."+c.Column).
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey)
}

// held returns the scalar subquery that is 1 when the record relates a
// record whose column holds a value, and 0 otherwise.
func (c RelatedColumn) held() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		SelectRaw("count(*)").
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey).
		WhereNotNull(relatedAlias + "." + c.Column)
}

// Search keeps b's records to those that contain each word of search in one
// of columns, or in one of related, the columns of the records that they
// relate, ignoring case: PostgreSQL's ilike, a lowered like on MySQL and
// MariaDB, and SQLite's like, which ignores the case of ASCII letters alone
// until Laravel for Go folds the others (LG9). The user's text matches
// literally.
func Search[M any](ctx context.Context, b *model.Builder[M], columns []string, related []RelatedColumn, search string) *model.Builder[M] {
	words := strings.Fields(search)
	if len(words) == 0 || len(columns)+len(related) == 0 {
		return b
	}
	dialect := db.From(ctx).Dialect()
	for _, word := range words {
		pattern := ContainsPattern(word)
		b = b.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			for _, column := range columns {
				group = group.OrWhereRaw(containsSQL(dialect, column), pattern)
			}
			for _, column := range related {
				// The relationship's own scope applies to its options, not to
				// the text that the list shows, so the subquery reads the
				// related table as the column does.
				group = group.OrWhereRaw("exists (select 1 from "+dialect.Quote(column.Table+" as "+relatedAlias)+
					" where "+column.where(dialect)+" and "+containsSQL(dialect, relatedAlias+"."+column.Column)+")", pattern)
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
// OrderByNullsFirst orders b by column, as OrderBy does, with the records
// without a value first in both directions.
func OrderByNullsFirst[M any](ctx context.Context, b *model.Builder[M], column string, descending bool) *model.Builder[M] {
	b = b.OrderByRaw("case when " + db.From(ctx).Dialect().Quote(column) + " is null then 0 else 1 end")
	if descending {
		return b.OrderByDesc(column)
	}

	return b.OrderBy(column)
}

func OrderBy[M any](ctx context.Context, b *model.Builder[M], column string, descending bool) *model.Builder[M] {
	quoted := db.From(ctx).Dialect().Quote(column)
	b = b.OrderByRaw("case when " + quoted + " is null then 1 else 0 end")
	if descending {
		return b.OrderByDesc(column)
	}

	return b.OrderBy(column)
}

// OrderByRelated orders b's records by column, a column of the records that
// they relate, with the records that relate none, or one without a value,
// last in both directions, as [OrderBy] orders a column of their own.
func OrderByRelated[M any](b *model.Builder[M], column RelatedColumn, descending bool) *model.Builder[M] {
	b = b.OrderBySubDesc(column.held())
	if descending {
		return b.OrderBySubDesc(column.value())
	}

	return b.OrderBySub(column.value())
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
	// Limit is how many options to find at most, in place of the select's
	// own limit, such as one more than a filter's page shows, which tells
	// whether more follow.
	Limit int
}
