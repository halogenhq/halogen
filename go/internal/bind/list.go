package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"unicode"

	"go.laravel.com/db"
	"go.laravel.com/model"
	laravelsearch "go.laravel.com/search"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/fulltext"
	"halogenhq.dev/halogen/schema"
)

// Filter is a table's filter, which ?filter[name]= sets.
type Filter struct {
	// WithoutColumns narrows a query builder and its schema together for this request.
	WithoutColumns func(filter *Filter, withheld []string) error
	Constraints    jsontext.Value
	Choices        []string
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
	// Values are what Eq, GT, GTE, LT and LTE compare with, one, what In
	// takes, and the two ends of Between.
	Values []any
	// Scope, for ConstraintScope, narrows the list's query, a
	// *model.Builder of the resource's model, for the request on ctx, and
	// returns the narrowed query.
	Scope func(ctx context.Context, query any) (any, error)
	// Groups, for ConstraintAny, are the groups of constraints of which a
	// record passes every one of any.
	Groups [][]Constraint
	// Sub, for ConstraintInSub, returns the subquery of the values that the
	// column may hold, for the request on ctx.
	Sub func(ctx context.Context) *db.Query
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
	// The column differs from the value.
	ConstraintNe
	// The column equals none of the values.
	ConstraintNotIn
	// The column matches the like pattern, whatever the case.
	ConstraintLike
	// The column doesn't match the like pattern.
	ConstraintNotLike
	// The column is outside the two values.
	ConstraintNotBetween
	// The relationship that Column names relates a record.
	ConstraintHas
	// The relationship that Column names relates none.
	ConstraintDoesntHave
	// The record passes every constraint of one of the Groups.
	ConstraintAny
	// The column equals one of the values that Sub selects.
	ConstraintInSub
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
		case ConstraintInSub:
			b = b.WhereIn(constraint.Column, constraint.Sub(ctx))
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
		case ConstraintNe:
			b = b.WhereNe(constraint.Column, constraint.Values[0])
		case ConstraintNotIn:
			b = b.WhereNotIn(constraint.Column, constraint.Values)
		case ConstraintLike, ConstraintNotLike:
			b = b.WhereRaw(dialect.Like(db.From(ctx).Dialect(), constraint.Column, constraint.Values[0].(string), constraint.Op == ConstraintNotLike))
		case ConstraintNotBetween:
			b = b.WhereGroup(func(g *model.Builder[M]) *model.Builder[M] {
				return g.WhereLt(constraint.Column, constraint.Values[0]).OrWhereGt(constraint.Column, constraint.Values[1])
			})
		case ConstraintHas:
			b = b.Has(constraint.Column)
		case ConstraintDoesntHave:
			b = b.DoesntHave(constraint.Column)
		case ConstraintAny:
			var err error
			b = b.WhereGroup(func(either *model.Builder[M]) *model.Builder[M] {
				for _, group := range constraint.Groups {
					either = either.OrWhereGroup(func(all *model.Builder[M]) *model.Builder[M] {
						constrained, failed := Constrain(ctx, all, group)
						if failed != nil {
							err = failed
							return all
						}
						return constrained
					})
				}
				return either
			})
			if err != nil {
				return nil, err
			}
		case ConstraintScope:
			var err error
			b = b.Scope(func(b *model.Builder[M]) *model.Builder[M] {
				narrowed, failed := constraint.Scope(ctx, b)
				if failed != nil {
					err = failed
					return b
				}
				typed, ok := narrowed.(*model.Builder[M])
				if !ok {
					err = fmt.Errorf("halogen: a list's function narrowed a value of type %T, not the list's *model.Builder", narrowed)
					return b
				}
				return typed
			})
			if err != nil {
				return nil, err
			}
		}
	}

	return b, nil
}

// RelatedColumn is a column of the record that a belongs-to relationship
// relates to each record of a list: the relationship, the related model's
// table, the column of its key that the foreign key holds, the list's table
// and its foreign key, and the column.
type RelatedColumn struct {
	Relation, Table, Key, Owner, ForeignKey, Column string
	// Text is whether the column holds text, which a sort compares in a
	// collation.
	Text bool
	// Exact is whether a search matches the column's exact text, telling
	// case and accents apart, rather than folding them.
	Exact bool
}

// relatedAlias names the related table in a related column's subquery, so
// that a relationship to the list's own model reads its own rows.
const relatedAlias = "halogen_related"

// where returns the subquery's condition that joins the related row to the
// list's.
func (c RelatedColumn) where(d db.Dialect) string {
	return d.Quote(relatedAlias+"."+c.Key) + " = " + d.Quote(c.Owner+"."+c.ForeignKey)
}

