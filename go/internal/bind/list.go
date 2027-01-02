package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"unicode"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/fulltext"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Filter is a table's filter, which ?filter[name]= sets.
type Filter struct {
	// Site is where the host declares it.
	Site callsite.Site
	// WithoutColumns narrows a query builder and its schema together for this request.
	WithoutColumns func(filter *Filter, withheld []string) error
	Constraints    jsontext.Value
	Choices        []string
	// Name is the filter's key in the query string.
	Name string
	// VisibleFor, when set, decides who sees the filter.
	VisibleFor *Ability
	// Column is the model's column that the filter keeps, or "" for a
	// filter of a relationship or of a query.
	Column string
	// Tells are the columns that a filter of a relationship tells the values
	// of: its foreign key, and the related column that titles its options, as
	// category__name.
	Tells []string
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
	// Callbacks are the types of the functions that narrow the list's query
	// when the filter applies, which the resource checks against its model
	// and user when it boots. A filter of a column has none.
	Callbacks []Callback
	// WithoutQuery is true for a filter that applies a query of its own
	// but was given none, which the resource refuses when it boots.
	WithoutQuery bool
	// Input is the type of the object that a custom filter's value holds, and
	// Inputs are the fields of a query filter's form, for a client without the
	// panel's pages to send them.
	Input  reflect.Type
	Inputs []Input
	// FormValues, when set, returns what the fields of a query filter's form hold for value, as JSON by
	// column, or nil for a value that the form's rules refuse.
	FormValues func(ctx context.Context, value schema.FilterValue) (map[string]jsontext.Value, error)
	// Related is the model whose records a relationship's filter chooses, or
	// nil.
	Related reflect.Type
	// Preloads is whether the list page sends a relationship's filter its
	// first options, rather than leaving them to a search.
	Preloads bool
	// LoadOptions, when set, returns the options of a select filter's
	// OptionsFunc for the request on ctx, which the list page reads on each
	// visit, and LoadOptionsUser is the type of the user that it takes.
	LoadOptions     func(ctx context.Context) ([]schema.SelectOption, error)
	LoadOptionsUser reflect.Type
	// Locales is whether the filter's options are the panel's content
	// locales, which each request labels.
	Locales bool
	// Options, when set, finds the options of a relationship's filter, which
	// the filter-options endpoint answers with as the user types.
	Options func(ctx context.Context, query OptionsQuery) ([]schema.SelectOption, error)
	// OptionLabels, when set, finds the labels of the chosen options, which
	// the list preloads, among the records of base, the related model's query
	// that the user on ctx reaches.
	OptionLabels func(ctx context.Context, base rows.Rows, values []string) ([]schema.SelectOption, error)
}

// Tab is a table's tab, which ?tab= chooses, and which keeps the list to
// its constraints.
type Tab struct {
	// Site is where the host declares it.
	Site        callsite.Site
	Name        string
	Constraints []Constraint
	// BadgeCount is whether the list counts the records that the tab keeps,
	// which its badge shows.
	BadgeCount bool
	// Callbacks are the types of the functions that narrow the tab's
	// records, as [Filter.Callbacks] are.
	Callbacks []Callback
	// VisibleFor, when set, decides who sees the tab.
	VisibleFor *Ability
}

// Constraint keeps a list to the records whose column passes it.
type Constraint struct {
	Column string
	Op     ConstraintOp
	// Values are what Eq, GT, GTE, LT and LTE compare with, one, what In
	// takes, and the two ends of Between.
	Values []any
	// Scope, for ConstraintScope, narrows the list's query for the request
	// on ctx.
	Scope func(ctx context.Context, query rows.Rows) rows.Rows
	// Related, for ConstraintHas and ConstraintDoesntHave, is the relationship
	// with the related records that count, nil for every one that it relates.
	Related *RelatedColumn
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
	// No record passes, as for an integer that equals a fraction.
	ConstraintNever
	// Every record whose column holds a value passes, the inverse of Never.
	ConstraintHeld
)

// Whole is an integer that a [Constraint] compares an integer column of any
// width with.
type Whole int64

// UnsignedWhole is a whole number past a [Whole]'s, which only an unsigned
// column of an engine that has them holds.
type UnsignedWhole uint64

var wholeOperators = map[ConstraintOp]string{
	ConstraintEq: "=", ConstraintNe: "!=", ConstraintGt: ">", ConstraintGe: ">=", ConstraintLt: "<", ConstraintLe: "<=",
}

func pastEveryValue(op ConstraintOp) ConstraintOp {
	if op == ConstraintLe || op == ConstraintLt || op == ConstraintNe {
		return ConstraintHeld
	}

	return ConstraintNever
}

