package bind

import (
	"cmp"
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
// model whose query it narrows, and the user it reads.
type Callback struct {
	Model, User reflect.Type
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

// A relationship to the list's own model reads its own rows through the alias.
const relatedAlias = "halogen_related"

func (c RelatedColumn) where(d db.Dialect) string {
	return d.Quote(relatedAlias+"."+c.Key) + " = " + d.Quote(c.Owner+"."+c.ForeignKey)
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
	// Vector is whether a full-text search on PostgreSQL reads the table's
	// search_vector column, a stored tsvector, in place of an index of
	// FullText.
	Vector bool
	// FullText are those of Columns that a full-text search finds its words
	// in: the text columns that the search folds, which the model's
	// full-text index covers.
	FullText []string
	// Table and Key are the model's table and its key's column, by which a
	// full-text search on SQLite and an engine's search keep the records.
	Table, Key string
}

// What one search asks of the database at most, as Rust's MAX_SEARCH_LENGTH and MAX_SEARCH_TERMS.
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

func fullTextSearch[M any](ctx context.Context, b *model.Builder[M], searched Searched, words []string) (*model.Builder[M], error) {
	matches, err := fullTextMatches(ctx, reflect.TypeFor[M](), searched, words)
	if err != nil {
		return nil, err
	}
	for _, m := range matches {
		switch {
		case m.fullText != nil:
			b = b.WhereFullText(*m.fullText)
		case m.clause != "":
			b = b.WhereRaw(m.clause, m.args...)
		default:
			b = b.WhereIn(m.column, m.values)
		}
	}

	return b, nil
}

// match is a condition of a search, which a query of any model takes: a full-text search, a clause with its
// arguments, or a column with the values, or the query of the values, that it holds one of.
type match struct {
	fullText *db.FullText
	clause   string
	args     []any
	column   string
	values   any
}

// The records that the index finds, and those that match each word in the columns and the relationships that it
// doesn't cover.
func fullTextMatches(ctx context.Context, listed reflect.Type, searched Searched, words []string) ([]match, error) {
	var branches [][]match
	if found, ok := indexMatch(db.From(ctx).Dialect(), searched, words); ok {
		branches = append(branches, []match{found})
	}
	elsewhere := make([][]match, len(words))
	for i, word := range words {
		var err error
		if elsewhere[i], err = wordMatches(ctx, listed, searched, word); err != nil {
			return nil, err
		}
	}

	return searched.found(branches, elsewhere), nil
}

// A word that matches nothing outside the index leaves the index alone.
func (s Searched) found(branches [][]match, elsewhere [][]match) []match {
	switch {
	case slices.ContainsFunc(elsewhere, func(word []match) bool { return len(word) == 0 }):
	case len(elsewhere) == 1:
		for _, m := range elsewhere[0] {
			branches = append(branches, []match{m})
		}
	default:
		every := make([]match, len(elsewhere))
		for i, word := range elsewhere {
			ways := make([][]match, len(word))
			for j, m := range word {
				ways[j] = []match{m}
			}
			every[i] = s.anyByKey(ways)[0]
		}
		branches = append(branches, every)
	}
	if len(branches) == 0 {
		return []match{{clause: "1 = 0"}}
	}

	return s.anyByKey(branches)
}

// No engine reads a full-text index and another one for the two sides of an or, where each branch alone reads its own.
// The union is a table of the subquery rather than the subquery itself, since MySQL joins the keys of a single select
// alone.
func (s Searched) anyByKey(branches [][]match) []match {
	if len(branches) == 1 {
		return branches[0]
	}
	key := s.Table + "." + s.Key
	var union *db.Query
	for _, branch := range branches {
		keys := db.Table(s.Table).Select(key + " as halogen_found_key")
		for _, m := range branch {
			keys = m.where(keys)
		}
		if union == nil {
			union = keys
		} else {
			union = union.Union(keys)
		}
	}

	return []match{{column: key, values: db.TableSub(union, "halogen_found").Select("halogen_found.halogen_found_key")}}
}

func (m match) where(q *db.Query) *db.Query {
	switch {
	case m.fullText != nil:
		return q.WhereFullText(*m.fullText)
	case m.clause != "":
		return q.WhereRaw(m.clause, m.args...)
	}

	return q.WhereIn(m.column, m.values)
}

const maxRelatedMatches = 1000

func wordMatches(ctx context.Context, listed reflect.Type, searched Searched, word string) ([]match, error) {
	d := db.From(ctx).Dialect()
	var matches []match
	for _, name := range searched.Columns {
		if slices.Contains(searched.FullText, name) {
			continue
		}
		field, err := ColumnOf(listed, name)
		if err != nil {
			return nil, err
		}
		column := searched.Table + "." + name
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
			matches = append(matches, match{column: column, values: []any{value.Elem().Interface()}})
		default:
			clause, value := dialect.Contains(d, column, word, false)
			matches = append(matches, match{clause: clause, args: []any{value}})
		}
	}
	for _, column := range searched.Related {
		// A short list of keys reads the foreign key's index, and a long one stays in the database.
		rows := db.Table(column.Table).WhereRaw(dialect.Contains(d, column.Column, word, !column.Exact))
		keys, err := rows.Limit(maxRelatedMatches + 1).Pluck[any](ctx, column.Key)
		if err != nil {
			return nil, err
		}
		related := match{column: searched.Table + "." + column.ForeignKey, values: keys}
		if len(keys) > maxRelatedMatches {
			related.values = rows.Select(column.Key)
		}
		if len(keys) > 0 {
			matches = append(matches, related)
		}
	}

	return matches, nil
}

// False when the index holds none of the words, as MySQL's and MariaDB's holds no stop word.
func indexMatch(d db.Dialect, searched Searched, words []string) (match, bool) {
	if d == db.SQLite {
		fts := d.Quote(fulltext.Table(searched.Table))
		return match{
			clause: d.Quote(searched.Table+"."+searched.Key) + " in (select rowid from " + fts + " where " + fts + " match ?)",
			args:   []any{fulltext.FTS5(searched.FullText, words)},
		}, true
	}
	if d == db.Postgres && searched.Vector {
		return match{
			clause: fulltext.VectorMatch(d, searched.Table),
			args:   []any{cmp.Or(searched.Language, "english"), fulltext.Postgres(words)},
		}, true
	}
	search := db.FullText{Language: searched.Language, Terms: fulltext.Postgres(words), Mode: db.WebSearch}
	if d != db.Postgres {
		search.Terms, search.Mode = fulltext.MySQL(words), db.Boolean
	}
	for _, name := range searched.FullText {
		search.Columns = append(search.Columns, searched.Table+"."+name)
	}

	return match{fullText: &search}, search.Terms != ""
}

// Relevance orders b's records by how relevant they are to a full-text
// search of search in searched's full-text columns, the most relevant
// first, and those that its index doesn't find after them. It returns the
// scores that the order reads, which [Ranked] joins b's records with, or b
// as it is and none when the index has nothing to find.
func Relevance[M any](ctx context.Context, b *model.Builder[M], searched Searched, search string) (*model.Builder[M], *db.Query) {
	terms, scores := searched.relevance(db.From(ctx).Dialect(), search)

	return ordered(b, terms), scores
}

const (
	rankedAlias = "halogen_ranked"
	rankedKey   = "halogen_ranked_key"
	rankedScore = "halogen_ranked_score"
)

// The scores of the rows that the index matches join the records by their keys, so that the database ranks those rows
// alone, not the records found through an author's name.
func (s Searched) relevance(d db.Dialect, search string) ([]orderTerm, *db.Query) {
	words := searchTerms(search)
	if s.Mode != schema.SearchModeFullText || len(s.FullText) == 0 || len(words) == 0 {
		return nil, nil
	}
	found, ok := indexMatch(d, s, words)
	if !ok {
		return nil, nil
	}
	score := rankedAlias + "." + rankedScore
	terms := []orderTerm{{sql: dialect.NullsKey(d, score, false)}, {column: score, descending: d != db.SQLite}}
	if d == db.SQLite {
		fts := fulltext.Table(s.Table)
		// Distinct, a no-op on rowids, keeps SQLite from flattening the scores into the join, which would run the match
		// once per record.
		return terms, db.Table(fts).
			SelectRaw("rowid as "+rankedKey).
			SelectRaw("rank as "+rankedScore).
			WhereRaw(d.Quote(fts)+" match ?", found.args...).
			Distinct()
	}

	scores := found.where(db.Table(s.Table).Select(s.Table + "." + s.Key + " as " + rankedKey))
	if found.fullText == nil {
		return terms, scores.SelectRaw(fulltext.VectorScore(d, s.Table)+" as "+rankedScore, found.args...)
	}

	return terms, scores.SelectRaw(fulltext.Score(d, found.fullText.Columns, s.Language)+" as "+rankedScore, found.fullText.Terms)
}

func engineSearch[M any](ctx context.Context, b *model.Builder[M], searched Searched, text string) (*model.Builder[M], bool, error) {
	keys, err := laravelsearch.Query[M](strings.TrimSpace(text)).Limit(fulltext.MaxEngineResults + 1).Keys(ctx)
	if err != nil {
		return nil, false, err
	}
	capped := len(keys) > fulltext.MaxEngineResults

	return b.WhereIn(searched.Table+"."+searched.Key, keys[:min(len(keys), fulltext.MaxEngineResults)]), capped, nil
}

// A quoted phrase is one term, and a search of more than maxSearchTerms terms is one term as a whole.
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