// value returns the scalar subquery of the related record's column.
func (c RelatedColumn) value() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		Select(relatedAlias+"."+c.Column).
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey)
}

// valueSQL returns value's subquery as SQL, which a sort collates.
func (c RelatedColumn) valueSQL(d db.Dialect) string {
	return "(select " + d.Quote(relatedAlias+"."+c.Column) + " from " + d.Quote(c.Table+" as "+relatedAlias) + " where " + c.where(d) + ")"
}

// held returns the scalar subquery that is 1 when the record relates a
// record whose column holds a value, and 0 otherwise.
func (c RelatedColumn) held() *db.Query {
	return db.Table(c.Table+" as "+relatedAlias).
		SelectRaw("count(*)").
		WhereColumn(relatedAlias+"."+c.Key, "=", c.Owner+"."+c.ForeignKey).
		WhereNotNull(relatedAlias + "." + c.Column)
}

// Searched are the columns that a search looks in, and how it matches them.
type Searched struct {
	Whole bool
	// Columns are the model's columns.
	Columns []string
	// Exact are those of Columns whose search matches their exact text,
	// telling case and accents apart, rather than folding them.
	Exact []string
	// Related are the columns of the records that a belongs-to relationship
	// relates.
	Related []RelatedColumn
	// Mode is how the search matches Columns, as Contains does when empty.
	Mode schema.SearchMode
	// Language is PostgreSQL's text search configuration of a full-text
	// search, or "" for english.
	Language string
	// FullText are those of Columns that a full-text search finds its words
	// in: the text columns that the search folds, which the model's
	// full-text index covers.
	FullText []string
	// Table and Key are the model's table and its key's column, by which a
	// full-text search on SQLite and an engine's search keep the records.
	Table, Key string
}

// maxSearchLength and maxSearchTerms bound what one search asks of the
// database, as Rust's MAX_SEARCH_LENGTH and MAX_SEARCH_TERMS do.
const (
	maxSearchLength = 1000
	maxSearchTerms  = 50
)

// SearchPhrase trims and limits a whole-input search.
func SearchPhrase(search string) string {
	phrase := []rune(strings.TrimSpace(search))
	return string(phrase[:min(len(phrase), maxSearchLength)])
}

// Search keeps b's records to those that search finds in searched's
// columns, in its mode (D41), and reports whether a search engine found
// more of them than the list reads. By default each term of search is
// contained in one of the columns, ignoring case and accents but in its
// exact columns, and the user's text matches literally.
func Search[M any](ctx context.Context, b *model.Builder[M], searched Searched, search string) (*model.Builder[M], bool, error) {
	var words []string
	if !searched.Whole {
		words = searchTerms(search)
	} else if phrase := SearchPhrase(search); phrase != "" {
		words = []string{phrase}
	}
	if len(words) == 0 {
		return b, false, nil
	}
	switch searched.Mode {
	case schema.SearchModeEngine:
		return engineSearch(ctx, b, searched, search)
	case schema.SearchModeFullText:
		if len(searched.FullText) > 0 {
			found, err := fullTextSearch(ctx, b, searched, words)
			return found, false, err
		}
	}

	return containsSearch(ctx, b, searched, words), false, nil
}

// containsSearch keeps b's records that contain each of words in one of
// searched's columns, through a trigram index in Trigram mode.
func containsSearch[M any](ctx context.Context, b *model.Builder[M], searched Searched, words []string) *model.Builder[M] {
	if len(searched.Columns)+len(searched.Related) == 0 {
		return b
	}
	d := db.From(ctx).Dialect()
	contains := dialect.Contains
	if searched.Mode == schema.SearchModeTrigram {
		contains = dialect.Trigram
	}
	for _, word := range words {
		b = b.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			for _, column := range searched.Columns {
				group = group.OrWhereRaw(contains(d, column, word, !slices.Contains(searched.Exact, column)))
			}
			for _, column := range searched.Related {
				// The relationship's own scope applies to its options, not to
				// the text that the list shows, so the subquery reads the
				// related table as the column does.
				clause, value := dialect.Contains(d, relatedAlias+"."+column.Column, word, !column.Exact)
				group = group.OrWhereRaw("exists (select 1 from "+d.Quote(column.Table+" as "+relatedAlias)+
					" where "+column.where(d)+" and "+clause+")", value)
			}
			return group
		})
	}

	return b
}