// Constrain keeps q's records to those that pass every one of constraints,
// for the request on ctx.
func Constrain(ctx context.Context, q rows.Rows, constraints []Constraint) rows.Rows {
	for _, constraint := range constraints {
		if len(constraint.Values) == 1 {
			// A join may have a column of the name.
			column, engine := TableOf(q.Model())+"."+constraint.Column, db.From(ctx).Dialect()
			switch whole := constraint.Values[0].(type) {
			case Whole:
				q = q.WhereRaw(dialect.Whole(engine, column, wholeOperators[constraint.Op]), int64(whole))
				continue
			case UnsignedWhole:
				if condition, ok := dialect.UnsignedWhole(engine, column, wholeOperators[constraint.Op]); ok {
					q = q.WhereRaw(condition, strconv.FormatUint(uint64(whole), 10))
					continue
				}
				// The bound is past every value that the column can hold.
				constraint.Values, constraint.Op = nil, pastEveryValue(constraint.Op)
			}
		}
		switch constraint.Op {
		case ConstraintEq:
			q = q.Where(constraint.Column, "=", constraint.Values[0])
		case ConstraintIn:
			q = q.WhereIn(constraint.Column, constraint.Values)
		case ConstraintInSub:
			q = q.WhereIn(constraint.Column, constraint.Sub(ctx))
		case ConstraintNull:
			q = q.WhereNull(constraint.Column)
		case ConstraintNever:
			q = q.WhereRaw("1 = 0")
		case ConstraintNotNull, ConstraintHeld:
			q = q.WhereNotNull(constraint.Column)
		case ConstraintGt:
			q = q.Where(constraint.Column, ">", constraint.Values[0])
		case ConstraintGe:
			q = q.Where(constraint.Column, ">=", constraint.Values[0])
		case ConstraintLt:
			q = q.Where(constraint.Column, "<", constraint.Values[0])
		case ConstraintLe:
			q = q.Where(constraint.Column, "<=", constraint.Values[0])
		case ConstraintBetween:
			q = q.WhereBetween(constraint.Column, constraint.Values[0], constraint.Values[1])
		case ConstraintNe:
			q = q.Where(constraint.Column, "!=", constraint.Values[0])
		case ConstraintNotIn:
			q = q.WhereNotIn(constraint.Column, constraint.Values)
		case ConstraintLike, ConstraintNotLike:
			q = q.WhereRaw(dialect.Like(db.From(ctx).Dialect(), constraint.Column, constraint.Values[0].(string), constraint.Op == ConstraintNotLike))
		case ConstraintNotBetween:
			q = q.WhereGroup(func(g rows.Rows) rows.Rows {
				return g.Where(constraint.Column, "<", constraint.Values[0]).OrWhere(constraint.Column, ">", constraint.Values[1])
			})
		case ConstraintHas:
			if constraint.Related != nil {
				q = q.WhereExists(constraint.Related.related(db.From(ctx).Dialect()))
			} else {
				q = q.Has(constraint.Column)
			}
		case ConstraintDoesntHave:
			if constraint.Related != nil {
				q = q.WhereNotExists(constraint.Related.related(db.From(ctx).Dialect()))
			} else {
				q = q.DoesntHave(constraint.Column)
			}
		case ConstraintAny:
			q = q.WhereGroup(func(either rows.Rows) rows.Rows {
				for _, group := range constraint.Groups {
					either = either.OrWhereGroup(func(all rows.Rows) rows.Rows { return Constrain(ctx, all, group) })
				}
				return either
			})
		case ConstraintScope:
			q = q.Scope(func(q rows.Rows) rows.Rows { return constraint.Scope(ctx, q) })
		}
	}

	return q
}

// RelatedColumn is a column of the records that a relationship relates to
// each record of a list: the relationship, the related model's table, the
// related model's column and the list's own column that hold the same value,
// the list's table, and the column. The two columns are a belongs-to's owner
// key and foreign key, a has-one's or a has-many's foreign key and local key,
// the two keys that a join table pairs, or a through relationship's foreign
// key to the intermediate model and the list's key, which the intermediate
// model's foreign key holds.
type RelatedColumn struct {
	Relation, Table, Key, Owner, ForeignKey, Column string
	// Kind is the relationship's kind, such as belongs_to.
	Kind string
	// Join is the table between the related records and the list's: a
	// belongs-to-many's or a polymorphic many-to-many's join table, or a
	// through relationship's intermediate model's table. It is the zero
	// JoinTable for any other.
	Join JoinTable
	// RelatedMorph keeps the related rows of a polymorphic relationship, or
	// of a through relationship's polymorphic second hop, to those that point
	// at the model that it relates, and JoinMorph keeps the join table's or
	// the intermediate table's rows likewise.
	RelatedMorph, JoinMorph TypeColumn
	// Text is whether the column holds text, which a sort compares in a
	// collation.
	Text bool
	// Translated is whether the panel's driver translates the column, so
	// that the list shows, orders and searches its value in the request's
	// content locale.
	Translated bool
	// Nullable is whether a record may have no value of it: its own column
	// or the foreign key may hold NULL.
	Nullable bool
	// Exact is whether a search matches the column's exact text, telling
	// case and accents apart, rather than folding them.
	Exact bool
	// Model is the related records' type, which may embed their model beside
	// a join row.
	Model reflect.Type
	// Scope names the related model's query scope that Rows keep, if any.
	Scope string
	// Rows are the rows of the related table that the list shows, nil for all
	// of them.
	Rows *db.Query
}