// fullTextSearch keeps b's records whose full-text columns hold every one
// of words in the model's full-text index, or that match each word in
// another of searched's columns: a relationship's, a value's such as the
// key's, or a text column that the search doesn't fold. MySQL's and
// MariaDB's index may hold none of the words, as with stop words alone,
// which then match in those other columns alone.
func fullTextSearch[M any](ctx context.Context, b *model.Builder[M], searched Searched, words []string) (*model.Builder[M], error) {
	var others []Field
	for _, name := range searched.Columns {
		if !slices.Contains(searched.FullText, name) {
			field, err := ColumnOf(reflect.TypeFor[M](), name)
			if err != nil {
				return nil, err
			}
			others = append(others, field)
		}
	}

	var err error
	b = b.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
		if clause, value, ok := fullTextMatch(ctx, searched, words); ok {
			group = group.WhereRaw(clause, value)
		} else if search, ok := fullText(ctx, searched, words); ok {
			group = group.WhereFullText(search)
		} else {
			group = group.WhereRaw("1 = 0")
		}
		if len(others)+len(searched.Related) == 0 {
			return group
		}
		return group.OrWhereGroup(func(base *model.Builder[M]) *model.Builder[M] {
			var found *model.Builder[M]
			found, err = otherMatches(ctx, base, others, searched.Related, words)
			return found
		})
	})
	return b, err
}

// A word that can't match outside the index rules out this entire branch.
// Even a redundant OR can keep the planner from using the full-text index.
func otherMatches[M any](ctx context.Context, base *model.Builder[M], columns []Field, related []RelatedColumn, words []string) (*model.Builder[M], error) {
	b := base
	for _, word := range words {
		var matched bool
		var err error
		b = b.WhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			group, matched, err = matchWord(ctx, group, columns, related, word)
			return group
		})
		if err != nil || !matched {
			return base, err
		}
	}
	return b, nil
}

const maxRelatedMatches = 1000

func matchWord[M any](ctx context.Context, b *model.Builder[M], columns []Field, related []RelatedColumn, word string) (*model.Builder[M], bool, error) {
	d := db.From(ctx).Dialect()
	matched := false
	for _, field := range columns {
		t := field.Type
		if t.Kind() == reflect.Pointer {
			t = t.Elem()
		}
		switch t.Kind() {
		case reflect.Bool, reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
			reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Float32, reflect.Float64:
			value := reflect.New(t)
			if word == "null" || json.Unmarshal([]byte(word), value.Interface()) != nil {
				continue
			}
			b = b.OrWhereEq(field.Column, value.Elem().Interface())
		default:
			b = b.OrWhereRaw(dialect.Contains(d, field.Column, word, false))
		}
		matched = true
	}
	for _, column := range related {
		// A short list of keys lets the foreign key's index participate
		// alongside the full-text index. Keep large sets in the database.
		rows := db.Table(column.Table).WhereRaw(dialect.Contains(d, column.Column, word, !column.Exact))
		keys, err := rows.Limit(maxRelatedMatches + 1).Pluck[any](ctx, column.Key)
		if err != nil {
			return b, false, err
		}
		if len(keys) == 0 {
			continue
		}
		b = b.OrWhereGroup(func(group *model.Builder[M]) *model.Builder[M] {
			if len(keys) > maxRelatedMatches {
				return group.WhereIn(column.ForeignKey, rows.Select(column.Key))
			}
			return group.WhereIn(column.ForeignKey, keys)
		})
		matched = true
	}
	return b, matched, nil
}

// fullText returns the db.FullText search of words in searched's full-text
// columns on PostgreSQL, MySQL and MariaDB, in the table's text search
// configuration on PostgreSQL, and false on SQLite, and when MySQL's index
// holds none of the words.
func fullText(ctx context.Context, searched Searched, words []string) (db.FullText, bool) {
	search := db.FullText{Columns: searched.FullText, Language: searched.Language}
	switch db.From(ctx).Dialect() {
	case db.Postgres:
		search.Terms, search.Mode = fulltext.Postgres(words), db.WebSearch
	case db.MySQL, db.MariaDB:
		search.Terms, search.Mode = fulltext.MySQL(words), db.Boolean
	default:
		return db.FullText{}, false
	}

	return search, search.Terms != ""
}

// fullTextMatch returns the condition that the model's FTS5 table on SQLite
// holds every one of words in searched's full-text columns alone, with the
// query that it binds, and false on another engine.
func fullTextMatch(ctx context.Context, searched Searched, words []string) (string, any, bool) {
	d := db.From(ctx).Dialect()
	if d != db.SQLite {
		return "", nil, false
	}
	fts := d.Quote(fulltext.Table(searched.Table))

	return d.Quote(searched.Table+"."+searched.Key) + " in (select rowid from " + fts + " where " + fts + " match ?)",
		fulltext.FTS5(searched.FullText, words), true
}