// JoinTable is the table between a list's records and their related records,
// with its column that holds the list's record's key and its column that the
// related records' key matches.
type JoinTable struct {
	Table, Parent, Related string
}

// TypeColumn is a polymorphic relationship's type column, with the morph name
// of the model whose rows it keeps. The zero TypeColumn keeps every row.
type TypeColumn struct {
	Column, Name string
}

// RelatedColumnOf returns the column named column of the records that
// relation, a relationship of the probe's model, relates to each record. A
// morph-to relationship relates records of several models, which no column
// names, and fails.
func (p *Probe) RelatedColumnOf(relation Relation, column string) (RelatedColumn, error) {
	related := RelatedColumn{Relation: relation.Name, Kind: relation.Kind, Table: TableOf(RecordOf(relation.Related)), Owner: p.Table(), Column: column, Model: relation.Related}
	switch relation.Kind {
	case "belongs_to":
		related.Key, related.ForeignKey = relation.OwnerKey, relation.ForeignKey
	case "has_one", "has_many", "morph_one", "morph_many":
		related.Key, related.ForeignKey = relation.ForeignKey, relation.LocalKey
		related.RelatedMorph = relation.MorphType(p.Type())
	case "belongs_to_many", "morph_to_many", "morphed_by_many":
		key, err := KeyColumn(RecordOf(relation.Related))
		if err != nil {
			return RelatedColumn{}, err
		}
		own, err := KeyColumn(p.Type())
		if err != nil {
			return RelatedColumn{}, err
		}
		related.Key, related.ForeignKey = key, own
		related.Join = JoinTable{Table: relation.JoinTable, Parent: relation.ParentColumn, Related: relation.RelatedColumn}
		related.JoinMorph = relation.MorphType(p.Type())
	case "has_one_through", "has_many_through":
		return p.throughColumn(relation, related)
	default:
		return RelatedColumn{}, fmt.Errorf("the %s relationship is a %s, which a list's search can't look through", relation.Name, relation.Kind)
	}

	return related, nil
}

// A through relationship's records are those of the intermediate model's relationship, joined to the intermediate
// table, which holds the list's record's key, as Laravel Go reads them.
func (p *Probe) throughColumn(relation Relation, related RelatedColumn) (RelatedColumn, error) {
	if len(relation.Through) != 2 {
		return RelatedColumn{}, fmt.Errorf("the %s relationship names no two hops: tag it through=first.second", relation.Name)
	}
	first, err := RelationNamed(p.Type(), relation.Through[0])
	if err != nil {
		return RelatedColumn{}, err
	}
	second, err := RelationNamed(first.Related, relation.Through[1])
	if err != nil {
		return RelatedColumn{}, err
	}
	for _, hop := range []Relation{first, second} {
		if !slices.Contains([]string{"has_one", "has_many", "morph_one", "morph_many"}, hop.Kind) || hop.OfMany {
			return RelatedColumn{}, fmt.Errorf("the %s relationship reaches its records through %s, a %s, but a through relationship reaches them through has_one, has_many, morph_one or morph_many relationships without of_many", relation.Name, hop.Name, hop.Kind)
		}
	}
	intermediate := TableOf(first.Related)
	related.Key, related.ForeignKey = second.ForeignKey, first.LocalKey
	related.Join = JoinTable{Table: intermediate, Parent: first.ForeignKey, Related: second.LocalKey}
	related.JoinMorph, related.RelatedMorph = first.MorphType(p.Type()), second.MorphType(first.Related)

	return related, nil
}

// Name returns the name of the column that shows c, such as author__name.
func (c RelatedColumn) Name() string {
	return c.Relation + "__" + c.Column
}

// A relationship to the list's own model reads its own rows through the alias.
const relatedAlias = "halogen_related"