// Relevance orders b's records by how relevant they are to a full-text
// search of search in searched's full-text columns, the most relevant
// first: Laravel for Go's relevance, or FTS5's rank on SQLite. It leaves b
// as it is when the search has nothing to find.
func Relevance[M any](ctx context.Context, b *model.Builder[M], searched Searched, search string) *model.Builder[M] {
	words := searchTerms(search)
	if searched.Mode != schema.SearchModeFullText || len(searched.FullText) == 0 || len(words) == 0 {
		return b
	}
	if search, ok := fullText(ctx, searched, words); ok {
		return b.OrderByRelevance(search)
	}
	d := db.From(ctx).Dialect()
	if d != db.SQLite {
		return b
	}
	fts := d.Quote(fulltext.Table(searched.Table))

	// DISTINCT on unique rowids prevents SQLite from flattening the
	// scores and running MATCH once per record.
	return b.OrderByRaw("(select score from (select distinct rowid as halogen_key, rank as score from "+fts+
		" where "+fts+" match ?) as halogen_ranked where halogen_key = "+d.Quote(searched.Table+"."+searched.Key)+") asc nulls last",
		fulltext.FTS5(searched.FullText, words))
}

// engineSearch keeps b's records whose keys the model's search engine finds
// for search, up to fulltext.MaxEngineResults of them, and reports whether
// it found more.
func engineSearch[M any](ctx context.Context, b *model.Builder[M], searched Searched, text string) (*model.Builder[M], bool, error) {
	keys, err := laravelsearch.Query[M](strings.TrimSpace(text)).Limit(fulltext.MaxEngineResults + 1).Keys(ctx)
	if err != nil {
		return nil, false, err
	}
	capped := len(keys) > fulltext.MaxEngineResults

	return b.WhereIn(searched.Table+"."+searched.Key, keys[:min(len(keys), fulltext.MaxEngineResults)]), capped, nil
}

// searchTerms returns the terms of search that a record must each match:
// its words, with a quoted phrase, as in `"rust release" notes`, as one
// term. The search is cut to maxSearchLength characters, and one of more
// than maxSearchTerms terms is searched for as a whole.
func searchTerms(search string) []string {
	search = strings.TrimSpace(search)
	if runes := []rune(search); len(runes) > maxSearchLength {
		search = string(runes[:maxSearchLength])
	}
	var terms []string
	var term strings.Builder
	quoted := false
	for _, character := range search {
		switch {
		case character == '"':
			quoted = !quoted
		case unicode.IsSpace(character) && !quoted:
			terms = append(terms, strings.TrimSpace(term.String()))
			term.Reset()
		default:
			term.WriteRune(character)
		}
	}
	terms = slices.DeleteFunc(append(terms, strings.TrimSpace(term.String())), func(term string) bool { return term == "" })
	if len(terms) > maxSearchTerms {
		return []string{search}
	}

	return terms
}

// OrderBy orders b's records by column, a column of text that may hold
// NULL, with its nulls last in both directions on every database (D41).
func OrderBy[M any](ctx context.Context, b *model.Builder[M], column string, descending bool) *model.Builder[M] {
	return order(ctx, b, column, ordering{nullable: true, text: true}, descending)
}

// ordering is how a sort orders a column beyond its direction (D41).
type ordering struct {
	// nullable orders the records without a value apart from the others:
	// first when nullsFirst, or else last.
	nullable, nullsFirst bool
	// text compares the column's text in a collation: by code point when
	// binary, or else alphabetically, upper and lower case together.
	text, binary bool
}

// order orders b's records by column as o says, in either direction.
func order[M any](ctx context.Context, b *model.Builder[M], column string, o ordering, descending bool) *model.Builder[M] {
	d := db.From(ctx).Dialect()
	if o.nullable {
		b = b.OrderByRaw(dialect.NullsKey(d, column, o.nullsFirst))
	}
	switch {
	case o.text:
		direction := " asc"
		if descending {
			direction = " desc"
		}
		return b.OrderByRaw(dialect.Collated(d, column, o.binary) + direction)
	case descending:
		return b.OrderByDesc(column)
	}

	return b.OrderBy(column)
}

// orderByRelated orders b's records by column, a column of the records
// that they relate, as o says, as [order] orders a column of their own: the
// records that relate none, or one without a value, last in both
// directions unless o puts them first, and its text in its collation.
func orderByRelated[M any](ctx context.Context, b *model.Builder[M], column RelatedColumn, o ordering, descending bool) *model.Builder[M] {
	if o.nullsFirst {
		b = b.OrderBySub(column.held())
	} else {
		b = b.OrderBySubDesc(column.held())
	}
	switch {
	case o.text:
		d := db.From(ctx).Dialect()
		direction := " asc"
		if descending {
			direction = " desc"
		}
		return b.OrderByRaw(dialect.Collate(d, column.valueSQL(d), o.binary) + direction)
	case descending:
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