// The related rows that hold word in the column, as a query of the related table, with its column that holds the values
// of the list's c.ForeignKey, which reached returns: the related rows' keys through a belongs-to, the column that holds the list's record's key
// through a has-one, a has-many or their polymorphic forms, and the join table's or the intermediate table's through a
// many-to-many or a through relationship.
func (c RelatedColumn) holding(d db.Dialect, locales []string, word string) (*db.Query, string) {
	clause, args := c.matches(d, relatedAlias+"."+c.Column, locales, word, dialect.Within)

	return c.reached(d, c.shown().WhereRaw(clause, args...))
}

// The condition that column, which holds c's values, holds word at place: a translated one in one of locales.
func (c RelatedColumn) matches(d db.Dialect, column string, locales []string, word string, place dialect.Place) (string, []any) {
	if !c.Translated {
		clause, value := dialect.Matches(d, column, word, !c.Exact, place)
		return clause, []any{value}
	}
	clauses, args := make([]string, len(locales)), make([]any, len(locales))
	for i, locale := range locales {
		clauses[i], args[i] = dialect.MatchesText(d, dialect.JSONText(d, column, locale), word, !c.Exact, place)
	}

	return "(" + strings.Join(clauses, " or ") + ")", args
}

func (c RelatedColumn) shown() *db.Query {
	if c.Rows != nil {
		return db.TableSub(c.Rows, relatedAlias)
	}

	return db.Table(c.Table + " as " + relatedAlias)
}

// The related rows that the list shows of the record of the query that it is a subquery of.
func (c RelatedColumn) related(d db.Dialect) *db.Query {
	q, owner := c.reached(d, c.shown())

	return q.WhereColumn(owner, "=", c.Owner+"."+c.ForeignKey).SelectRaw("1")
}

// The rows of related, under relatedAlias, that the relationship relates to a record of the list, with the column that
// holds the value of the list's c.ForeignKey.
func (c RelatedColumn) reached(d db.Dialect, related *db.Query) (*db.Query, string) {
	owner := relatedAlias + "." + c.Key
	if c.Join != (JoinTable{}) {
		related = related.Join(c.Join.Table, c.Join.Table+"."+c.Join.Related, "=", relatedAlias+"."+c.Key)
		owner = c.Join.Table + "." + c.Join.Parent
	}
	for _, typed := range []struct {
		table string
		morph TypeColumn
	}{{relatedAlias, c.RelatedMorph}, {c.Join.Table, c.JoinMorph}} {
		if typed.morph != (TypeColumn{}) {
			related = related.WhereRaw(d.Quote(typed.table+"."+typed.morph.Column)+" = ?", typed.morph.Name)
		}
	}

	return related, owner
}

// Searched are the columns that a search looks in, and how it matches them.
type Searched struct {
	Whole bool
	// Columns are the model's columns.
	Columns []string
	// Exact are those of Columns whose search matches their exact text,
	// telling case and accents apart, rather than folding them.
	Exact []string
	// Related are the columns of the records that a relationship relates.
	Related []RelatedColumn
	// Translatable are those of Columns that hold a JSON map of content
	// locales, whose text the search matches in the request's content locale
	// and the driver's fallback.
	Translatable []string
	// Mode is how the search matches Columns, as Contains does when empty.
	Mode schema.SearchMode
	// Trigrams are those of Columns that a trigram index holds, whatever Mode.
	Trigrams []string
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

// through returns s with the columns that a trigram index holds.
func (s Searched) through(trigrams []string) Searched {
	s.Trigrams = trigrams

	return s
}

// translated returns s with the columns that the panel's driver translates,
// of model, a pointer to a zero record, whose locales hold text.
func (s Searched) translated(ctx context.Context, model any) Searched {
	s.Translatable = TranslatedColumns(ctx, model, s.Columns)
	s.Exact = slices.DeleteFunc(slices.Clone(s.Exact), func(column string) bool { return slices.Contains(s.Translatable, column) })

	return s
}

func (s Searched) holds(d db.Dialect, column, word string, place dialect.Place) (string, any) {
	folded := !slices.Contains(s.Exact, column)
	if s.Mode == schema.SearchModeTrigram || slices.Contains(s.Trigrams, column) {
		return dialect.Trigram(d, column, word, folded, place)
	}

	return dialect.Matches(d, column, word, folded, place)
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

// Search keeps q's records to those that search finds in searched's
// columns, in its mode (D41), and reports whether a search engine found
// more of them than the list reads. By default each term of search is
// contained in one of the columns, ignoring case and accents but in its
// exact columns, and the user's text matches literally.
func Search(ctx context.Context, q rows.Rows, searched Searched, search string) (rows.Rows, bool, error) {
	words := searched.words(search)
	if len(words) == 0 {
		return q, false, nil
	}
	switch searched.Mode {
	case schema.SearchModeEngine:
		return engineSearch(ctx, q, searched, search)
	case schema.SearchModeFullText:
		if len(searched.FullText) > 0 {
			found, err := fullTextSearch(ctx, q, searched, words)
			return found, false, err
		}
	}

	found, err := containsSearch(ctx, q, searched, words)

	return found, false, err
}

func (s Searched) words(search string) []string {
	if !s.Whole {
		return searchTerms(search)
	}
	if phrase := SearchPhrase(search); phrase != "" {
		return []string{phrase}
	}

	return nil
}

func containsSearch(ctx context.Context, q rows.Rows, searched Searched, words []string) (rows.Rows, error) {
	if len(searched.Columns)+len(searched.Related) == 0 {
		return q, nil
	}
	d := db.From(ctx).Dialect()
	locales := SearchedLocales(ctx)
	for _, word := range words {
		related, err := relatedMatches(ctx, searched, word)
		if err != nil {
			return nil, err
		}
		if len(searched.Columns) == 0 && len(related) == 0 {
			q = q.WhereRaw("1 = 0")
			continue
		}
		q = q.WhereGroup(func(group rows.Rows) rows.Rows {
			for _, column := range searched.Columns {
				if !slices.Contains(searched.Translatable, column) {
					group = group.OrWhereRaw(searched.holds(d, column, word, dialect.Within))
					continue
				}
				for _, locale := range locales {
					group = group.OrWhereRaw(dialect.ContainsText(d, dialect.JSONText(d, column, locale), word, !slices.Contains(searched.Exact, column)))
				}
			}
			for _, m := range related {
				group = group.OrWhereGroup(func(either rows.Rows) rows.Rows { return m.narrow(either) })
			}
			return group
		})
	}

	return q, nil
}

func fullTextSearch(ctx context.Context, q rows.Rows, searched Searched, words []string) (rows.Rows, error) {
	matches, err := fullTextMatches(ctx, q.Model(), searched, words)
	if err != nil {
		return nil, err
	}
	for _, m := range matches {
		q = m.narrow(q)
	}

	return q, nil
}

// match is a condition of a search, which a query of any model takes: a full-text search, a clause with its
// arguments, a column with the values, or the query of the values, that it holds one of, or either of several groups
// of matches.
type match struct {
	fullText *db.FullText
	clause   string
	args     []any
	column   string
	values   any
	either   [][]match
}

// The records that the index finds, and those that match each word in the columns and the relationships that it
// doesn't cover.
func fullTextMatches(ctx context.Context, listed reflect.Type, searched Searched, words []string) ([]match, error) {
	d := db.From(ctx).Dialect()
	var indexed []match
	if found, ok := indexMatch(d, searched, words); ok {
		indexed = append(indexed, found)
	}
	indexed = append(indexed, unindexedMatches(d, searched, words)...)
	elsewhere := make([][]match, len(words))
	for i, word := range words {
		var err error
		if elsewhere[i], err = wordMatches(ctx, listed, searched, word); err != nil {
			return nil, err
		}
	}

	var read keysOf
	if d == db.Postgres {
		read = keysOnce(ctx)
	}

	return searched.found(indexed, elsewhere, read)
}

// A word that matches nothing outside the index leaves the index alone.
func (s Searched) found(index []match, elsewhere [][]match, read keysOf) ([]match, error) {
	var others [][]match
	switch {
	case slices.ContainsFunc(elsewhere, func(word []match) bool { return len(word) == 0 }):
	case len(elsewhere) == 1:
		for _, m := range elsewhere[0] {
			others = append(others, []match{m})
		}
	default:
		var every []match
		for _, word := range elsewhere {
			ways := make([][]match, len(word))
			for j, m := range word {
				ways[j] = []match{m}
			}
			found, err := s.anyByKey(nil, ways, read)
			if err != nil {
				return nil, err
			}
			every = append(every, found...)
		}
		others = append(others, every)
	}
	if len(index) == 0 && len(others) == 0 {
		return []match{{clause: "1 = 0"}}, nil
	}

	return s.anyByKey(index, others, read)
}

// No engine reads a full-text index and another one for the two sides of an or, where each branch alone reads its own:
// the records are those of a union of the branches, the index's first. The union is a table of the subquery rather than
// the subquery itself, since MySQL joins the keys of a single select alone. read, when there is one, reads what the
// branches find before the list does.
func (s Searched) anyByKey(index []match, others [][]match, read keysOf) ([]match, error) {
	branches := others
	if len(index) > 0 {
		branches = append([][]match{index}, others...)
	}
	if len(branches) == 1 {
		return branches[0], nil
	}
	key := s.Table + "." + s.Key
	if read != nil {
		return read(s.Table, key, branches, len(index) > 0)
	}

	return []match{inUnion(key, union(s.Table, key, branches, false))}, nil
}

// The keys of the records that each branch finds. Tagged, the union keeps a key once for each branch that finds it,
// beside the branch's place.
func union(table, key string, branches [][]match, tagged bool) *db.Query {
	var all *db.Query
	for i, branch := range branches {
		keys := db.Table(table).Select(key + " as halogen_found_key")
		if tagged {
			keys = keys.SelectRaw(strconv.Itoa(i) + " as halogen_found_branch")
		}
		for _, m := range branch {
			keys = m.where(keys)
		}
		switch {
		case all == nil:
			all = keys
		case tagged:
			all = all.UnionAll(keys)
		default:
			all = all.Union(keys)
		}
	}

	return all
}

func inUnion(key string, union *db.Query) match {
	return match{column: key, values: db.TableSub(union, "halogen_found").Select("halogen_found.halogen_found_key")}
}

// keysOf reads what a search's branches find, the index's first when index is set, as the condition that the list
// keeps the records by.
type keysOf func(table, key string, branches [][]match, index bool) ([]match, error)

// The most keys of the records found outside a full-text index that a search on PostgreSQL matches beside the index:
// each row of a page that the index's bitmap lost is compared with each of them.
const maxOtherKeys = 1000

const (
	foundKey    = "halogen_found.halogen_found_key"
	foundBranch = "halogen_found.halogen_found_branch"
)

// PostgreSQL may run a union again for each row that it joins it to, as statistics that count no row lead it to, so
// one query reads the keys that each branch finds. The list matches them as one array, which PostgreSQL plans for as
// ten keys once a statement settles on the plan for any values, so a search reads its records by the keys alone when it
// has to: a search whose keys all come from one branch matches that branch, as a search of one branch does, and a
// search whose index finds records beside at most maxOtherKeys others matches the index or those keys, which
// PostgreSQL reads from the index and the key's.
func keysOnce(ctx context.Context) keysOf {
	return func(table, key string, branches [][]match, index bool) ([]match, error) {
		others, besides := "null", ""
		if index {
			beside := "min(" + foundBranch + ") = 0 and count(distinct " + foundKey + ") filter (where " + foundBranch + " > 0) <= " +
				strconv.Itoa(maxOtherKeys)
			others = "case when " + beside + " then cast(array_agg(distinct " + foundKey + ") filter (where " + foundBranch +
				" > 0) as text) end"
			besides = " or (" + beside + ")"
		}
		found, err := db.TableSub(union(table, key, branches, true), "halogen_found").
			SelectRaw("min(" + foundBranch + ") as first, max(" + foundBranch + ") as last, " +
				"min(cast(pg_typeof(" + foundKey + ") as text)) as kind, " +
				"case when min(" + foundBranch + ") = max(" + foundBranch + ")" + besides + " then null " +
				"else cast(array_agg(distinct " + foundKey + ") as text) end as keys, " +
				others + " as others").
			First[foundKeys](ctx)
		if err != nil {
			return nil, err
		}
		switch {
		case found.First == nil || found.Last == nil || found.Kind == nil:
			return []match{{clause: "1 = 0"}}, nil
		case *found.First == *found.Last:
			return branches[*found.First], nil
		}
		array, ok := keyArrays[*found.Kind]
		if !ok {
			return []match{inUnion(key, union(table, key, branches, false))}, nil
		}
		// The array is a subquery's, which PostgreSQL reads once, where a cast alone parses the bound text again for
		// each row that a filter, rather than an index, compares with it.
		anyOf := func(keys string) match {
			return match{clause: key + " = any(cast((select cast(? as " + array + ")) as " + array + "))", args: []any{keys}}
		}
		if found.Others != nil {
			return []match{{either: [][]match{branches[0], {anyOf(*found.Others)}}}}, nil
		}
		if found.Keys == nil {
			return []match{{clause: "1 = 0"}}, nil
		}

		return []match{anyOf(*found.Keys)}, nil
	}
}

type foundKeys struct {
	First  *int    `db:"first"`
	Last   *int    `db:"last"`
	Kind   *string `db:"kind"`
	Keys   *string `db:"keys"`
	Others *string `db:"others"`
}

// The arrays that a key of each type matches in, by the type's name as pg_typeof gives it.
var keyArrays = map[string]string{
	"bigint":            "bigint[]",
	"integer":           "integer[]",
	"smallint":          "smallint[]",
	"uuid":              "uuid[]",
	"text":              "text[]",
	"character varying": "text[]",
	"character":         "bpchar[]",
}

func (m match) where(q *db.Query) *db.Query {
	switch {
	case m.either != nil:
		return q.WhereGroup(func(group *db.Query) *db.Query {
			for _, branch := range m.either {
				group = group.OrWhereGroup(func(all *db.Query) *db.Query {
					for _, m := range branch {
						all = m.where(all)
					}
					return all
				})
			}
			return group
		})
	case m.fullText != nil:
		return q.WhereFullText(*m.fullText)
	case m.clause != "":
		return q.WhereRaw(m.clause, m.args...)
	}

	return q.WhereIn(m.column, m.values)
}

func (m match) narrow(q rows.Rows) rows.Rows {
	switch {
	case m.either != nil:
		return q.WhereGroup(func(group rows.Rows) rows.Rows {
			for _, branch := range m.either {
				group = group.OrWhereGroup(func(all rows.Rows) rows.Rows {
					for _, m := range branch {
						all = m.narrow(all)
					}
					return all
				})
			}
			return group
		})
	case m.fullText != nil:
		return q.WhereFullText(*m.fullText)
	case m.clause != "":
		return q.WhereRaw(m.clause, m.args...)
	}

	return q.WhereIn(m.column, m.values)
}

const maxRelatedMatches = 1000

// The records whose related record holds word in its column, none when no related record holds it. A short list of the
// values that the list's records hold comes first, which an index of the list's column finds: the related records' keys
// for a belongs-to's foreign key, and the list's own keys for any other relationship. Past that many related rows, a
// subquery that relates no row of the list finds them, which every engine reads once, where one that relates each row
// would be run again for each. The relationship's own scope applies to its options, not to the text that the list
// shows, so the related table is read as the column reads it.
func relatedMatches(ctx context.Context, searched Searched, word string) ([]match, error) {
	d, locales := db.From(ctx).Dialect(), SearchedLocales(ctx)
	var matches []match
	for _, column := range searched.Related {
		related, owner := column.holding(d, locales, word)
		values, err := related.Limit(maxRelatedMatches + 1).Pluck[any](ctx, owner)
		if err != nil {
			return nil, err
		}
		switch listed := column.Owner + "." + column.ForeignKey; {
		case len(values) > maxRelatedMatches:
			matches = append(matches, match{column: listed, values: related.Select(owner)})
		case len(values) > 0:
			matches = append(matches, match{column: listed, values: values})
		}
	}

	return matches, nil
}

func wordMatches(ctx context.Context, listed reflect.Type, searched Searched, word string) ([]match, error) {
	d := db.From(ctx).Dialect()
	var matches []match
	for _, name := range searched.Columns {
		if slices.Contains(searched.FullText, name) {
			continue
		}
		if slices.Contains(searched.Translatable, name) {
			for _, locale := range SearchedLocales(ctx) {
				clause, value := dialect.ContainsText(d, dialect.JSONText(d, searched.Table+"."+name, locale), word, !slices.Contains(searched.Exact, name))
				matches = append(matches, match{clause: clause, args: []any{value}})
			}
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
	related, err := relatedMatches(ctx, searched, word)

	return append(matches, related...), err
}

// The terms that MySQL's and MariaDB's index holds no word of, each in the text of one of its columns.
func unindexedMatches(d db.Dialect, searched Searched, words []string) []match {
	if d != db.MySQL && d != db.MariaDB {
		return nil
	}
	_, unindexed := fulltext.MySQL(words)
	matches := make([]match, len(unindexed))
	for i, term := range unindexed {
		clauses := make([]string, len(searched.FullText))
		for j, name := range searched.FullText {
			clause, value := dialect.Contains(d, searched.Table+"."+name, term, true)
			clauses[j] = clause
			matches[i].args = append(matches[i].args, value)
		}
		matches[i].clause = "(" + strings.Join(clauses, " or ") + ")"
	}

	return matches
}

// False when the index holds none of the words, as MySQL's and MariaDB's holds no short word.
func indexMatch(d db.Dialect, searched Searched, words []string) (match, bool) {
	if d == db.SQLite {
		fts := d.Quote(fulltext.Table(searched.Table))
		return match{
			clause: d.Quote(searched.Table+"."+searched.Key) + " in (select rowid from " + fts + " where " + fts + " match ?)",
			args:   []any{fulltext.FTS5(searched.FullText, words)},
		}, true
	}
	if d == db.Postgres {
		return match{
			clause: fulltext.VectorMatch(searched.vector(d), searched.Language),
			args:   []any{fulltext.Postgres(words)},
		}, true
	}
	terms, _ := fulltext.MySQL(words)

	return match{fullText: &db.FullText{Columns: searched.indexed(), Terms: terms, Mode: db.Boolean}}, terms != ""
}

// The table's search_vector column, which holds the text parsed, or else the vector of the columns.
func (s Searched) vector(d db.Dialect) string {
	if s.Vector {
		return d.Quote(s.Table + ".search_vector")
	}

	return fulltext.Vector(d, s.indexed(), s.Language)
}

func (s Searched) indexed() []string {
	columns := make([]string, len(s.FullText))
	for i, name := range s.FullText {
		columns[i] = s.Table + "." + name
	}

	return columns
}

const (
	rankedAlias = "halogen_ranked"
	rankedKey   = "halogen_ranked_key"
	rankedScore = "halogen_ranked_score"
)

// The records with a column that is the whole search first, and then those with one that starts with it. The related
// columns are those of belongs-to relationships, which alone the palette looks through.
func (s Searched) closest(ctx context.Context, search string) []orderTerm {
	d := db.From(ctx).Dialect()
	term := SearchPhrase(strings.ReplaceAll(search, `"`, ""))
	if term == "" || len(s.Columns)+len(s.Related) == 0 {
		return nil
	}
	var args []any
	joins := make([]*orderJoin, len(s.Related))
	for i, column := range s.Related {
		joins[i] = column.join()
	}
	either := func(place dialect.Place) string {
		var clauses []string
		add := func(clause string, values ...any) {
			clauses, args = append(clauses, clause), append(args, values...)
		}
		for _, name := range s.Columns {
			if !slices.Contains(s.Translatable, name) {
				add(s.holds(d, s.Table+"."+name, term, place))
				continue
			}
			for _, locale := range SearchedLocales(ctx) {
				add(dialect.MatchesText(d, dialect.JSONText(d, s.Table+"."+name, locale), term, !slices.Contains(s.Exact, name), place))
			}
		}
		for i, column := range s.Related {
			clause, values := column.matches(d, joins[i].alias+"."+relatedValue, SearchedLocales(ctx), term, place)
			add(clause, values...)
		}

		return strings.Join(clauses, " or ")
	}
	sql := "case when " + either(dialect.Entirely) + " then 0 when " + either(dialect.AtStart) + " then 1 else 2 end"

	return []orderTerm{{sql: sql, args: args, joins: joins}}
}

// The most relevant to a full-text search first, and the records that its index doesn't find after them. The scores of
// the rows that the index matches join the records by their keys, so that the database ranks those rows alone, not the
// records found through an author's name.
func (s Searched) relevance(d db.Dialect, search string) []orderTerm {
	words := searchTerms(search)
	if s.Mode != schema.SearchModeFullText || len(s.FullText) == 0 || len(words) == 0 {
		return nil
	}
	found, ok := indexMatch(d, s, words)
	if !ok {
		return nil
	}
	scores := &orderJoin{alias: rankedAlias, key: rankedKey, column: s.Table + "." + s.Key}
	matched := db.Table(s.Table).Select(s.Table + "." + s.Key + " as " + rankedKey)
	switch d {
	case db.SQLite:
		fts := fulltext.Table(s.Table)
		// Distinct, a no-op on rowids, keeps SQLite from flattening the scores into the join, which would run the match
		// once per record.
		scores.sub = db.Table(fts).
			SelectRaw("rowid as "+rankedKey).
			SelectRaw("rank as "+rankedScore).
			WhereRaw(d.Quote(fts)+" match ?", found.args...).
			Distinct()
	case db.Postgres:
		scores.sub = found.where(matched).SelectRaw(fulltext.VectorScore(s.vector(d), s.Language)+" as "+rankedScore, found.args...)
	default:
		scores.sub = found.where(matched).SelectRaw(fulltext.Score(d, found.fullText.Columns)+" as "+rankedScore, found.fullText.Terms)
	}
	// An order keeps PostgreSQL from pulling the scores up into the page's join, where a nested loop, the plan of
	// statistics that count no row, would scan the table again for each record. It sorts them once instead and reads the
	// sort again, a whole one, since no index holds a score.
	if d == db.Postgres {
		scores.sub = scores.sub.OrderByDesc(rankedScore)
	}

	return scores.read(sqlTerms(d, d.Quote(rankedAlias+"."+rankedScore), ordering{nullable: true}, d != db.SQLite))
}

func engineSearch(ctx context.Context, q rows.Rows, searched Searched, text string) (rows.Rows, bool, error) {
	keys, err := q.SearchKeys(ctx, strings.TrimSpace(text), fulltext.MaxEngineResults+1)
	if err != nil {
		return nil, false, err
	}
	capped := len(keys) > fulltext.MaxEngineResults

	return q.WhereIn(searched.Table+"."+searched.Key, keys[:min(len(keys), fulltext.MaxEngineResults)]), capped, nil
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
	// the options keep to: the scope of its resource in the panel. Without
	// it, they are all its records.
	Base rows.Rows
	// Trigrams are the columns that the table of that resource searches
	// through trigram indexes, which this search reads too.
	Trigrams []string
	// Limit is how many options to find at most, in place of the select's
	// own limit, such as one more than a filter's page shows, which tells
	// whether more follow.
	Limit int
}
